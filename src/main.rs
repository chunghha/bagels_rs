mod app;
mod config;
mod db;
mod models;
mod theme;
mod tui;
mod ui;
mod validators;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the TUI application (default)
    Run,
    /// Load test data from test-data/ into database
    LoadTestData,
    /// Export database data to test-data/
    UnloadTestData,
    /// List available test data files
    ListTestData,
}

use std::error::Error;
use std::time::Duration;

use app::{App, CurrentTab, InputMode, InsightsSubTab};
use crossterm::event::{self, Event, KeyCode};
use db::Database;
use models::{Account, Budget, Category, ImportModalStep, Person, Record, Split};
use serde::{Deserialize, Serialize};

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Run) {
        Commands::Run => {
            // Create database first
            let data_dir = directories::ProjectDirs::from("com", "bagels", "bagels-rs")
                .expect("Could not determine data directory")
                .data_dir()
                .to_path_buf();
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("bagels.db");
            let db = Database::new(&db_path)?;
            db.init()?;

            // Create app and run TUI
            let mut app = App::new(db);
            app.init_theme(); // Initialize theme based on environment
            app.refresh_all(); // Load data from DB
            let mut terminal = tui::init()?;
            run_app(&mut terminal, &mut app)?;
        }
        Commands::LoadTestData => {
            let data_dir = directories::ProjectDirs::from("com", "bagels", "bagels-rs")
                .expect("Could not determine data directory")
                .data_dir()
                .to_path_buf();
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("bagels.db");
            let mut db = Database::new(&db_path)?;
            db.init()?;

            load_test_data(&mut db)?;
        }
        Commands::UnloadTestData => {
            let data_dir = directories::ProjectDirs::from("com", "bagels", "bagels-rs")
                .expect("Could not determine data directory")
                .data_dir()
                .to_path_buf();
            let db_path = data_dir.join("bagels.db");
            let db = Database::new(&db_path)?;

            unload_test_data(&db)?;
        }
        Commands::ListTestData => {
            list_test_data();
        }
    }

    Ok(())
}

fn run_app(terminal: &mut tui::Tui, app: &mut App) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| ui::ui(f, app))?;

        match crossterm::event::poll(Duration::from_millis(250))? {
            true => {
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
                            KeyCode::Left => {
                                app.prev_month();
                            }
                            KeyCode::Right => {
                                app.next_month();
                            }
                            KeyCode::Char('i') => {
                                // Open import modal (only from Manager tab)
                                if matches!(app.current_tab, CurrentTab::Manager) {
                                    app.open_import_modal();
                                    app.input_mode = InputMode::Editing;
                                }
                            }
                            KeyCode::Char('t') => {
                                app.next_theme();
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
            }
            false => {
                // No key pressed during poll window - check if auto-search should trigger
                app.maybe_trigger_auto_search();
            }
        }

        if app.should_quit {
            tui::restore()?;
            return Ok(());
        }
    }
}

#[derive(Deserialize, Serialize)]
struct TransactionData {
    record: Record,
    splits: Vec<Split>,
}

fn load_test_data(db: &mut Database) -> Result<(), Box<dyn Error>> {
    println!("Clearing old data...");
    db.conn().execute("DELETE FROM splits", [])?;
    db.conn().execute("DELETE FROM records", [])?;
    db.conn().execute("DELETE FROM budgets", [])?;
    db.conn().execute("DELETE FROM people", [])?;
    db.conn().execute("DELETE FROM categories", [])?;
    db.conn().execute("DELETE FROM accounts", [])?;

    load_people(db)?;
    load_accounts(db)?;
    load_categories(db)?;
    load_transactions(db)?;
    load_budgets(db)?;

    println!("Test data loaded successfully");
    Ok(())
}

fn load_people(db: &mut Database) -> Result<(), Box<dyn Error>> {
    let json = std::fs::read_to_string("test-data/people.json")?;
    let people: Vec<Person> = serde_json::from_str(&json)?;
    for person in people {
        db.create_person(&person.name)?;
    }
    Ok(())
}

fn load_accounts(db: &mut Database) -> Result<(), Box<dyn Error>> {
    let json = std::fs::read_to_string("test-data/accounts.json")?;
    let accounts: Vec<Account> = serde_json::from_str(&json)?;
    for account in accounts {
        db.create_account(&account.name, &account.type_, account.initial_balance)?;
    }
    Ok(())
}

fn load_categories(db: &mut Database) -> Result<(), Box<dyn Error>> {
    let json = std::fs::read_to_string("test-data/categories.json")?;
    let categories: Vec<Category> = serde_json::from_str(&json)?;
    for category in categories {
        db.create_category(&category.name, category.parent_id, category.nature.clone())?;
    }
    Ok(())
}

fn load_transactions(db: &mut Database) -> Result<(), Box<dyn Error>> {
    let json = std::fs::read_to_string("test-data/transactions.json")?;
    let transactions: Vec<TransactionData> = serde_json::from_str(&json)?;
    for tx in transactions {
        db.create_transaction(
            &tx.record.date,
            tx.record.payee_id,
            tx.record.note.as_deref(),
            tx.splits,
        )?;
    }
    Ok(())
}

fn load_budgets(db: &mut Database) -> Result<(), Box<dyn Error>> {
    let json = std::fs::read_to_string("test-data/budgets.json")?;
    let budgets: Vec<Budget> = serde_json::from_str(&json)?;
    for budget in budgets {
        db.create_budget(
            &budget.name,
            budget.category_id,
            budget.amount,
            &budget.period,
        )?;
    }
    Ok(())
}

fn unload_test_data(db: &Database) -> Result<(), Box<dyn Error>> {
    export_people(db)?;
    export_accounts(db)?;
    export_categories(db)?;
    export_transactions(db)?;
    export_budgets(db)?;

    println!("Test data exported successfully");
    Ok(())
}

fn export_people(db: &Database) -> Result<(), Box<dyn Error>> {
    let people = db.get_people()?;
    let json = serde_json::to_string_pretty(&people)?;
    std::fs::write("test-data/people.json", json)?;
    Ok(())
}

fn export_accounts(db: &Database) -> Result<(), Box<dyn Error>> {
    let accounts = db.get_accounts()?;
    let json = serde_json::to_string_pretty(&accounts)?;
    std::fs::write("test-data/accounts.json", json)?;
    Ok(())
}

fn export_categories(db: &Database) -> Result<(), Box<dyn Error>> {
    let categories = db.get_categories()?;
    let json = serde_json::to_string_pretty(&categories)?;
    std::fs::write("test-data/categories.json", json)?;
    Ok(())
}

fn export_transactions(db: &Database) -> Result<(), Box<dyn Error>> {
    let records = db.get_records_by_date("1900-01-01", "2100-01-01", 100000)?;
    let transactions: Vec<TransactionData> = records
        .into_iter()
        .map(|(record, splits)| TransactionData { record, splits })
        .collect();
    let json = serde_json::to_string_pretty(&transactions)?;
    std::fs::write("test-data/transactions.json", json)?;
    Ok(())
}

fn export_budgets(db: &Database) -> Result<(), Box<dyn Error>> {
    let budgets = db.get_budgets()?;
    let json = serde_json::to_string_pretty(&budgets)?;
    std::fs::write("test-data/budgets.json", json)?;
    Ok(())
}

fn list_test_data() {
    let files = [
        "accounts.json",
        "categories.json",
        "people.json",
        "transactions.json",
        "budgets.json",
        "recurring.json",
    ];
    println!("Available test data files:");
    for file in files {
        let path = format!("test-data/{}", file);
        if std::path::Path::new(&path).exists() {
            println!("  {}", file);
        }
    }
}
