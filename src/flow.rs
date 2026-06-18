use anyhow::Result;
use owo_colors::OwoColorize;
use sqlx::PgPool;
use std::io::{self, Write};

use crate::exercise::{validate_exercise, Exercise, Level};
use crate::level;
use crate::progress;
use crate::render;

/// 运行指定级别的教学流程
pub async fn run_level(pool: &PgPool, level_id: u8) -> Result<()> {
    let Some(lvl) = level::get_level(level_id) else {
        println!("{} 级别 L{} 暂未开放", "⚠️".yellow(), level_id);
        return Ok(());
    };

    // 加载进度
    let mut prog = progress::load_progress(level_id).unwrap_or_else(|_| {
        crate::exercise::Progress::new(level_id)
    });

    // ① 学习目标
    render::objective(&lvl);

    // ② 原理讲解
    render::principle(&lvl);

    // 等待用户确认
    prompt_continue("按 Enter 开始练习...");

    // 展示表结构，方便练习时查看字段名
    render::show_table_structure();

    // ③④ 遍历练习
    let total = lvl.exercises.len();
    for exercise in &lvl.exercises {
        // 跳过已完成的题目
        if prog.completed.contains(&exercise.id) {
            println!(
                "\n  {} Q{} 已完成，跳过",
                "✓".green(),
                exercise.id
            );
            continue;
        }

        // 展示示例
        render::example(exercise);

        // 展示题目
        render::exercise_question(exercise, total);
        render::progress_bar(prog.completed.len(), total);

        // 交互循环
        loop {
            render::sql_input_prompt();
            io::stdout().flush()?;

            let input = read_sql_input()?;

            match input.trim() {
                ":hint" => {
                    println!("{} {}", "💡".dimmed(), exercise.hint.cyan());
                    continue;
                }
                ":answer" => {
                    render::answer(exercise);
                    // 查看答案后标记为已尝试但不算通过
                    prog.record_attempt(exercise.id, false);
                    let _ = progress::save_progress(&prog);
                    break;
                }
                ":skip" => {
                    println!("  {} Q{} 已跳过", "⏭️".dimmed(), exercise.id);
                    prog.record_attempt(exercise.id, false);
                    let _ = progress::save_progress(&prog);
                    break;
                }
                ":quit" => {
                    let _ = progress::save_progress(&prog);
                    println!("\n{} 进度已保存，下次继续！", "👋".dimmed());
                    return Ok(());
                }
                sql if sql.ends_with(';') => {
                    let sql = &sql[..sql.len() - 1].trim();
                    if sql.is_empty() {
                        continue;
                    }

                    // 执行用户 SQL
                    match crate::db::query_to_string(pool, sql).await {
                        Ok(result) => {
                            render::query_result(&result);

                            // 验证结果
                            match validate_exercise(pool, exercise, sql).await {
                                Ok(true) => {
                                    render::pass(exercise.id);
                                    prog.record_attempt(exercise.id, true);
                                    let _ = progress::save_progress(&prog);
                                    break;
                                }
                                Ok(false) => {
                                    render::fail(exercise.id, None);
                                }
                                Err(e) => {
                                    render::fail(exercise.id, Some(&e.to_string()));
                                }
                            }
                        }
                        Err(e) => {
                            render::fail(exercise.id, Some(&format!("SQL 执行错误: {}", e)));
                        }
                    }
                }
                _ => {
                    if !input.trim().is_empty() {
                        println!(
                            "  {} SQL 语句需以 ; 结尾执行",
                            "⚠️".yellow()
                        );
                    }
                }
            }
        }
    }

    // ⑤ 验收评估
    render::level_complete(&lvl, &prog);

    Ok(())
}

/// 运行示例 SQL（原理讲解后的演示环节）
pub async fn run_example(pool: &PgPool, exercise: &Exercise) -> Result<()> {
    if let Some(sql) = &exercise.example_sql {
        println!("\n{} 执行示例 SQL...", "▶".green());
        match crate::db::query_to_string(pool, sql).await {
            Ok(result) => render::query_result(&result),
            Err(e) => println!("  {} 示例执行失败: {}", "⚠️".yellow(), e),
        }
    }
    Ok(())
}

/// 交互式级别选择
pub async fn interactive_select(pool: &PgPool) -> Result<()> {
    let phases = level::all_phases();

    loop {
        render::phase_overview(&phases);

        // 收集所有可用级别
        let available_levels: Vec<Level> = phases
            .iter()
            .flat_map(|p| p.levels.clone())
            .collect();

        render::level_menu(&available_levels);

        print!("\n请选择级别编号: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "0" | "q" | "quit" => {
                println!("\n{} 再见！", "👋".dimmed());
                return Ok(());
            }
            s => {
                if let Ok(level_id) = s.parse::<u8>() {
                    if available_levels.iter().any(|l| l.id == level_id) {
                        run_level(pool, level_id).await?;
                    } else {
                        println!("{} 无效的级别编号", "⚠️".yellow());
                    }
                } else {
                    println!("{} 请输入数字", "⚠️".yellow());
                }
            }
        }
    }
}

/// 读取多行 SQL 输入
fn read_sql_input() -> Result<String> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim_end().to_string())
}

/// 等待用户按 Enter 继续
fn prompt_continue(msg: &str) {
    println!("\n{}", msg.dimmed());
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok();
}
