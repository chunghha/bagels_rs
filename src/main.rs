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
use models::ImportModalStep;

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
                        KeyCode::Char('i') => {
                            // Open import modal (only from Manager tab)
                            if matches!(app.current_tab, CurrentTab::Manager) {
                                app.open_import_modal();
                                app.input_mode = InputMode::Editing;
                            }
                        }
                        _ => {}
                    },
                    InputMode::Editing => match key.code {
                        KeyCode::Esc => {
                            // Close import modal if open
                            match app.import_state {
                                Some(_) => {
                                    app.cancel_import();
                                    app.input_mode = InputMode::Normal;
                                }
                                None => {
                                    // Close any other modal and clear search
                                    app.clear_search();
                                    match app.active_modal {
                                        app::ActiveModal::AddRecord => {
                                            app.toggle_add_record_modal()
                                        }
                                        _ => app.toggle_add_entity_modal(),
                                    }
                                }
                            }
                        }
                        KeyCode::Enter => {
                            // Handle import modal or regular modal
                            match app.import_state {
                                Some(_) => match app.import_modal_step {
                                    ImportModalStep::SelectFile => {
                                        // Load file from input_buffer
                                        if !app.input_buffer.is_empty() {
                                            app.set_import_file(app.input_buffer.clone());
                                            match app.load_import_preview() {
                                                Ok(()) => {
                                                    app.input_buffer.clear();
                                                    app.next_import_modal(); // Advance to Preview
                                                }
                                                Err(e) => {
                                                    // Error will be shown in UI
                                                    eprintln!("Import error: {}", e);
                                                }
                                            }
                                        }
                                    }
                                    ImportModalStep::Preview => {
                                        // Start import
                                        app.next_import_modal(); // Advance to Importing
                                        match app.execute_import() {
                                            Ok(()) => {
                                                // Success - modal will show result
                                            }
                                            Err(e) => {
                                                eprintln!("Import execution error: {}", e);
                                            }
                                        }
                                    }
                                    ImportModalStep::Importing => {
                                        // Can't advance while importing
                                    }
                                    ImportModalStep::Result => {
                                        // Dismiss result and return to file selection
                                        app.dismiss_import_result();
                                    }
                                },
                                None => {
                                    // Regular modal handling
                                    match app.active_modal {
                                        app::ActiveModal::AddRecord => app.submit_record(),
                                        _ => app.submit_entity(),
                                    }
                                }
                            }
                        }
                        KeyCode::Tab => {
                            // Toggle skip_duplicates in Preview step
                            if app.import_state.is_some()
                                && matches!(app.import_modal_step, ImportModalStep::Preview)
                            {
                                app.toggle_skip_duplicates();
                            }
                        }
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
                            // Update debounce timer for auto-search
                            app.update_search_debounce_timer();
                        }
                        KeyCode::Backspace => {
                            app.input_buffer.pop();
                            // Clear validation error when user starts editing
                            app.clear_validation_error();
                            // Update debounce timer for auto-search
                            app.update_search_debounce_timer();
                        }
                        _ => {}
                    },
                }
            }
        } else {
            // No key pressed during poll window - check if auto-search should trigger
            app.maybe_trigger_auto_search();
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
