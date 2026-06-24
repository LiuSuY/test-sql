//! 集成测试：验证所有级别的参考答案能否正常通过
//!
//! 运行方式：cargo test --test validate_answers
//! 前提：PostgreSQL 服务已启动，config.yaml 配置正确

use anyhow::Result;
use sqlx::PgPool;

// 引用项目模块
use clap_test::db;
use clap_test::exercise::{validate_exercise, Exercise};
use clap_test::level;

/// 读取配置并创建连接池
async fn create_test_pool() -> Result<PgPool> {
    let config_str = std::fs::read_to_string("config.yaml")?;
    let app_config: serde_yaml::Value = serde_yaml::from_str(&config_str)?;
    let db_conf = &app_config["database"];
    let url = format!(
        "postgres://{}:{}@{}:{}/{}",
        db_conf["username"].as_str().unwrap_or("postgres"),
        db_conf["password"].as_str().unwrap_or("postgres"),
        db_conf["host"].as_str().unwrap_or("localhost"),
        db_conf["port"].as_u64().unwrap_or(5432),
        db_conf["database"].as_str().unwrap_or("postgres")
    );
    db::create_pool(&url).await
}

/// 初始化数据库（清理旧数据 + 建表 + 种子数据）
async fn setup_db(pool: &PgPool) -> Result<()> {
    // 按外键依赖逆序清理旧数据
    sqlx::query("DELETE FROM order_items").execute(pool).await.ok();
    sqlx::query("DELETE FROM orders").execute(pool).await.ok();
    sqlx::query("DELETE FROM products").execute(pool).await.ok();
    sqlx::query("DELETE FROM users_info").execute(pool).await.ok();
    sqlx::query("DELETE FROM users").execute(pool).await.ok();
    // 重置自增序列
    sqlx::query("ALTER SEQUENCE IF EXISTS users_id_seq RESTART WITH 1").execute(pool).await.ok();
    sqlx::query("ALTER SEQUENCE IF EXISTS orders_id_seq RESTART WITH 1").execute(pool).await.ok();
    sqlx::query("ALTER SEQUENCE IF EXISTS products_id_seq RESTART WITH 1").execute(pool).await.ok();
    sqlx::query("ALTER SEQUENCE IF EXISTS order_items_id_seq RESTART WITH 1").execute(pool).await.ok();

    db::init_beginner_schema(pool).await?;
    db::seed_data(pool).await?;
    Ok(())
}

/// 执行单道题的参考答案并验证
async fn validate_answer(pool: &PgPool, exercise: &Exercise) -> Result<bool> {
    let sql = &exercise.answer_sql;
    let sql_upper = sql.trim_start().to_uppercase();

    let is_write = sql_upper.starts_with("INSERT")
        || sql_upper.starts_with("UPDATE")
        || sql_upper.starts_with("DELETE")
        || sql_upper.starts_with("CREATE")
        || sql_upper.starts_with("ALTER")
        || sql_upper.starts_with("DROP")
        || sql_upper.starts_with("TRUNCATE");

    if is_write {
        match db::execute_sql(pool, sql).await {
            Ok(affected) => {
                validate_exercise(pool, exercise, sql, Some(affected)).await
            }
            Err(e) => {
                eprintln!("  写操作执行失败: {}", e);
                Ok(false)
            }
        }
    } else {
        // 查询操作：先验证 SQL 能执行，再验证结果
        match db::query_to_string(pool, sql).await {
            Ok(_) => validate_exercise(pool, exercise, sql, None).await,
            Err(e) => {
                eprintln!("  查询执行失败: {}", e);
                Ok(false)
            }
        }
    }
}

/// 测试指定级别的所有参考答案
async fn run_level_test(level_id: u8, need_setup: bool) {
    let pool = create_test_pool().await.expect("连接数据库失败");
    if need_setup {
        setup_db(&pool).await.expect("初始化数据库失败");
    }

    let lvl = level::get_level(level_id).unwrap_or_else(|| panic!("L{} 不存在", level_id));
    let mut passed = 0;
    let mut failed = 0;

    for exercise in &lvl.exercises {
        match validate_answer(&pool, exercise).await {
            Ok(true) => passed += 1,
            Ok(false) => {
                failed += 1;
                eprintln!("  ❌ L{}-Q{} 验证未通过: {}", level_id, exercise.id, exercise.question);
            }
            Err(e) => {
                failed += 1;
                eprintln!("  ❌ L{}-Q{} 执行错误: {}", level_id, exercise.id, e);
            }
        }
    }

    eprintln!("  L{} 结果: {}/{} 通过", level_id, passed, lvl.exercises.len());
    assert_eq!(failed, 0, "L{} 有 {} 道题验证未通过", level_id, failed);
}

// ============ L1-L3 测试（需要初始化数据库） ============

#[tokio::test]
async fn test_l1_answers() {
    run_level_test(1, true).await;
}

#[tokio::test]
async fn test_l2_answers() {
    run_level_test(2, true).await;
}

#[tokio::test]
async fn test_l3_answers() {
    run_level_test(3, true).await;
}

// ============ L4-L6 测试（精通级，复用已有表） ============

#[tokio::test]
async fn test_l4_answers() {
    run_level_test(4, true).await;
}

#[tokio::test]
async fn test_l5_answers() {
    run_level_test(5, true).await;
}

#[tokio::test]
async fn test_l6_answers() {
    run_level_test(6, true).await;
}

// ============ L7-L9 测试（Master 级） ============

#[tokio::test]
async fn test_l7_answers() {
    run_level_test(7, true).await;
}

#[tokio::test]
async fn test_l8_answers() {
    run_level_test(8, true).await;
}

#[tokio::test]
async fn test_l9_answers() {
    run_level_test(9, true).await;
}

// ============ L10-L12 测试（DBA 级） ============

#[tokio::test]
async fn test_l10_answers() {
    run_level_test(10, true).await;
}

#[tokio::test]
async fn test_l11_answers() {
    run_level_test(11, true).await;
}

#[tokio::test]
async fn test_l12_answers() {
    run_level_test(12, true).await;
}
