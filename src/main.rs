use anyhow::Result;
use clap::Parser;
use owo_colors::OwoColorize;
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;
use sqlx::Row;
use std::fs;
use std::io::{self, Write};

// ============ 配置结构体 ============

#[derive(Debug, Deserialize)]
struct AppConfig {
    database: DatabaseConfig,
}

#[derive(Debug, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
}

impl DatabaseConfig {
    fn to_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        )
    }
}

// ============ 练习等级枚举 ============

#[derive(Debug, Clone, clap::ValueEnum)]
enum Level {
    /// 初级 - 基础查询
    Beginner,
    /// 中级 - 聚合与排序
    Intermediate,
    /// 高级 - 多表联查
    Advanced,
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Level::Beginner => "初级",
            Level::Intermediate => "中级",
            Level::Advanced => "高级",
        };
        write!(f, "{s}")
    }
}

// ============ CLI ============

#[derive(Parser, Debug)]
#[command(version, about = "SQL 练习工具")]
struct Cli {
    /// 练习等级
    #[arg(short, long, value_enum)]
    level: Option<Level>,

    /// 配置文件路径
    #[arg(short, long, default_value = "config.yaml")]
    config: String,
}

// ============ 各等级练习 ============

async fn beginner(pool: &sqlx::PgPool) -> Result<()> {
    println!("\n{} 初级练习 - 基础查询", "=".repeat(20).yellow());

    // 创建示例表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id SERIAL PRIMARY KEY,
            name TEXT NOT NULL,
            price DECIMAL(10,2) NOT NULL,
            category TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 插入示例数据（忽略重复）
    sqlx::query(
        r#"
        INSERT INTO products (name, price, category)
        VALUES
            ('键盘', 299.00, '外设'),
            ('鼠标', 149.00, '外设'),
            ('显示器', 2999.00, '硬件'),
            ('耳机', 599.00, '外设'),
            ('内存条', 459.00, '硬件')
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // 基础 SELECT 查询
    let rows = sqlx::query("SELECT id, name, price, category FROM products ORDER BY id")
        .fetch_all(pool)
        .await?;

    println!("\n{} 查询所有商品:", "SELECT *".green().bold());
    println!("{:<5} {:<10} {:<10} {}", "ID", "名称", "价格", "分类");
    println!("{}", "-".repeat(45));
    for row in &rows {
        let id: i32 = row.get("id");
        let name: &str = row.get("name");
        let price: f64 = row.get("price");
        let category: &str = row.get("category");
        println!(
            "{:<5} {:<10} {:<10.2} {}",
            id.to_string().cyan(),
            name.green(),
            price.to_string().yellow(),
            category.purple()
        );
    }
    println!("\n{} 共 {} 条记录", "完成".green().bold(), rows.len());
    Ok(())
}

async fn intermediate(pool: &sqlx::PgPool) -> Result<()> {
    println!("\n{} 中级练习 - 聚合与排序", "=".repeat(20).yellow());

    // 按分类聚合统计
    let rows = sqlx::query(
        "SELECT category, COUNT(*) AS cnt, ROUND(AVG(price)::numeric, 2) AS avg_price FROM products GROUP BY category ORDER BY cnt DESC",
    )
    .fetch_all(pool)
    .await?;

    println!("\n{} 按分类聚合统计:", "GROUP BY".green().bold());
    println!("{:<10} {:<10} {}", "分类", "数量", "均价");
    println!("{}", "-".repeat(35));
    for row in &rows {
        let category: &str = row.get("category");
        let cnt: i64 = row.get("cnt");
        let avg_price: f64 = row.get("avg_price");
        println!(
            "{:<10} {:<10} {:.2}",
            category.purple(),
            cnt.to_string().cyan(),
            avg_price.to_string().yellow()
        );
    }

    // 价格排序 TOP 3
    let top_rows = sqlx::query(
        "SELECT name, price FROM products ORDER BY price DESC LIMIT 3",
    )
    .fetch_all(pool)
    .await?;

    println!("\n{} 价格 TOP 3:", "ORDER BY + LIMIT".green().bold());
    for (i, row) in top_rows.iter().enumerate() {
        let name: &str = row.get("name");
        let price: f64 = row.get("price");
        println!("  {}. {} - ¥{:.2}", (i + 1).to_string().cyan(), name.green(), price.to_string().yellow());
    }
    Ok(())
}

async fn advanced(pool: &sqlx::PgPool) -> Result<()> {
    println!("\n{} 高级练习 - 多表联查", "=".repeat(20).yellow());

    // 创建订单表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS orders (
            id SERIAL PRIMARY KEY,
            product_id INT REFERENCES products(id),
            quantity INT NOT NULL,
            order_date DATE NOT NULL DEFAULT CURRENT_DATE
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 插入示例订单
    sqlx::query(
        r#"
        INSERT INTO orders (product_id, quantity, order_date)
        VALUES
            (1, 2, '2025-01-10'),
            (3, 1, '2025-01-11'),
            (2, 5, '2025-01-12'),
            (1, 1, '2025-01-13'),
            (4, 3, '2025-01-14')
        ON CONFLICT DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    // JOIN 查询：订单 + 商品
    let rows = sqlx::query(
        r#"
        SELECT o.id AS order_id, p.name, p.price, o.quantity,
               (p.price * o.quantity) AS total, o.order_date
        FROM orders o
        JOIN products p ON o.product_id = p.id
        ORDER BY o.order_date
        "#,
    )
    .fetch_all(pool)
    .await?;

    println!("\n{} 订单明细 (JOIN):", "JOIN".green().bold());
    println!(
        "{:<8} {:<10} {:<10} {:<6} {:<10} {}",
        "订单ID", "商品", "单价", "数量", "小计", "日期"
    );
    println!("{}", "-".repeat(60));
    for row in &rows {
        let order_id: i32 = row.get("order_id");
        let name: &str = row.get("name");
        let price: f64 = row.get("price");
        let quantity: i32 = row.get("quantity");
        let total: f64 = row.get("total");
        let order_date: &str = row.get("order_date");
        println!(
            "{:<8} {:<10} {:<10.2} {:<6} {:<10.2} {}",
            order_id.to_string().cyan(),
            name.green(),
            price.to_string().yellow(),
            quantity.to_string().cyan(),
            total.to_string().red().bold(),
            order_date.to_string().purple()
        );
    }

    // 汇总统计
    let summary: (i64, f64) = sqlx::query_as(
        "SELECT COALESCE(SUM(quantity), 0), COALESCE(SUM(p.price * o.quantity), 0) FROM orders o JOIN products p ON o.product_id = p.id",
    )
    .fetch_one(pool)
    .await?;
    println!(
        "\n{} 总计: {} 件商品, 总金额 ¥{:.2}",
        "汇总".green().bold(),
        summary.0.to_string().cyan(),
        summary.1.to_string().red().bold()
    );
    Ok(())
}

// ============ 交互选择等级 ============

fn prompt_level() -> Level {
    println!("\n{} 请选择练习等级:", "菜单".yellow().bold());
    println!("  1) {} - 基础查询 (SELECT)", "初级".green());
    println!("  2) {} - 聚合与排序 (GROUP BY, ORDER BY)", "中级".green());
    println!("  3) {} - 多表联查 (JOIN)", "高级".green());
    print!("\n请输入编号 [1-3]: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    match input.trim() {
        "1" => Level::Beginner,
        "2" => Level::Intermediate,
        _ => Level::Advanced,
    }
}

// ============ main ============

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // 读取 YAML 配置
    let config_content = fs::read_to_string(&cli.config)
        .map_err(|e| anyhow::anyhow!("读取配置文件 {} 失败: {}", cli.config, e))?;
    let config: AppConfig = serde_yaml::from_str(&config_content)
        .map_err(|e| anyhow::anyhow!("解析配置文件失败: {}", e))?;
    let database_url = config.database.to_url();

    println!("{} 欢迎使用 SQL 练习工具!", "=>".green().bold());
    println!("{} 配置已加载: {}", "=>".cyan(), cli.config);

    // 连接 PostgreSQL
    println!("\n{} PostgreSQL ({}:{}) ...", "连接".yellow(), config.database.host, config.database.port);
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    println!("{} PostgreSQL 连接成功!", "成功".green().bold());

    // 确定练习等级：CLI 参数优先，否则交互选择
    let level = cli.level.unwrap_or_else(prompt_level);
    println!("\n{} 当前练习等级: {}", "=>".cyan(), level.to_string().green().bold());

    // 根据等级执行对应练习
    match level {
        Level::Beginner => beginner(&pool).await?,
        Level::Intermediate => intermediate(&pool).await?,
        Level::Advanced => advanced(&pool).await?,
    }

    Ok(())
}
