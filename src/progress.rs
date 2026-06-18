use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::exercise::Progress;

const PROGRESS_DIR: &str = ".pg_learn";
const PROGRESS_FILE: &str = "progress.json";

/// 获取进度文件路径
fn progress_path(level_id: u8) -> String {
    format!("{}/L{}_{}", PROGRESS_DIR, level_id, PROGRESS_FILE)
}

/// 保存进度到本地文件
pub fn save_progress(progress: &Progress) -> Result<()> {
    // 创建目录
    if !Path::new(PROGRESS_DIR).exists() {
        fs::create_dir_all(PROGRESS_DIR)?;
    }

    let path = progress_path(progress.level_id);
    let json = serde_json::to_string_pretty(progress)?;
    fs::write(&path, json)?;
    Ok(())
}

/// 加载进度
pub fn load_progress(level_id: u8) -> Result<Progress> {
    let path = progress_path(level_id);
    if !Path::new(&path).exists() {
        return Ok(Progress::new(level_id));
    }
    let content = fs::read_to_string(&path)?;
    let progress: Progress = serde_json::from_str(&content)?;
    Ok(progress)
}

/// 列出所有已保存的进度
pub fn list_all_progress() -> Vec<(u8, Progress)> {
    let mut result = Vec::new();
    if let Ok(entries) = fs::read_dir(PROGRESS_DIR) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("L") && name.ends_with("_progress.json") {
                if let Some(level_str) = name.strip_prefix("L").and_then(|s| s.split('_').next()) {
                    if let Ok(level_id) = level_str.parse::<u8>() {
                        if let Ok(progress) = load_progress(level_id) {
                            result.push((level_id, progress));
                        }
                    }
                }
            }
        }
    }
    result.sort_by_key(|(id, _)| *id);
    result
}
