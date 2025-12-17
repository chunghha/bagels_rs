# Bagels (Rust Version)

A powerful, high-performance financial tracker built with **Rust** and **Ratatui**. This project is a Rust port of the original Python/Textual application [Bagels](https://github.com/EnhancedJax/Bagels).

> **Note**: The codebase in this repository was written by **Amp's free model** and **Gemini 3 Flash Preview**. This is an experimental repository intended to verify the porting and coding capabilities of these two models.

## Screenshots

| Home Dashboard | Spending Analysis |
|:---:|:---:|
| ![Home Dashboard](screenshots/home-dashboard.png) | ![Spending Analysis](screenshots/insights-spending.png) |
| **Monthly Trends** | **Budget Progress** |
| ![Monthly Trends](screenshots/insights-trend.png) | ![Budget Progress](screenshots/insights-budgets.png) |

## Features

- **Comprehensive Insights**:
    - **Dashboard**: High-level summary of monthly spending, top categories, and budget alerts.
    - **Spending Analysis**: Breakdown of expenses by category with interactive tables.
    - **Trends**: Track your financial health over time.
    - **Budget Progress**: Visual progress bars with status indicators (Good, Caution, OVER).

- **Data Management**:
    - Manage **Accounts**, **Categories**, **People** (Payees), and **Budgets**.
    - Idempotent test data import with automatic database clearing.
    - Bulk import support for CSV and JSON formats.

- **Premium UI/UX**:
    - **Custom Themes**: JSON-based theme system (Dark/Light) with runtime switching.
    - **Terminal Integration**: Automatic theme detection for **Ghostty**.
    - **Month Navigation**: Easily toggle between months using arrow keys.
    - **Pixel-Perfect Layouts**: Side padding, headers alignment, and responsive widgets.

## Key Bindings

| Key | Action |
|-----|--------|
| `Tab` | Switch between Home, Manager, and Insights |
| `Shift + Tab` | Cycle through sub-tabs (Manager/Insights) |
| `← / →` | Change the selected month |
| `t` | Cycle through available themes |
| `n` | Create a new record (Home tab) |
| `a` | Add a new entity (Account/Category/People/Budget) |
| `r` | Refresh current data |
| `i` | Open Data Import modal (Manager tab) |
| `q` | Quit Bagels |

## Tech Stack

- **Language**: [Rust](https://www.rust-lang.org/) (2024 edition)
- **TUI Framework**: [Ratatui](https://ratatui.rs/)
- **Database**: [SQLite](https://www.sqlite.org/) (via `rusqlite`)
- **Serialization**: [Serde](https://serde.rs/)
- **CLI**: [Clap](https://clap.rs/)
- **Date/Time**: [Chrono](https://github.com/chronotope/chrono)

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- A modern terminal (e.g., Ghostty, iTerm2, Alacritty)

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/username/bagels-rs.git
   cd bagels_rs
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

### Usage

1. Run the application:
   ```bash
   cargo run
   ```

2. Load test data for a quick start:
   ```bash
   cargo run -- load-test-data
   ```

## Repository Structure

- `src/`: Main source code.
    - `app.rs`: Application state and logic.
    - `ui.rs`: UI rendering logic.
    - `db.rs`: Database interactions.
    - `theme.rs`: Dynamic theme management.
    - `models.rs`: Data structures and models.
- `test-data/`: High-quality JSON sample files for testing.
- `themes/`: JSON theme definitions.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
