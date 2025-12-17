use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub mode: String,
    pub colors: ThemeColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub background: String,
    pub foreground: String,
    pub border: String,
    #[serde(rename = "accent.background")]
    pub accent: String,
    #[serde(rename = "primary.active.background")]
    pub primary_active: Option<String>,
    #[serde(rename = "primary.background")]
    pub primary_base: Option<String>,
    #[serde(rename = "secondary.active.background")]
    pub secondary_active: Option<String>,
    #[serde(rename = "secondary.background")]
    pub secondary_base: Option<String>,
    #[serde(rename = "muted.foreground")]
    pub muted_foreground: String,
    #[serde(rename = "base.green")]
    pub success: String,
    #[serde(rename = "base.red")]
    pub error: String,
    #[serde(rename = "base.yellow")]
    pub warning: String,
    #[serde(rename = "base.cyan")]
    pub info: String,
    #[serde(rename = "base.blue")]
    pub syntax_number: String,
}

impl Theme {
    pub fn get_color(&self, hex: &str) -> Color {
        match hex.chars().next() {
            Some('#') => {
                let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);
                Color::Rgb(r, g, b)
            }
            _ => Color::White,
        }
    }

    pub fn background(&self) -> Color {
        self.get_color(&self.colors.background)
    }
    pub fn foreground(&self) -> Color {
        self.get_color(&self.colors.foreground)
    }
    pub fn border(&self) -> Color {
        self.get_color(&self.colors.border)
    }
    pub fn accent(&self) -> Color {
        self.get_color(&self.colors.accent)
    }
    pub fn primary_active(&self) -> Color {
        self.get_color(
            self.colors
                .primary_active
                .as_ref()
                .or(self.colors.primary_base.as_ref())
                .unwrap_or(&self.colors.accent),
        )
    }
    pub fn secondary_active(&self) -> Color {
        self.get_color(
            self.colors
                .secondary_active
                .as_ref()
                .or(self.colors.secondary_base.as_ref())
                .unwrap_or(&self.colors.background),
        )
    }
    pub fn muted_foreground(&self) -> Color {
        self.get_color(&self.colors.muted_foreground)
    }
    pub fn success(&self) -> Color {
        self.get_color(&self.colors.success)
    }
    pub fn error(&self) -> Color {
        self.get_color(&self.colors.error)
    }
    pub fn warning(&self) -> Color {
        self.get_color(&self.colors.warning)
    }
    pub fn info(&self) -> Color {
        self.get_color(&self.colors.info)
    }
    pub fn syntax_number(&self) -> Color {
        self.get_color(&self.colors.syntax_number)
    }
}

#[derive(Debug, Deserialize)]
struct ThemeCollection {
    themes: Vec<Theme>,
}

pub fn load_themes() -> Vec<Theme> {
    let mut all_themes = Vec::new();
    let themes_dir = Path::new("themes");

    if let Ok(entries) = fs::read_dir(themes_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json")
                && let Ok(content) = fs::read_to_string(&path)
                && let Ok(collection) = serde_json::from_str::<ThemeCollection>(&content)
            {
                all_themes.extend(collection.themes);
            }
        }
    }
    all_themes
}

pub fn default_dark() -> Theme {
    load_themes()
        .into_iter()
        .find(|t| t.name == "Ghost in the Shell Dark")
        .unwrap_or_else(|| {
            // Fallback if file missing
            Theme {
                name: "Fallback Dark".to_string(),
                mode: "dark".to_string(),
                colors: ThemeColors {
                    background: "#0a0e14".to_string(),
                    foreground: "#c8c8c8".to_string(),
                    border: "#3c4b5f".to_string(),
                    accent: "#00ff9f".to_string(),
                    primary_active: Some("#00d4aa".to_string()),
                    primary_base: Some("#00ff9f".to_string()),
                    secondary_active: Some("#161b22".to_string()),
                    secondary_base: Some("#0a0e14".to_string()),
                    muted_foreground: "#969696".to_string(),
                    success: "#00ff9f".to_string(),
                    error: "#ff0066".to_string(),
                    warning: "#ffa726".to_string(),
                    info: "#0096c8".to_string(),
                    syntax_number: "#ffa726".to_string(),
                },
            }
        })
}

pub fn default_light() -> Theme {
    load_themes()
        .into_iter()
        .find(|t| t.name == "Ghost in the Shell Light")
        .unwrap_or_else(|| Theme {
            name: "Fallback Light".to_string(),
            mode: "light".to_string(),
            colors: ThemeColors {
                background: "#f5f7fa".to_string(),
                foreground: "#2c3e50".to_string(),
                border: "#d4dce6".to_string(),
                accent: "#00a86b".to_string(),
                primary_active: Some("#00c87a".to_string()),
                primary_base: Some("#00a86b".to_string()),
                secondary_active: Some("#f0f3f7".to_string()),
                secondary_base: Some("#f5f7fa".to_string()),
                muted_foreground: "#627385".to_string(),
                success: "#00a86b".to_string(),
                error: "#d90066".to_string(),
                warning: "#f57c00".to_string(),
                info: "#0096c7".to_string(),
                syntax_number: "#0077b6".to_string(),
            },
        })
}
