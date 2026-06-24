use anyhow::Result;
use sqlx::{PgPool, Row};
use std::collections::HashMap;

/// 验证类型
#[derive(Debug, Clone)]
pub enum ValidateType {
    /// 结果集对比：用户 SQL 的结果集与参考答案一致
    ResultSet,
    /// 行数匹配：结果行数与预期一致
    RowCount(usize),
    /// DDL 验证：检查表/索引是否创建成功
    SchemaChange(String),
    /// 包含验证：结果集包含预期关键字
    Contains(Vec<String>),
}

/// 单道练习
#[derive(Debug, Clone)]
/// 单道练习
pub struct Exercise {
    pub id: u8,
    pub question: String,
    pub hint: String,
    pub answer_sql: String,
    pub validate_type: ValidateType,
    pub example_sql: Option<String>,
    /// 答案解释：说明为什么这样写 SQL
    pub explanation: String,
}
/// 单个级别
#[derive(Debug, Clone)]
pub struct Level {
    pub id: u8,
    pub title: String,
    pub objective: String,
    pub principle: String,
    pub design_note: String,
    pub exercises: Vec<Exercise>,
    pub schema_sql: Vec<String>,
}

/// 阶段
#[derive(Debug, Clone)]
pub struct Phase {
    pub id: u8,
    pub name: String,
    pub levels: Vec<Level>,
    pub duration: String,
    pub target_role: String,
}

/// 学习进度
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Progress {
    pub level_id: u8,
    pub completed: Vec<u8>,
    pub failed: Vec<u8>,
    pub attempts: HashMap<u8, u32>,
}

impl Progress {
    pub fn new(level_id: u8) -> Self {
        Self {
            level_id,
            completed: Vec::new(),
            failed: Vec::new(),
            attempts: HashMap::new(),
        }
    }

    pub fn record_attempt(&mut self, exercise_id: u8, passed: bool) {
        *self.attempts.entry(exercise_id).or_insert(0) += 1;
        if passed {
            if !self.completed.contains(&exercise_id) {
                self.completed.push(exercise_id);
            }
            self.failed.retain(|&x| x != exercise_id);
        } else if !self.failed.contains(&exercise_id) {
            self.failed.push(exercise_id);
        }
    }

    pub fn completion_rate(&self, total: usize) -> f64 {
        if total == 0 {
            return 0.0;
        }
        self.completed.len() as f64 / total as f64 * 100.0
    }
}

/// 会话状态
pub struct Session {
    pub current_level: u8,
    pub current_exercise: u8,
    pub pool: PgPool,
    pub progress: Progress,
}

impl Session {
    pub fn new(pool: PgPool, level_id: u8) -> Self {
        Self {
            current_level: level_id,
            current_exercise: 1,
            pool,
            progress: Progress::new(level_id),
        }
    }
}

/// 判断 SQL 是否为写操作
fn is_write_sql(sql: &str) -> bool {
    let upper = sql.trim_start().to_uppercase();
    upper.starts_with("INSERT")
        || upper.starts_with("UPDATE")
        || upper.starts_with("DELETE")
        || upper.starts_with("CREATE")
        || upper.starts_with("ALTER")
        || upper.starts_with("DROP")
        || upper.starts_with("TRUNCATE")
}

/// 判断参考答案是否为写操作
fn is_answer_write(exercise: &Exercise) -> bool {
    is_write_sql(&exercise.answer_sql)
}

/// 验证用户 SQL 的结果
/// `affected_rows`: 写操作首次执行的影响行数（查询操作传 None）
pub async fn validate_exercise(
    pool: &PgPool,
    exercise: &Exercise,
    user_sql: &str,
    affected_rows: Option<u64>,
) -> Result<bool> {
    // SQL 类型校验：写操作题目必须用写操作，查询题目必须用查询
    let answer_is_write = is_answer_write(exercise);
    let user_is_write = is_write_sql(user_sql);
    if answer_is_write != user_is_write {
        return Ok(false);
    }

    match &exercise.validate_type {
        ValidateType::ResultSet => {
            // 执行参考答案和用户 SQL，对比结果集
            let answer_rows = sqlx::query(&exercise.answer_sql).fetch_all(pool).await;
            let user_rows = sqlx::query(user_sql).fetch_all(pool).await;

            match (answer_rows, user_rows) {
                (Ok(a), Ok(u)) => {
                    if a.len() != u.len() {
                        return Ok(false);
                    }
                    // 将每行转为排序用的字符串向量，然后排序对比
                    let mut a_sorted: Vec<Vec<String>> = a.iter()
                        .map(|row| row_to_sorted_key(row))
                        .collect();
                    let mut u_sorted: Vec<Vec<String>> = u.iter()
                        .map(|row| row_to_sorted_key(row))
                        .collect();
                    a_sorted.sort();
                    u_sorted.sort();

                    if a_sorted.len() != u_sorted.len() {
                        return Ok(false);
                    }
                    for (a_vals, u_vals) in a_sorted.iter().zip(u_sorted.iter()) {
                        if a_vals.len() != u_vals.len() {
                            return Ok(false);
                        }
                        for (av, uv) in a_vals.iter().zip(u_vals.iter()) {
                            if av != uv && !numeric_eq(&Some(av.clone()), &Some(uv.clone())) {
                                return Ok(false);
                            }
                        }
                    }
                    Ok(true)
                }
                _ => Ok(false),
            }
        }
        ValidateType::RowCount(expected) => {
            if let Some(affected) = affected_rows {
                // 写操作：直接使用首次执行的影响行数，不重复执行
                Ok(affected as usize == *expected)
            } else {
                // 查询操作：用 fetch_all 获取行数
                match sqlx::query(user_sql).fetch_all(pool).await {
                    Ok(rows) => Ok(rows.len() == *expected),
                    Err(_) => Ok(false),
                }
            }
        }
        ValidateType::SchemaChange(check_sql) => {
            // DDL 已在 flow 中执行，直接检查结果
            match sqlx::query(check_sql).fetch_all(pool).await {
                Ok(rows) => Ok(!rows.is_empty()),
                Err(_) => Ok(false),
            }
        }
        ValidateType::Contains(keywords) => {
            match crate::db::query_to_string(pool, user_sql).await {
                Ok(output) => {
                    let all_found = keywords.iter().all(|kw| output.contains(kw));
                    Ok(all_found)
                }
                Err(_) => Ok(false),
            }
        }
    }
}

/// 数值相等比较：尝试将两个字符串解析为浮点数后比较，避免格式差异
fn numeric_eq(a: &Option<String>, b: &Option<String>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            if let (Ok(fa), Ok(fb)) = (a.parse::<f64>(), b.parse::<f64>()) {
                (fa - fb).abs() < 1e-9
            } else {
                false
            }
        }
        _ => false,
    }
}

/// 将一行数据转为字符串向量（用于排序对比）
fn row_to_sorted_key(row: &sqlx::postgres::PgRow) -> Vec<String> {
    let col_count = row.columns().len();
    (0..col_count)
        .map(|idx| get_row_value(row, idx).unwrap_or_else(|| "NULL".to_string()))
        .collect()
}

/// 按列序号提取行值，尝试多种类型以兼容不同 PostgreSQL 数据类型
fn get_row_value(row: &sqlx::postgres::PgRow, idx: usize) -> Option<String> {
    if let Some(v) = row.try_get::<Option<String>, _>(idx).ok().flatten() {
        return Some(v);
    }
    if let Some(v) = row.try_get::<Option<i64>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<i32>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<i16>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<f64>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<rust_decimal::Decimal>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<bool>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<chrono::NaiveDateTime>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<chrono::DateTime<chrono::FixedOffset>>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    if let Some(v) = row.try_get::<Option<chrono::NaiveDate>, _>(idx).ok().flatten() {
        return Some(v.to_string());
    }
    None
}
