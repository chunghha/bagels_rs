use crate::db::Database;
use chrono::{Datelike, Local};

pub enum CurrentTab {
    Home,
    Manager,
    Insights,
}

pub enum SearchResult {
    Category(crate::models::Category),
    Account(crate::models::Account),
    Person(crate::models::Person),
}

pub enum InputMode {
    Normal,
    Editing,
}

pub enum ActiveModal {
    None,
    AddRecord,
    AddAccount,
    AddCategory,
    AddPerson,
    AddBudget,
}

pub enum ManagerSubTab {
    Accounts,
    Categories,
    People,
    Budgets,
}

pub enum InsightsSubTab {
    Spending,
    Trends,
    Budgets,
}

pub struct App {
    pub db: Database,
    pub should_quit: bool,
    pub current_tab: CurrentTab,
    pub manager_sub_tab: ManagerSubTab,
    pub insights_sub_tab: InsightsSubTab,
    pub input_mode: InputMode,
    pub active_modal: ActiveModal,

    // Form Data (simplified for now)
    pub input_buffer: String,

    // Data Cache
    pub accounts: Vec<crate::models::Account>,
    pub categories: Vec<crate::models::Category>,
    pub people: Vec<crate::models::Person>,
    pub budgets: Vec<crate::models::Budget>,
    pub recent_records: Vec<(crate::models::Record, Vec<crate::models::Split>)>,

    // Insights Data
    pub spending_data: Vec<crate::models::CategorySpending>,
    pub trend_data: Vec<crate::models::TrendData>,
    pub budget_comparisons: Vec<crate::models::BudgetComparison>,
    pub selected_month: String, // "YYYY-MM" format

    // Search State
    pub search_results: Vec<SearchResult>,
    pub search_selected_index: usize,

    // Validation State
    pub validation_error: Option<String>,
    pub validation_field: Option<String>,
}

impl App {
    pub fn new(db: Database) -> Self {
        // Initialize selected_month to current month (YYYY-MM format)
        let now = Local::now();
        let selected_month = format!("{:04}-{:02}", now.year(), now.month());

        Self {
            db,
            should_quit: false,
            current_tab: CurrentTab::Home,
            manager_sub_tab: ManagerSubTab::Accounts,
            insights_sub_tab: InsightsSubTab::Spending,
            input_mode: InputMode::Normal,
            active_modal: ActiveModal::None,
            input_buffer: String::new(),
            accounts: Vec::new(),
            categories: Vec::new(),
            people: Vec::new(),
            budgets: Vec::new(),
            recent_records: Vec::new(),
            spending_data: Vec::new(),
            trend_data: Vec::new(),
            budget_comparisons: Vec::new(),
            selected_month,
            search_results: Vec::new(),
            search_selected_index: 0,
            validation_error: None,
            validation_field: None,
        }
    }

    pub fn on_tick(&mut self) {
        // Refresh data periodically or on demand
    }

    pub fn load_data(&mut self) {
        if let Ok(accounts) = self.db.get_accounts() {
            self.accounts = accounts;
        }
        if let Ok(categories) = self.db.get_categories() {
            self.categories = categories;
        }
        if let Ok(people) = self.db.get_people() {
            self.people = people;
        }
        if let Ok(budgets) = self.db.get_budgets() {
            self.budgets = budgets;
        }
        if let Ok(records) = self.db.get_recent_records(50) {
            self.recent_records = records;
        }
    }

    pub fn next_manager_sub_tab(&mut self) {
        self.manager_sub_tab = match self.manager_sub_tab {
            ManagerSubTab::Accounts => ManagerSubTab::Categories,
            ManagerSubTab::Categories => ManagerSubTab::People,
            ManagerSubTab::People => ManagerSubTab::Budgets,
            ManagerSubTab::Budgets => ManagerSubTab::Accounts,
        };
    }

    pub fn toggle_add_record_modal(&mut self) {
        match self.active_modal {
            ActiveModal::None => {
                self.active_modal = ActiveModal::AddRecord;
                self.input_mode = InputMode::Editing;
                self.input_buffer.clear(); // Reset form
            }
            _ => {
                self.active_modal = ActiveModal::None;
                self.input_mode = InputMode::Normal;
            }
        }
    }

    pub fn submit_record(&mut self) {
        // Simple placeholder parsing: "YYYY-MM-DD;Amount;Payee"
        let parts: Vec<&str> = self.input_buffer.split(';').collect();
        if parts.len() < 3 {
            return;
        }

        let date = parts[0].trim().to_string();
        let amount: i64 = parts[1].trim().parse().unwrap_or(0);
        let payee_name = parts[2].trim();

        // 1. Get or Create Payee
        // Ideally we check if exists, but for now create new for simplicity or we'd need a check method
        // But create_person insert might fail (not unique?) or we don't care.
        // Let's just create one.
        let payee_id = self.db.create_person(payee_name).ok();

        // 2. Create Split (Simple: 1 split to a default category/account for now)
        // In a real app we'd select account/category.
        // Let's assume account_id=1 and category_id=1 exist or are nullable.
        // We'll just create a stub split.
        let split = crate::models::Split {
            id: None,
            record_id: 0, // Ignored by create_transaction
            category_id: None,
            account_id: None,
            amount,
            memo: Some("Imported".to_string()),
            transfer_related_record_id: None,
        };

        let _ = self
            .db
            .create_transaction(&date, payee_id, None, vec![split]);

        self.toggle_add_record_modal();
        self.load_data(); // Refresh
    }

    pub fn toggle_add_entity_modal(&mut self) {
        match self.active_modal {
            ActiveModal::None => {
                // Context-sensitive: in Manager tab, check sub-tab
                match self.current_tab {
                    CurrentTab::Manager => match self.manager_sub_tab {
                        ManagerSubTab::Accounts => {
                            self.active_modal = ActiveModal::AddAccount;
                        }
                        ManagerSubTab::Categories => {
                            self.active_modal = ActiveModal::AddCategory;
                        }
                        ManagerSubTab::People => {
                            self.active_modal = ActiveModal::AddPerson;
                        }
                        ManagerSubTab::Budgets => {
                            self.active_modal = ActiveModal::AddBudget;
                        }
                    },
                    _ => return, // No-op on Home tab
                }
                self.input_mode = InputMode::Editing;
                self.input_buffer.clear();
            }
            _ => {
                self.active_modal = ActiveModal::None;
                self.input_mode = InputMode::Normal;
            }
        }
    }

    pub fn submit_entity(&mut self) {
        if self.input_buffer.is_empty() {
            return;
        }
        match self.active_modal {
            ActiveModal::AddAccount => {
                // Format: "Name;Type"
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                if parts.len() >= 2 {
                    let _ = self.db.create_account(parts[0].trim(), parts[1].trim());
                }
            }
            ActiveModal::AddCategory => {
                // Format: "Name;ParentID" (ParentID optional)
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                let name = parts.first().map(|s| s.trim()).unwrap_or("");
                let parent_id = parts.get(1).and_then(|s| s.trim().parse().ok());
                if !name.is_empty() {
                    let _ = self.db.create_category(name, parent_id);
                }
            }
            ActiveModal::AddPerson => {
                // Format: "Name"
                let name = self.input_buffer.trim();
                if !name.is_empty() {
                    let _ = self.db.create_person(name);
                }
            }
            _ => {}
        }
        self.toggle_add_entity_modal();
        self.load_data();
    }

    pub fn next_tab(&mut self) {
        self.current_tab = match self.current_tab {
            CurrentTab::Home => CurrentTab::Manager,
            CurrentTab::Manager => CurrentTab::Insights,
            CurrentTab::Insights => CurrentTab::Home,
        };
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_insights_sub_tab(&mut self) {
        self.insights_sub_tab = match self.insights_sub_tab {
            InsightsSubTab::Spending => InsightsSubTab::Trends,
            InsightsSubTab::Trends => InsightsSubTab::Budgets,
            InsightsSubTab::Budgets => InsightsSubTab::Spending,
        };
    }

    /// Refresh spending data for the selected month
    pub fn refresh_spending_data(&mut self, month: &str) {
        // Parse month string (YYYY-MM) to get date range
        let (start_date, end_date) = Self::date_range_for_month(month);

        // Fetch from database
        if let Ok(spending) = self.db.get_spending_by_category(&start_date, &end_date) {
            self.spending_data = spending;
            self.selected_month = month.to_string();
        }
    }

    /// Refresh trend data for all months with transactions
    pub fn refresh_trend_data(&mut self) {
        // Fetch trend data from database
        if let Ok(trends) = self.db.get_monthly_trends() {
            self.trend_data = trends;
        }
    }

    /// Refresh budget comparison data for a given month
    pub fn refresh_budget_data(&mut self, month: &str) {
        // Parse month string (YYYY-MM) to get date range
        let (start_date, end_date) = Self::date_range_for_month(month);

        // Fetch from database
        if let Ok(comparisons) = self.db.get_budget_comparisons(&start_date, &end_date) {
            self.budget_comparisons = comparisons;
        }
    }

    /// Search categories by name with limit of 5 results
    pub fn search_categories(&mut self, query: &str) {
        if let Ok(results) = self.db.search_categories(query, 5) {
            self.search_results = results.into_iter().map(SearchResult::Category).collect();
            self.search_selected_index = 0;
        }
    }

    /// Search accounts by name with limit of 5 results
    pub fn search_accounts(&mut self, query: &str) {
        if let Ok(results) = self.db.search_accounts(query, 5) {
            self.search_results = results.into_iter().map(SearchResult::Account).collect();
            self.search_selected_index = 0;
        }
    }

    /// Search people by name with limit of 5 results
    pub fn search_people(&mut self, query: &str) {
        if let Ok(results) = self.db.search_people(query, 5) {
            self.search_results = results.into_iter().map(SearchResult::Person).collect();
            self.search_selected_index = 0;
        }
    }

    /// Clear search results
    pub fn clear_search(&mut self) {
        self.search_results.clear();
        self.search_selected_index = 0;
    }

    /// Move to next search result (with wrapping)
    pub fn next_search_result(&mut self) {
        if !self.search_results.is_empty() {
            self.search_selected_index =
                (self.search_selected_index + 1) % self.search_results.len();
        }
    }

    /// Move to previous search result (with wrapping)
    pub fn prev_search_result(&mut self) {
        if !self.search_results.is_empty() {
            self.search_selected_index = if self.search_selected_index == 0 {
                self.search_results.len() - 1
            } else {
                self.search_selected_index - 1
            };
        }
    }

    /// Calculate date range for a given month (YYYY-MM)
    fn date_range_for_month(month: &str) -> (String, String) {
        // Parse "YYYY-MM"
        let parts: Vec<&str> = month.split('-').collect();
        if parts.len() != 2 {
            return (month.to_string(), month.to_string());
        }

        let year = parts[0];
        let month_num = parts[1];

        // Start date: YYYY-MM-01
        let start_date = format!("{}-{}-01", year, month_num);

        // End date: Last day of month (simplified: use 31 and rely on SQL to handle)
        let end_date = format!("{}-{}-31", year, month_num);

        (start_date, end_date)
    }

    // ========================================================================
    // PHASE 3.5: FORM VALIDATION METHODS
    // ========================================================================

    /// Clear validation error state
    pub fn clear_validation_error(&mut self) {
        self.validation_error = None;
        self.validation_field = None;
    }

    /// Set validation error for a specific field
    pub fn set_validation_error(&mut self, field: &str, message: String) {
        self.validation_error = Some(message);
        self.validation_field = Some(field.to_string());
    }

    /// Check if there is a validation error
    pub fn has_validation_error(&self) -> bool {
        self.validation_error.is_some()
    }

    /// Validate and create account
    /// Returns Ok(()) if successful, Err(String) with error message if validation fails
    pub fn validate_and_create_account(&mut self, name: &str) -> Result<(), String> {
        // Required field check
        if name.trim().is_empty() {
            return Err("Account name is required".to_string());
        }

        // Length check
        if name.len() > 50 {
            return Err("Account name must be 50 characters or less".to_string());
        }

        // Create account with default type
        self.db
            .create_account(name, "checking")
            .map(|_| ())
            .map_err(|e| format!("Failed to create account: {}", e))
    }

    /// Validate and create category
    pub fn validate_and_create_category(
        &mut self,
        name: &str,
        parent_id: Option<i64>,
    ) -> Result<(), String> {
        // Required field check
        if name.trim().is_empty() {
            return Err("Category name is required".to_string());
        }

        // Length check
        if name.len() > 50 {
            return Err("Category name must be 50 characters or less".to_string());
        }

        // Create category
        self.db
            .create_category(name, parent_id)
            .map(|_| ())
            .map_err(|e| format!("Failed to create category: {}", e))
    }

    /// Validate and create person
    pub fn validate_and_create_person(&mut self, name: &str) -> Result<(), String> {
        // Required field check
        if name.trim().is_empty() {
            return Err("Person name is required".to_string());
        }

        // Length check
        if name.len() > 50 {
            return Err("Person name must be 50 characters or less".to_string());
        }

        // Create person
        self.db
            .create_person(name)
            .map(|_| ())
            .map_err(|e| format!("Failed to create person: {}", e))
    }

    /// Validate and create record with splits
    pub fn validate_and_create_record(
        &mut self,
        date: &str,
        amount_str: &str,
        note: &str,
        account_id: i64,
        category_id: i64,
    ) -> Result<(), String> {
        // Validate date format
        super::validators::validate_date(date).map_err(|e| format!("{}", e))?;

        // Validate amount
        let amount =
            super::validators::validate_amount(amount_str).map_err(|e| format!("{}", e))?;

        // Validate note
        if note.len() > 200 {
            return Err("Note must be 200 characters or less".to_string());
        }

        // Create split
        let split = crate::models::Split {
            id: None,
            record_id: 0,
            category_id: Some(category_id),
            account_id: Some(account_id),
            amount,
            memo: if note.is_empty() {
                None
            } else {
                Some(note.to_string())
            },
            transfer_related_record_id: None,
        };

        // Create transaction (record + splits)
        self.db
            .create_transaction(date, None, None, vec![split])
            .map(|_| ())
            .map_err(|e| format!("Failed to create record: {}", e))
    }

    /// Validate and create budget
    pub fn validate_and_create_budget(
        &mut self,
        name: &str,
        category_id: i64,
        amount_str: &str,
        period: &str,
    ) -> Result<(), String> {
        // Validate name
        if name.trim().is_empty() {
            return Err("Budget name is required".to_string());
        }

        if name.len() > 50 {
            return Err("Budget name must be 50 characters or less".to_string());
        }

        // Validate amount
        let amount =
            super::validators::validate_amount(amount_str).map_err(|e| format!("{}", e))?;

        // Validate period
        if !matches!(period, "monthly" | "yearly" | "quarterly") {
            return Err("Period must be: monthly, yearly, or quarterly".to_string());
        }

        // Create budget
        self.db
            .create_budget(name, Some(category_id), amount, period)
            .map(|_| ())
            .map_err(|e| format!("Failed to create budget: {}", e))
    }
}
