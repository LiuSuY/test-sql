use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Column, PgPool, Row};

/// 创建数据库连接池
pub async fn create_pool(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    Ok(pool)
}

/// 执行 SQL 语句，返回受影响行数
pub async fn execute_sql(pool: &PgPool, sql: &str) -> Result<u64> {
    let result = sqlx::query(sql).execute(pool).await?;
    Ok(result.rows_affected())
}

/// 执行 SQL 查询，返回结果集的文本表格表示
pub async fn query_to_string(pool: &PgPool, sql: &str) -> Result<String> {
    // 先执行原始 SQL 获取列信息
    let rows = sqlx::query(sql).fetch_all(pool).await?;
    if rows.is_empty() {
        return Ok("(空结果集)".to_string());
    }

    let mut output = String::new();

    // 获取列信息
    let columns = rows[0].columns();
    let col_names: Vec<&str> = columns.iter().map(|c| c.name()).collect();

    // 收集所有行的值
    let mut all_values: Vec<Vec<String>> = Vec::new();
    for row in &rows {
        let mut values = Vec::new();
        for (idx, col) in col_names.iter().enumerate() {
            let val = get_column_value(row, col, idx);
            values.push(val);
        }
        all_values.push(values);
    }

    // 计算每列最大显示宽度（表头 vs 数据取最大值）
    let col_count = col_names.len();
    let mut widths: Vec<usize> = col_names.iter().map(|n| display_width(n)).collect();
    for row_vals in &all_values {
        for (i, val) in row_vals.iter().enumerate() {
            if i < col_count {
                widths[i] = widths[i].max(display_width(val));
            }
        }
    }

    // 渲染表头
    let header: Vec<String> = col_names
        .iter()
        .enumerate()
        .map(|(i, n)| pad_right(n, widths[i]))
        .collect();
    output.push_str(&format!("{}\n", header.join(" | ")));

    // 渲染分隔线
    let sep: Vec<String> = widths.iter().map(|&w| "-".repeat(w)).collect();
    output.push_str(&format!("{}\n", sep.join("-+-")));

    // 渲染数据行
    for row_vals in &all_values {
        let padded: Vec<String> = row_vals
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if i < col_count {
                    pad_right(v, widths[i])
                } else {
                    v.clone()
                }
            })
            .collect();
        output.push_str(&format!("{}\n", padded.join(" | ")));
    }

    output.push_str(&format!("({} 行)\n", rows.len()));
    Ok(output)
}

/// 计算字符串的显示宽度（中文字符占 2 列宽）
fn display_width(s: &str) -> usize {
    unicode_width::UnicodeWidthStr::width(s)
}

/// 右侧填充空格到指定显示宽度（兼容中文字符）
fn pad_right(s: &str, width: usize) -> String {
    let dw = display_width(s);
    if dw >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - dw))
    }
}

/// 从行中提取列值，按类型优先级尝试读取
fn get_column_value(row: &sqlx::postgres::PgRow, col: &str, idx: usize) -> String {
    // 按常见 PostgreSQL 类型优先级尝试
    // 1. String (varchar, text 等)
    if let Some(v) = row.try_get::<Option<String>, _>(col).ok().flatten() {
        return v;
    }
    // 2. i64 (bigint, int8)
    if let Some(v) = row.try_get::<Option<i64>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 3. i32 (integer, int4)
    if let Some(v) = row.try_get::<Option<i32>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 4. i16 (smallint, int2)
    if let Some(v) = row.try_get::<Option<i16>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 5. f64 (double precision, float8)
    if let Some(v) = row.try_get::<Option<f64>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 6. f32 (real, float4)
    if let Some(v) = row.try_get::<Option<f32>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 7. rust_decimal::Decimal (numeric, decimal)
    if let Some(v) = row.try_get::<Option<rust_decimal::Decimal>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 8. bool
    if let Some(v) = row.try_get::<Option<bool>, _>(col).ok().flatten() {
        return v.to_string();
    }
    // 9. chrono::NaiveDateTime (timestamp without time zone)
    if let Some(v) = row
        .try_get::<Option<chrono::NaiveDateTime>, _>(col)
        .ok()
        .flatten()
    {
        return v.to_string();
    }
    // 10. chrono::DateTime<chrono::Utc> (timestamp with time zone)
    if let Some(v) = row
        .try_get::<Option<chrono::DateTime<chrono::FixedOffset>>, _>(col)
        .ok()
        .flatten()
    {
        return v.to_string();
    }
    // 11. chrono::NaiveDate (date)
    if let Some(v) = row
        .try_get::<Option<chrono::NaiveDate>, _>(col)
        .ok()
        .flatten()
    {
        return v.to_string();
    }
    // 12. 兜底：按序号位置尝试获取原始文本
    if let Some(v) = row
        .try_get::<Option<String>, _>(idx)
        .ok()
        .flatten()
    {
        return v;
    }
    "NULL".to_string()
}

/// 初始化入门级所需的表结构（L1-L3）
pub async fn init_beginner_schema(pool: &PgPool) -> Result<()> {
    // L1: 用户主表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id bigint PRIMARY KEY GENERATED BY DEFAULT AS IDENTITY,
            email varchar(255) NOT NULL,
            api_key varchar(64),
            created_at timestamp with time zone DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // L1: 用户扩展表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users_info (
            id bigint PRIMARY KEY REFERENCES users(id),
            nickname varchar(64),
            gender smallint DEFAULT 0,
            phone varchar(20),
            points int DEFAULT 0,
            is_deleted smallint DEFAULT 0,
            create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
            update_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // L2: 订单表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS orders (
            id bigint PRIMARY KEY GENERATED BY DEFAULT AS IDENTITY,
            user_id bigint NOT NULL,
            order_no varchar(32) UNIQUE NOT NULL,
            total_amount numeric(10,2) NOT NULL DEFAULT 0,
            order_status smallint NOT NULL DEFAULT 1,
            create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
            update_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
            is_deleted smallint DEFAULT 0
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_orders_user_id ON orders(user_id)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_orders_status ON orders(order_status)")
        .execute(pool)
        .await?;

    // L3: 商品表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id bigint PRIMARY KEY GENERATED BY DEFAULT AS IDENTITY,
            product_name varchar(100) NOT NULL,
            category_id bigint,
            price numeric(10,2) NOT NULL,
            stock int NOT NULL DEFAULT 0,
            create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
            is_deleted smallint DEFAULT 0
        )
        "#,
    )
    .execute(pool)
    .await?;

    // L3: 订单明细表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS order_items (
            id bigint PRIMARY KEY GENERATED BY DEFAULT AS IDENTITY,
            order_id bigint NOT NULL REFERENCES orders(id),
            product_id bigint NOT NULL REFERENCES products(id),
            quantity int NOT NULL DEFAULT 1,
            unit_price numeric(10,2) NOT NULL,
            subtotal numeric(10,2) NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_order_items_order ON order_items(order_id)")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_order_items_product ON order_items(product_id)")
        .execute(pool)
        .await?;

    Ok(())
}

/// 插入种子数据
pub async fn seed_data(pool: &PgPool) -> Result<()> {
    // 用户数据
    sqlx::query(
        r#"
        INSERT INTO users (email, api_key) VALUES
            ('alice@example.com', 'key_alice_001'),
            ('bob@example.com', 'key_bob_002'),
            ('loco@example.com', 'key_loco_003'),
            ('dave@example.com', 'key_dave_004'),
            ('eve@example.com', 'key_eve_005'),
            ('frank@example.com', 'key_frank_006'),
            ('grace@example.com', 'key_grace_007'),
            ('heidi@example.com', 'key_heidi_008')
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // 用户扩展数据
    sqlx::query(
        r#"
        INSERT INTO users_info (id, nickname, gender, phone, points, is_deleted) VALUES
            (1, '爱丽丝', 2, '13800000001', 120, 0),
            (2, '鲍勃', 1, '13800000002', 85, 0),
            (3, 'Loco用户', 1, '13800000003', 200, 0),
            (4, '戴夫', 1, '13800000004', 30, 0),
            (5, '伊芙', 2, '13800000005', 150, 0),
            (6, '弗兰克', 1, '13800000006', 0, 1),
            (7, '格蕾丝', 2, '13800000007', 75, 0),
            (8, '海蒂', 2, '13800000008', 60, 1)
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // 订单数据
    sqlx::query(
        r#"
        INSERT INTO orders (user_id, order_no, total_amount, order_status, create_time) VALUES
            (1, 'ORD20260601001', 299.00, 4, '2026-06-01 10:00:00+08'),
            (1, 'ORD20260602001', 1599.00, 3, '2026-06-02 14:30:00+08'),
            (2, 'ORD20260603001', 89.00, 2, '2026-06-03 09:15:00+08'),
            (2, 'ORD20260604001', 459.00, 4, '2026-06-04 16:20:00+08'),
            (2, 'ORD20260605001', 129.00, 1, '2026-06-05 11:45:00+08'),
            (3, 'ORD20260606001', 899.00, 4, '2026-06-06 08:00:00+08'),
            (3, 'ORD20260607001', 599.00, 2, '2026-06-07 13:30:00+08'),
            (3, 'ORD20260608001', 199.00, 5, '2026-06-08 17:00:00+08'),
            (5, 'ORD20260609001', 349.00, 4, '2026-06-09 10:30:00+08'),
            (5, 'ORD20260610001', 799.00, 3, '2026-06-10 15:00:00+08'),
            (7, 'ORD20260611001', 59.00, 2, '2026-06-11 12:00:00+08')
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // 商品数据
    sqlx::query(
        r#"
        INSERT INTO products (product_name, category_id, price, stock) VALUES
            ('机械键盘', 1, 299.00, 50),
            ('无线鼠标', 1, 149.00, 120),
            ('27寸显示器', 2, 1599.00, 15),
            ('降噪耳机', 1, 599.00, 30),
            ('DDR5内存条', 2, 459.00, 8),
            ('移动硬盘', 3, 399.00, 45),
            ('USB-C扩展坞', 3, 199.00, 60),
            ('笔记本支架', 4, 89.00, 100),
            ('摄像头', 3, 349.00, 25),
            ('桌面音箱', 4, 799.00, 5)
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // 订单明细数据
    sqlx::query(
        r#"
        INSERT INTO order_items (order_id, product_id, quantity, unit_price, subtotal) VALUES
            (1, 1, 1, 299.00, 299.00),
            (2, 3, 1, 1599.00, 1599.00),
            (3, 8, 1, 89.00, 89.00),
            (4, 5, 1, 459.00, 459.00),
            (5, 2, 1, 129.00, 129.00),
            (6, 4, 1, 599.00, 599.00),
            (6, 7, 1, 199.00, 199.00),
            (7, 4, 1, 599.00, 599.00),
            (8, 7, 1, 199.00, 199.00),
            (9, 9, 1, 349.00, 349.00),
            (10, 10, 1, 799.00, 799.00),
            (11, 2, 1, 59.00, 59.00)
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
