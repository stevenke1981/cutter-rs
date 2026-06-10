use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;

pub const MAX_RECENT: usize = 8;

pub fn recent_file_path() -> PathBuf {
    ProjectDirs::from("com", "gridcutter", "cutter-rs")
        .map(|d| d.config_dir().join("recent.json"))
        .unwrap_or_else(|| PathBuf::from(".gridcutter_recent.json"))
}

pub fn load_recent() -> Vec<String> {
    let path = recent_file_path();
    if !path.exists() {
        return Vec::new();
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    data.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn save_recent(paths: &[String]) {
    let path = recent_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let capped: Vec<&str> = paths.iter().take(MAX_RECENT).map(String::as_str).collect();
    if let Ok(json) = serde_json::to_string_pretty(&capped) {
        let _ = fs::write(path, json);
    }
}

pub fn add_recent(path: &str, recent: &[String]) -> Vec<String> {
    let mut new = vec![path.to_string()];
    new.extend(recent.iter().filter(|p| *p != path).cloned());
    new.truncate(MAX_RECENT);
    new
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_recent_dedup() {
        let recent = vec!["/a/b.png".into(), "/c/d.png".into()];
        let result = add_recent("/c/d.png", &recent);
        assert_eq!(result[0], "/c/d.png");
        assert_eq!(result[1], "/a/b.png");
    }

    #[test]
    fn add_recent_cap() {
        let items: Vec<String> = (0..10).map(|i| format!("/img/{i}.png")).collect();
        let result = add_recent("/new.png", &items);
        assert!(result.len() <= MAX_RECENT);
        assert_eq!(result[0], "/new.png");
    }
}