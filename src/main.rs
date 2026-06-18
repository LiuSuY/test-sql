mod config;
mod db;
mod exercise;
mod flow;
mod level;
mod progress;
mod render;

use anyhow::Result;
use clap::Parser;
use owo_colors::OwoColorize;

// ============ CLI ============

#[derive(Parser, Debug)]
#[command(version, about = "PostgreSQL 分级学习实战 — 原理 → 示例 → 练习")]
struct Cli {
    /// 练习级别 (1-12)
    #[arg(short, long)]
    level: Option<u8>,

    /// 初始化数据库（建表 + 种子数据）
    #[arg(long)]
    init: bool,

    /// 查看学习进度
    #[arg(long)]
    progress: bool,

    /// 配置文件路径
    #[arg(short, long, default_value = "config.yaml")]
    config: String,
}

// ============ main ============

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // 加载配置
    let app_config = config::AppConfig::load(&cli.config)?;
    let database_url = app_config.database.to_url();

    // 欢迎界面
    render::welcome();

    // 连接数据库
    println!(
        "\n{} PostgreSQL ({}:{}) ...",
        "连接".yellow(),
        app_config.database.host,
        app_config.database.port
    );
    let pool = db::create_pool(&database_url).await?;
    println!("{} PostgreSQL 连接成功!", "成功".green().bold());

    // 初始化模式
    if cli.init {
        println!("\n{} 初始化数据库表结构...", "📦".dimmed());
        db::init_beginner_schema(&pool).await?;
        println!("{} 表结构创建完成", "✅".green());

        println!("{} 插入种子数据...", "📦".dimmed());
        db::seed_data(&pool).await?;
        println!("{} 种子数据插入完成", "✅".green());
        return Ok(());
    }

    // 查看进度
    if cli.progress {
        let all_progress = progress::list_all_progress();
        if all_progress.is_empty() {
            println!("\n{} 暂无学习进度记录", "📊".dimmed());
            println!("  使用 --init 初始化数据库后开始练习");
        } else {
            println!("\n{}", "▎学习进度".cyan().bold());
            println!("{}", "─".repeat(50).dimmed());
            for (level_id, prog) in &all_progress {
                let lvl = level::get_level(*level_id);
                let title = lvl.as_ref().map(|l| l.title.clone()).unwrap_or_default();
                let total = lvl.as_ref().map(|l| l.exercises.len()).unwrap_or(0);
                println!(
                    "  L{} {}: {}/{} 完成 ({:.0}%)",
                    level_id,
                    title,
                    prog.completed.len().to_string().green(),
                    total,
                    prog.completion_rate(total)
                );
                if !prog.failed.is_empty() {
                    println!(
                        "    错题: {}",
                        prog.failed
                            .iter()
                            .map(|id| format!("Q{}", id))
                            .collect::<Vec<_>>()
                            .join(", ")
                            .red()
                    );
                }
            }
        }
        return Ok(());
    }

    // 指定级别直接进入
    if let Some(level_id) = cli.level {
        if level_id < 1 || level_id > 12 {
            println!("{} 级别范围: 1-12", "⚠️".yellow());
            return Ok(());
        }
        flow::run_level(&pool, level_id).await?;
        return Ok(());
    }

    // 交互式选择
    flow::interactive_select(&pool).await?;

    Ok(())
}
