use crate::models::{HistoryEntry, Message};
use chrono::Local;
use dirs;
use std::fs;
use std::path::PathBuf;

pub fn get_history_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = dirs::home_dir().ok_or("无法找到主目录")?;
    let history_dir = home.join(".gchat").join("history");

    if !history_dir.exists() {
        fs::create_dir_all(&history_dir)?;
    }

    Ok(history_dir)
}

pub fn save_history(messages: &[Message], model: &str) -> Result<(), Box<dyn std::error::Error>> {
    let history_dir = get_history_dir()?;
    let timestamp = Local::now().format("%Y%m%d-%H%M%S");
    let filename = format!("{}.json", timestamp);
    let filepath = history_dir.join(&filename);

    let entry = HistoryEntry {
        model: model.to_string(),
        timestamp: timestamp.to_string(),
        messages: messages.to_vec(),
    };

    fs::write(&filepath, serde_json::to_string_pretty(&entry)?)?;
    Ok(())
}

pub fn load_latest_history() -> Result<Vec<Message>, Box<dyn std::error::Error>> {
    let history_dir = get_history_dir()?;
    let mut entries: Vec<_> = fs::read_dir(history_dir)?
        .filter_map(|e| e.ok())
        .collect();

    // 按修改时间降序排序
    entries.sort_by(|a, b| b.path().cmp(&a.path()));

    if let Some(entry) = entries.first() {
        let content = fs::read_to_string(entry.path())?;
        if let Ok(entry) = serde_json::from_str::<HistoryEntry>(&content) {
            return Ok(entry.messages);
        }
    }

    Ok(Vec::new())
}

pub fn load_preferences() -> Result<String, Box<dyn std::error::Error>> {
    let home = dirs::home_dir().ok_or("无法找到主目录")?;
    let prefs_path = home.join(".gchat").join("GCHAT.md");

    if prefs_path.exists() {
        Ok(fs::read_to_string(prefs_path)?)
    } else {
        Ok(String::new())
    }
}
