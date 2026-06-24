use owo_colors::OwoColorize;

use crate::exercise::{Exercise, Level, Phase, Progress};

/// 渲染欢迎界面
pub fn welcome() {
    println!();
    println!(
        "{}",
        "╔══════════════════════════════════════════════════════════════╗"
            .cyan()
            .bold()
    );
    println!(
        "{}{}{}",
        "║  ".cyan().bold(),
        "PostgreSQL 分级学习实战  ·  原理 → 示例 → 练习".green().bold(),
        "          ║".cyan().bold()
    );
    println!(
        "{}{}{}",
        "║  ".cyan().bold(),
        "从入门到 DBA，108 道实战练习，电商场景贯穿".dimmed(),
        "    ║".cyan().bold()
    );
    println!(
        "{}",
        "╚══════════════════════════════════════════════════════════════╝"
            .cyan()
            .bold()
    );
}

/// 渲染阶段概览
pub fn phase_overview(phases: &[Phase]) {
    println!("\n{}", "▎学习路径概览".cyan().bold());
    println!("{}", "─".repeat(70).dimmed());

    for phase in phases {
        let color = match phase.id {
            1 => "入门级".green().bold().to_string(),
            2 => "精通级".blue().bold().to_string(),
            3 => "Master 级".yellow().bold().to_string(),
            4 => "DBA 级".red().bold().to_string(),
            _ => phase.name.clone(),
        };
        let level_range = if phase.levels.is_empty() {
            format!("L{}-L{}", (phase.id - 1) * 3 + 1, phase.id * 3)
        } else {
            format!(
                "L{}-L{}",
                phase.levels.first().map(|l| l.id).unwrap_or(0),
                phase.levels.last().map(|l| l.id).unwrap_or(0)
            )
        };
        let exercise_count: usize = phase.levels.iter().map(|l| l.exercises.len()).sum();
        println!(
            "  {} {} {}  {}  {} 道题  → {}",
            format!("[P{}]", phase.id).dimmed(),
            color,
            format!("({})", level_range).dimmed(),
            format!("⏱ {}", phase.duration).dimmed(),
            exercise_count.to_string().cyan(),
            phase.target_role.dimmed()
        );
    }
    println!("{}", "─".repeat(70).dimmed());
}

/// 渲染级别选择菜单
pub fn level_menu(levels: &[Level]) {
    println!("\n{}", "▎请选择练习级别".yellow().bold());
    println!("{}", "─".repeat(50).dimmed());
    for level in levels {
        let status = if level.exercises.is_empty() {
            " (即将开放)".dimmed().to_string()
        } else {
            format!(" ({} 道题)", level.exercises.len())
                .cyan()
                .to_string()
        };
        println!(
            "  {} L{}: {}{}",
            "→".green(),
            level.id.to_string().green().bold(),
            level.title.green(),
            status
        );
    }
    println!(
        "  {} 返回上级",
        "0".dimmed()
    );
    println!("{}", "─".repeat(50).dimmed());
}

/// 渲染学习目标
pub fn objective(level: &Level) {
    println!("\n{}", format!("▎L{}: {}", level.id, level.title).cyan().bold());
    println!("{}", "═".repeat(60).dimmed());
    println!("{} {}", "🎯 学习目标:".yellow().bold(), level.objective);
    println!("{} {}", "📝 设计说明:".dimmed(), level.design_note);
}

/// 渲染原理讲解
pub fn principle(level: &Level) {
    println!("\n{}", "▎原理讲解".purple().bold());
    println!("{}", "═".repeat(60).dimmed());
    for line in level.principle.lines() {
        println!("  {}", line);
    }
}

/// 渲染示例代码
pub fn example(exercise: &Exercise) {
    if let Some(sql) = &exercise.example_sql {
        println!("\n{}", "▎代码示例".cyan().bold());
        println!("{}", "─".repeat(50).dimmed());
        for line in sql.lines() {
            println!("  {}", line.green());
        }
        println!("{}", "─".repeat(50).dimmed());
    }
}

/// 渲染练习题目
pub fn exercise_question(exercise: &Exercise, total: usize) {
    println!("\n{}", format!("▎练习 Q{} / {}", exercise.id, total).yellow().bold());
    println!("{}", "═".repeat(60).dimmed());
    println!("{} {}", "❓".dimmed(), exercise.question.white().bold());
    println!("{} {}", "💡 提示:".dimmed(), exercise.hint.dimmed());
}

/// 渲染 SQL 输入提示
pub fn sql_input_prompt() {
    println!(
        "\n{} 输入 SQL 语句（输入 ; 结尾执行，或输入命令）",
        "✏️".dimmed()
    );
    println!(
        "  {}  {}  {}  {}  {}  {}  {}  {}  {}  {}",
        ":h".cyan(),
        "查看提示".dimmed(),
        ":t".cyan(),
        "查看题目".dimmed(),
        ":u".cyan(),
        "清屏重置".dimmed(),
        ":a".cyan(),
        "查看答案".dimmed(),
        ":s".cyan(),
        "跳过此题".dimmed()
    );
    println!(
        "  {}  {}",
        ":q".cyan(),
        "退出练习".dimmed()
    );
    print!("\nSQL> ");
}

/// 渲染查询结果
pub fn query_result(result: &str) {
    println!("\n{}", "▎执行结果".green().bold());
    println!("{}", "─".repeat(50).dimmed());
    println!("{}", result);
}

/// 渲染写操作结果
pub fn write_result(affected: u64) {
    println!("\n{}", "▎执行结果".green().bold());
    println!("{}", "─".repeat(50).dimmed());
    println!("  {} 影响行数: {}", "✅".green(), affected.to_string().green().bold());
}

/// 渲染验证通过
pub fn pass(exercise_id: u8) {
    println!(
        "\n  {} Q{} 验证通过！",
        "✅".green().bold(),
        exercise_id.to_string().green().bold()
    );
}

/// 渲染验证失败
pub fn fail(exercise_id: u8, error: Option<&str>) {
    println!(
        "\n  {} Q{} 验证未通过",
        "❌".red().bold(),
        exercise_id.to_string().red().bold()
    );
    if let Some(e) = error {
        println!("  {} {}", "原因:".dimmed(), e.red());
    }
    println!("  {} 修改 SQL 后重新输入，或输入 :h 查看提示", "💡".dimmed());
}

/// 渲染数据库表结构
pub fn show_table_structure() {
    println!("\n{}", "▎数据库表结构".cyan().bold());
    println!("{}", "═".repeat(70).dimmed());

    struct TableDef {
        name: &'static str,
        desc: &'static str,
        columns: Vec<(&'static str, &'static str, &'static str)>,
    }

    let tables = vec![
        TableDef {
            name: "users",
            desc: "用户主表",
            columns: vec![
                ("id",         "bigint",       "PRIMARY KEY (自增)"),
                ("email",      "varchar(255)", "NOT NULL"),
                ("api_key",    "varchar(64)",  ""),
                ("created_at", "timestamptz",  "DEFAULT CURRENT_TIMESTAMP"),
            ],
        },
        TableDef {
            name: "users_info",
            desc: "用户扩展表",
            columns: vec![
                ("id",          "bigint",      "PRIMARY KEY → users(id)"),
                ("nickname",    "varchar(64)", ""),
                ("gender",      "smallint",    "DEFAULT 0 (0=未知,1=男,2=女)"),
                ("phone",       "varchar(20)", ""),
                ("points",      "int",         "DEFAULT 0"),
                ("is_deleted",  "smallint",    "DEFAULT 0 (0=正常,1=已删除)"),
                ("create_time", "timestamptz", "DEFAULT CURRENT_TIMESTAMP"),
                ("update_time", "timestamptz", "DEFAULT CURRENT_TIMESTAMP"),
            ],
        },
        TableDef {
            name: "orders",
            desc: "订单表",
            columns: vec![
                ("id",           "bigint",       "PRIMARY KEY (自增)"),
                ("user_id",      "bigint",       "NOT NULL → users(id)"),
                ("order_no",     "varchar(32)",  "UNIQUE NOT NULL"),
                ("total_amount", "numeric(10,2)","NOT NULL DEFAULT 0"),
                ("order_status", "smallint",     "NOT NULL DEFAULT 1 (1=待付款,2=已付款,3=已发货,4=已完成,5=已取消)"),
                ("create_time",  "timestamptz",  "DEFAULT CURRENT_TIMESTAMP"),
                ("update_time",  "timestamptz",  "DEFAULT CURRENT_TIMESTAMP"),
                ("is_deleted",   "smallint",     "DEFAULT 0"),
            ],
        },
        TableDef {
            name: "products",
            desc: "商品表",
            columns: vec![
                ("id",           "bigint",       "PRIMARY KEY (自增)"),
                ("product_name", "varchar(100)", "NOT NULL"),
                ("category_id",  "bigint",       ""),
                ("price",        "numeric(10,2)","NOT NULL"),
                ("stock",        "int",          "NOT NULL DEFAULT 0"),
                ("create_time",  "timestamptz",  "DEFAULT CURRENT_TIMESTAMP"),
                ("is_deleted",   "smallint",     "DEFAULT 0"),
            ],
        },
        TableDef {
            name: "order_items",
            desc: "订单明细表",
            columns: vec![
                ("id",         "bigint",       "PRIMARY KEY (自增)"),
                ("order_id",   "bigint",       "NOT NULL → orders(id)"),
                ("product_id", "bigint",       "NOT NULL → products(id)"),
                ("quantity",   "int",          "NOT NULL DEFAULT 1"),
                ("unit_price", "numeric(10,2)","NOT NULL"),
                ("subtotal",   "numeric(10,2)","NOT NULL"),
            ],
        },
    ];

    for table in &tables {
        println!(
            "  {} {}.{}",
            "┌".green(),
            table.name.green().bold(),
            format!("({})", table.desc).dimmed()
        );
        let last = table.columns.len() - 1;
        for (i, (col, typ, constraint)) in table.columns.iter().enumerate() {
            let prefix = if i == last { "└" } else { "├" };
            if constraint.is_empty() {
                println!(
                    "  {} {} {}",
                    prefix.green(),
                    col.white().bold(),
                    typ.cyan()
                );
            } else {
                println!(
                    "  {} {} {} {}",
                    prefix.green(),
                    col.white().bold(),
                    typ.cyan(),
                    constraint.dimmed()
                );
            }
        }
        println!();
    }
    println!("{}", "═".repeat(70).dimmed());
}

/// 渲染参考答案
pub fn answer(exercise: &Exercise) {
    println!("\n{}", "▎参考答案".yellow().bold());
    println!("{}", "─".repeat(50).dimmed());
    for line in exercise.answer_sql.lines() {
        println!("  {}", line.green());
    }
    println!("{}", "─".repeat(50).dimmed());

    // 答案解释
    if !exercise.explanation.is_empty() {
        println!("\n{}", "▎答案解释".purple().bold());
        println!("{}", "─".repeat(50).dimmed());
        for line in exercise.explanation.lines() {
            println!("  {}", line.blue());
        }
        println!("{}", "─".repeat(50).dimmed());
    }
}

/// 渲染级别完成报告
pub fn level_complete(level: &Level, progress: &Progress) {
    let total = level.exercises.len();
    let rate = progress.completion_rate(total);

    println!("\n{}", "═".repeat(60).cyan().bold());
    println!(
        "{} L{} {} — 练习报告",
        "📊".dimmed(),
        level.id.to_string().cyan().bold(),
        level.title
    );
    println!("{}", "═".repeat(60).dimmed());
    println!(
        "  完成率: {} / {} = {:.0}%",
        progress.completed.len().to_string().green().bold(),
        total.to_string().cyan(),
        rate
    );

    if !progress.failed.is_empty() {
        println!(
            "  错题: {}",
            progress
                .failed
                .iter()
                .map(|id| format!("Q{}", id))
                .collect::<Vec<_>>()
                .join(", ")
                .red()
        );
    }

    if rate >= 90.0 {
        println!(
            "\n  {} 恭喜！正确率 ≥ 90%，可以进入下一级别！",
            "🎉".green().bold()
        );
    } else {
        println!(
            "\n  {} 正确率 < 90%，建议重新练习错题后再进入下一级别",
            "⚠️".yellow()
        );
    }
    println!("{}", "═".repeat(60).dimmed());
}

/// 渲染进度条
pub fn progress_bar(completed: usize, total: usize) {
    let width = 30;
    let filled = if total > 0 {
        (completed * width) / total
    } else {
        0
    };
    let bar: String = "█".repeat(filled) + &"░".repeat(width - filled);
    let pct = if total > 0 {
        completed as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    println!(
        "  进度 [{}] {:.0}% ({}/{})",
        bar.green(),
        pct,
        completed.to_string().green(),
        total.to_string().cyan()
    );
}
