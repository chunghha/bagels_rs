/// Ghost in the Shell Dark theme colors
pub mod ghost_in_the_shell_dark {
    use ratatui::style::Color;

    pub const BACKGROUND: Color = Color::Rgb(10, 14, 20); // #0a0e14
    pub const FOREGROUND: Color = Color::Rgb(179, 229, 252); // #b3e5fc
    pub const BORDER: Color = Color::Rgb(26, 35, 50); // #1a2332
    pub const ACCENT: Color = Color::Rgb(0, 255, 159); // #00ff9f
    pub const PRIMARY: Color = Color::Rgb(0, 255, 159); // #00ff9f
    pub const PRIMARY_ACTIVE: Color = Color::Rgb(0, 212, 170); // #00d4aa
    #[allow(dead_code)]
    pub const PRIMARY_HOVER: Color = Color::Rgb(51, 255, 184); // #33ffb8
    #[allow(dead_code)]
    pub const SECONDARY: Color = Color::Rgb(15, 20, 25); // #0f1419
    pub const SECONDARY_ACTIVE: Color = Color::Rgb(22, 27, 34); // #161b22
    #[allow(dead_code)]
    pub const SECONDARY_HOVER: Color = Color::Rgb(28, 33, 40); // #1c2128
    pub const MUTED: Color = Color::Rgb(13, 17, 23); // #0d1117
    pub const MUTED_FOREGROUND: Color = Color::Rgb(107, 142, 158); // #6b8e9e

    // Syntax colors
    #[allow(dead_code)]
    pub const SYNTAX_STRING: Color = Color::Rgb(0, 255, 159); // #00ff9f (green)
    #[allow(dead_code)]
    pub const SYNTAX_KEYWORD: Color = Color::Rgb(255, 0, 102); // #ff0066 (pink)
    pub const SYNTAX_NUMBER: Color = Color::Rgb(255, 167, 38); // #ffa726 (orange)
    #[allow(dead_code)]
    pub const SYNTAX_COMMENT: Color = Color::Rgb(74, 95, 109); // #4a5f6d (gray)

    // Status colors
    pub const SUCCESS: Color = Color::Rgb(0, 255, 159); // #00ff9f (green)
    pub const ERROR: Color = Color::Rgb(255, 0, 102); // #ff0066 (pink)
    pub const WARNING: Color = Color::Rgb(255, 167, 38); // #ffa726 (orange)
    pub const INFO: Color = Color::Rgb(38, 198, 218); // #26c6da (cyan)
}

pub use ghost_in_the_shell_dark::*;
