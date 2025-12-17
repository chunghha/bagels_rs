mod app;
mod config;
mod db;
mod models;
mod theme;
mod tui;
mod ui;
mod validators;

use std::error::Error;
use std::time::Duration;

use app::{App, CurrentTab, InputMode, InsightsSubTab};
use crossterm::event::{self, Event, KeyCode};
use db::Database;

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Setup DB
    let data_dir = directories::ProjectDirs::from("com", "bagels", "bagels-rs")
        .expect("Could not determine data directory")
        .data_dir()
        .to_path_buf();
    std::fs::create_dir_all(&data_dir)?;
    let db_path = data_dir.join("bagels.db");

    let db = Database::new(&db_path)?;
    db.init()?;

    // 2. Setup TUI
    let mut terminal = tui::init()?;

    // 3. Create App
    let mut app = App::new(db);
    app.load_data();
    let _ = app.load_dashboard_data();

    // 4. Run loop
    let res = run_app(&mut terminal, &mut app);

    // 5. Restore TUI
    tui::restore()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn run_app(terminal: &mut tui::Tui, app: &mut App) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| ui::ui(f, app))?;

        if crossterm::event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => {
                            app.quit();
                        }
                        KeyCode::Tab => {
                            app.next_tab();
                        }
                        KeyCode::BackTab => {
                            // Shift+Tab: cycle Manager sub-tabs or Insights sub-tabs
                            match app.current_tab {
                                CurrentTab::Manager => app.next_manager_sub_tab(),
                                CurrentTab::Insights => app.next_insights_sub_tab(),
                                _ => {}
                            }
                        }
                        KeyCode::Char('n') => {
                            app.toggle_add_record_modal();
                        }
                        KeyCode::Char('a') => {
                            // Add new entity depending on context
                            app.toggle_add_entity_modal();
                        }
                        KeyCode::Char('r') => {
                            // Refresh data depending on current tab
                            match app.current_tab {
                                CurrentTab::Home => {
                                    app.refresh_dashboard_data();
                                }
                                CurrentTab::Insights => match app.insights_sub_tab {
                                    InsightsSubTab::Spending => {
                                        app.refresh_spending_data(&app.selected_month.clone());
                                    }
                                    InsightsSubTab::Trends => {
                                        app.refresh_trend_data();
                                    }
                                    InsightsSubTab::Budgets => {
                                        app.refresh_budget_data(&app.selected_month.clone());
                                    }
                                },
                                _ => {}
                            }
                        }
                        _ => {}
                    },
                    InputMode::Editing => match key.code {
                        KeyCode::Esc => {
                            // Close any modal and clear search
                            app.clear_search();
                            match app.active_modal {
                                app::ActiveModal::AddRecord => app.toggle_add_record_modal(),
                                _ => app.toggle_add_entity_modal(),
                            }
                        }
                        KeyCode::Enter => match app.active_modal {
                            app::ActiveModal::AddRecord => app.submit_record(),
                            _ => app.submit_entity(),
                        },
                        KeyCode::Up => {
                            // Navigate to previous search result
                            if !app.search_results.is_empty() {
                                app.prev_search_result();
                            }
                        }
                        KeyCode::Down => {
                            // Navigate to next search result
                            if !app.search_results.is_empty() {
                                app.next_search_result();
                            }
                        }
                        KeyCode::Char(c) => {
                            app.input_buffer.push(c);
                            // Clear validation error when user starts typing
                            app.clear_validation_error();
                            // Trigger search on each character for quick feedback
                            // This would normally be filtered by context (which modal is open)
                            // For now, just clear search on character input to keep it simple
                            app.clear_search();
                        }
                        KeyCode::Backspace => {
                            app.input_buffer.pop();
                            // Clear validation error when user starts editing
                            app.clear_validation_error();
                            // Clear search on backspace
                            app.clear_search();
                        }
                        _ => {}
                    },
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
