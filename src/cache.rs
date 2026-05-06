use crate::config::cache_dir;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, time::SystemTime};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Cache {
    pub cpu:       Option<String>,
    pub gpu:       Option<String>,
    pub packages:  Option<String>,
    pub cpu_temp:  Option<String>,
    pub public_ip: Option<String>,
    #[serde(default)]
    pub timestamp: u64,
}

impl Cache {
    fn path() -> Option<PathBuf> {
        // Use $UID env var; fall back to whoami output
        let uid = std::env::var("UID")
            .unwrap_or_else(|_| {
                std::process::Command::new("id")
                    .arg("-u")
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                    .unwrap_or_else(|| "0".to_string())
            });
        cache_dir().map(|d| d.join(format!("cache_{uid}.toml")))
    }

    pub fn load(ttl: u64) -> Self {
        let Some(path) = Self::path() else { return Self::default() };
        if !path.exists() { return Self::default() }

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(cache) = toml::from_str::<Cache>(&text) {
                if now.saturating_sub(cache.timestamp) < ttl {
                    return cache;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
        if let Ok(text) = toml::to_string(self) {
            let _ = fs::write(&path, text);
        }
    }

    pub fn clear() {
        if let Some(path) = Self::path() { let _ = fs::remove_file(path); }
    }

    pub fn is_fresh(&self) -> bool {
        self.timestamp > 0
    }
}
