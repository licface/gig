// File: src\config.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub defaults: Option<Vec<String>>,
    pub no_backup: Option<bool>,
}

impl Config {
    pub fn load() -> Self {
        if let Some(cfg_dir) = dirs::config_dir() {
            let p = cfg_dir.join("gig").join("config.toml");
            if let Ok(content) = std::fs::read_to_string(&p) {
                if let Ok(cfg) = toml::from_str(&content) {
                    return cfg;
                }
            }
        }
        Self::default()
    }
}
