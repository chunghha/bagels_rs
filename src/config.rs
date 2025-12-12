use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub hotkeys: HotkeyConfig,
}

#[derive(Debug, Deserialize)]
pub struct ThemeConfig {
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary_color: Some("cyan".to_string()),
            secondary_color: Some("gray".to_string()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct HotkeyConfig {
    pub quit: Option<String>,
    pub next_tab: Option<String>,
    pub add_record: Option<String>,
    pub add_entity: Option<String>,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            quit: Some("q".to_string()),
            next_tab: Some("Tab".to_string()),
            add_record: Some("n".to_string()),
            add_entity: Some("a".to_string()),
        }
    }
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Self {
        match fs::read_to_string(path) {
            Ok(contents) => toml::from_str(&contents).unwrap_or_default(),
            Err(_) => Config::default(),
        }
    }
}
