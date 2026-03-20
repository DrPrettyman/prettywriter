use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "config.json";

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub db_directory: Option<String>,
}

impl AppConfig {
    pub fn load(app_data_dir: &Path) -> Self {
        let path = app_data_dir.join(CONFIG_FILE);
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, app_data_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(app_data_dir).map_err(|e| e.to_string())?;
        let path = app_data_dir.join(CONFIG_FILE);
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Returns the directory where the DB should live.
    /// Falls back to the default app data dir if no custom path is set.
    pub fn db_dir(&self, default_app_dir: &Path) -> PathBuf {
        self.db_directory
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| default_app_dir.to_path_buf())
    }
}
