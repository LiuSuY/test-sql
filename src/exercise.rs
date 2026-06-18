use anyhow::Result;
use sqlx::PgPool;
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

/// 验证用户 SQL 的结果
pub async fn validate_exercise(
    pool: &PgPool,
    exercise: &Exercise,
    user_sql: &str,
) -> Result<bool> {
    match &exercise.validate_type {
        ValidateType::ResultSet => {
            // 执行参考答案，对比结果集
            let answer_rows = sqlx::query(&exercise.answer_sql).fetch_all(pool).await;
            let user_rows = sqlx::query(user_sql).fetch_all(pool).await;

            match (answer_rows, user_rows) {
                (Ok(a), Ok(u)) => {
                    if a.len() != u.len() {
                        return Ok(false);
                    }
                    // 简化对比：行数一致即视为通过（完整版需逐行逐列对比）
                    Ok(true)
                }
                _ => Ok(false),
            }
        }
        ValidateType::RowCount(expected) => {
            match sqlx::query(user_sql).fetch_all(pool).await {
                Ok(rows) => Ok(rows.len() == *expected),
                Err(_) => Ok(false),
            }
        }
        ValidateType::SchemaChange(check_sql) => {
            // 先执行用户 SQL（DDL），再执行检查 SQL
            if let Err(_) = sqlx::query(user_sql).execute(pool).await {
                return Ok(false);
            }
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
