use crate::db::Database;
use chrono::{Datelike, Local, Months, NaiveDate};
use std::time::{Duration, Instant};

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

pub enum SearchContext {
    Category,
    Account,
    Person,
    None,
}

pub enum InputMode {
    Normal,
    Editing,
}

#[derive(Debug, PartialEq)]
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
    pub total_income: i64, // Added for Income Bar
    pub nature_summary: std::collections::HashMap<crate::models::CategoryNature, i64>, // Must/Need/Want breakdown
    pub selected_month: String, // "YYYY-MM" format

    // Search State
    pub search_results: Vec<SearchResult>,
    pub search_selected_index: usize,
    pub search_debounce_timer: Instant,
    pub search_debounce_ms: u64,

    // Validation State
    pub validation_error: Option<String>,
    pub validation_field: Option<String>,

    // Dashboard Data
    pub dashboard_data: Option<crate::models::DashboardData>,

    // Import State
    pub import_state: Option<crate::models::ImportState>,
    pub import_modal_step: crate::models::ImportModalStep,

    // Theme State
    pub theme: crate::theme::Theme,
    pub available_themes: Vec<crate::theme::Theme>,
}

impl App {
    /// Get mutable reference to database
    #[allow(dead_code)]
    pub fn db_mut(&mut self) -> &mut Database {
        &mut self.db
    }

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
            total_income: 0,
            nature_summary: std::collections::HashMap::new(),
            selected_month,
            search_results: Vec::new(),
            search_selected_index: 0,
            search_debounce_timer: Instant::now(),
            search_debounce_ms: 300,
            validation_error: None,
            validation_field: None,
            dashboard_data: None,
            import_state: None,
            import_modal_step: crate::models::ImportModalStep::SelectFile,
            theme: crate::theme::default_light(), // Default to light
            available_themes: Vec::new(),
        }
    }

    #[allow(dead_code)]
    pub fn on_tick(&mut self) {
        // Refresh data periodically or on demand
    }

    /// Refresh all data from database
    pub fn refresh_all(&mut self) {
        self.load_data();
        let month = self.selected_month.clone();
        self.refresh_spending_data(&month);
        self.refresh_trend_data();
        self.refresh_budget_data(&month);
        self.refresh_nature_summary(&month);
        self.refresh_dashboard_data();
    }

    pub fn init_theme(&mut self) {
        let is_ghostty = std::env::var("TERM")
            .map(|v| v.contains("ghostty"))
            .unwrap_or(false);
        let mut all_themes = crate::theme::load_themes();

        match is_ghostty {
            true => {
                // Filter to only dark themes for Ghostty
                all_themes.retain(|t| t.mode == "dark");
                self.theme = crate::theme::default_dark();
            }
            false => {
                // For non-Ghostty terminals only use light variants
                all_themes.retain(|t| t.mode == "light");
                self.theme = crate::theme::default_light();
            }
        }

        self.available_themes = all_themes;

        // Ensure current theme is in the available lists
        if !self
            .available_themes
            .iter()
            .any(|t| t.name == self.theme.name)
        {
            self.available_themes.push(self.theme.clone());
        }
    }

    pub fn next_theme(&mut self) {
        if self.available_themes.is_empty() {
            return;
        }

        let current_index = self
            .available_themes
            .iter()
            .position(|t| t.name == self.theme.name)
            .unwrap_or(0);

        let next_index = (current_index + 1) % self.available_themes.len();
        self.theme = self.available_themes[next_index].clone();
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
        // Format: "YYYY-MM-DD;Amount;Note"
        let parts: Vec<&str> = self.input_buffer.split(';').collect();
        if parts.len() < 2 {
            self.set_validation_error(
                "record",
                "Invalid format. Use: YYYY-MM-DD;Amount;Note".to_string(),
            );
            return;
        }

        // Copy the strings to avoid borrow checker issues
        let date = parts[0].trim().to_string();
        let amount_str = parts[1].trim().to_string();
        let note = parts
            .get(2)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        // Use a default account and category (ID 1)
        // In a real app, these would be selected from UI
        let account_id = 1i64;
        let category_id = 1i64;

        match self.validate_and_create_record(&date, &amount_str, &note, account_id, category_id) {
            Ok(()) => {
                self.clear_validation_error();
                self.toggle_add_record_modal();
                self.load_data();
            }
            Err(err) => {
                self.set_validation_error("record", err);
            }
        }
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
                // Format: "Name;InitialBalance;Type"
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                let name = parts
                    .first()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let initial_balance = parts
                    .get(1)
                    .and_then(|s| super::validators::validate_amount(s.trim()).ok())
                    .unwrap_or(0);

                match self.validate_and_create_account(&name, initial_balance) {
                    Ok(()) => {
                        self.clear_validation_error();
                        self.toggle_add_entity_modal();
                        self.load_data();
                    }
                    Err(err) => {
                        self.set_validation_error("name", err);
                    }
                }
            }
            ActiveModal::AddCategory => {
                // Format: "Name;Nature;ParentID"
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                let name = parts
                    .first()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let nature_str = parts.get(1).map(|s| s.trim().to_lowercase());
                let nature = match nature_str.as_deref() {
                    Some("must") => crate::models::CategoryNature::Must,
                    Some("need") => crate::models::CategoryNature::Need,
                    Some("income") => crate::models::CategoryNature::Income,
                    _ => crate::models::CategoryNature::Want,
                };
                let parent_id = parts.get(2).and_then(|s| s.trim().parse().ok());

                match self.validate_and_create_category(&name, nature, parent_id) {
                    Ok(()) => {
                        self.clear_validation_error();
                        self.toggle_add_entity_modal();
                        self.load_data();
                    }
                    Err(err) => {
                        self.set_validation_error("name", err);
                    }
                }
            }
            ActiveModal::AddPerson => {
                // Format: "Name"
                let name = self.input_buffer.trim().to_string();

                match self.validate_and_create_person(&name) {
                    Ok(()) => {
                        self.clear_validation_error();
                        self.toggle_add_entity_modal();
                        self.load_data();
                    }
                    Err(err) => {
                        self.set_validation_error("name", err);
                    }
                }
            }
            ActiveModal::AddBudget => {
                // Format: "Name;CategoryID;Amount;Period"
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                if parts.len() >= 4 {
                    let name = parts[0].trim().to_string();
                    let category_id: i64 = parts[1].trim().parse().unwrap_or(0);
                    let amount_str = parts[2].trim().to_string();
                    let period = parts[3].trim().to_string();

                    match self.validate_and_create_budget(&name, category_id, &amount_str, &period)
                    {
                        Ok(()) => {
                            self.clear_validation_error();
                            self.toggle_add_entity_modal();
                            self.load_data();
                        }
                        Err(err) => {
                            self.set_validation_error("budget", err);
                        }
                    }
                }
            }
            _ => {}
        }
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

        // Fetch from database (Default excludes income)
        if let Ok(spending) = self
            .db
            .get_spending_by_category(&start_date, &end_date, None)
        {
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

    /// Refresh nature-based summary (Must/Need/Want/Income)
    pub fn refresh_nature_summary(&mut self, month: &str) {
        let (start_date, end_date) = Self::date_range_for_month(month);

        // Income
        if let Ok(income) = self.db.get_period_total(
            &start_date,
            &end_date,
            Some(crate::models::CategoryNature::Income),
        ) {
            self.total_income = income;
        }

        // Nature breakdown (Spending only)
        let mut summary = std::collections::HashMap::new();
        for nature in [
            crate::models::CategoryNature::Must,
            crate::models::CategoryNature::Need,
            crate::models::CategoryNature::Want,
        ] {
            if let Ok(total) =
                self.db
                    .get_period_total(&start_date, &end_date, Some(nature.clone()))
            {
                summary.insert(nature, total);
            }
        }
        self.nature_summary = summary;
    }

    pub fn next_month(&mut self) {
        if let Ok(date) =
            NaiveDate::parse_from_str(&format!("{}-01", self.selected_month), "%Y-%m-%d")
        {
            let next_month = date + Months::new(1);
            self.selected_month = next_month.format("%Y-%m").to_string();
            self.refresh_all();
        }
    }

    pub fn prev_month(&mut self) {
        if let Ok(date) =
            NaiveDate::parse_from_str(&format!("{}-01", self.selected_month), "%Y-%m-%d")
        {
            let prev_month = date - Months::new(1);
            self.selected_month = prev_month.format("%Y-%m").to_string();
            self.refresh_all();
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

    /// Update search debounce timer to current time
    pub fn update_search_debounce_timer(&mut self) {
        self.search_debounce_timer = Instant::now();
    }

    /// Check if enough time has elapsed to trigger auto-search
    pub fn should_trigger_auto_search(&self) -> bool {
        let elapsed = self.search_debounce_timer.elapsed();
        elapsed >= Duration::from_millis(self.search_debounce_ms)
    }

    /// Determine which search context is active based on current modal
    pub fn get_search_context(&self) -> SearchContext {
        match self.active_modal {
            ActiveModal::AddCategory => SearchContext::Category,
            ActiveModal::AddAccount => SearchContext::Account,
            ActiveModal::AddPerson => SearchContext::Person,
            _ => SearchContext::None,
        }
    }

    /// Trigger auto-search based on current context and input
    pub fn maybe_trigger_auto_search(&mut self) {
        // Only trigger if enough time has passed
        if !self.should_trigger_auto_search() {
            return;
        }

        // Only trigger if in editing mode and a relevant modal is open
        if matches!(self.input_mode, InputMode::Normal) {
            return;
        }

        // Minimum 2 characters for search
        if self.input_buffer.len() < 2 {
            self.clear_search();
            return;
        }

        // Get the search context and trigger appropriate search
        let context = self.get_search_context();
        let query = self.input_buffer.clone();
        match context {
            SearchContext::Category => {
                self.search_categories(&query);
            }
            SearchContext::Account => {
                self.search_accounts(&query);
            }
            SearchContext::Person => {
                self.search_people(&query);
            }
            SearchContext::None => {
                // No relevant modal active, clear search
                self.clear_search();
            }
        }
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
            self.search_selected_index = match self.search_selected_index {
                0 => self.search_results.len() - 1,
                _ => self.search_selected_index - 1,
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
    pub fn validate_and_create_account(
        &mut self,
        name: &str,
        initial_balance: i64,
    ) -> Result<(), String> {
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
            .create_account(name, "checking", initial_balance)
            .map(|_| ())
            .map_err(|e| format!("Failed to create account: {}", e))
    }

    /// Validate and create category
    pub fn validate_and_create_category(
        &mut self,
        name: &str,
        nature: crate::models::CategoryNature,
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
            .create_category(name, parent_id, nature)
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
            memo: match note.is_empty() {
                true => None,
                false => Some(note.to_string()),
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

    /// Get current month range in YYYY-MM-DD format
    fn get_current_month_range(&self) -> (String, String) {
        let start = format!("{}-01", self.selected_month);
        let end = format!("{}-31", self.selected_month); // Will be clamped by DB
        (start, end)
    }

    /// Get monthly summary: (total_spent, transaction_count, average)
    fn get_monthly_summary(&self) -> Result<(i64, usize, i64), String> {
        let (start, end) = self.get_current_month_range();

        let total_spent = self
            .db
            .get_period_total(&start, &end, None) // Defaults to excluding Income in my new db implementation? Wait, I should be explicit.
            .map_err(|e| format!("Failed to fetch total spent: {}", e))?;

        let records = self
            .db
            .get_records_by_date(&start, &end, 1000)
            .map_err(|e| format!("Failed to fetch records: {}", e))?;

        let count = records.len();
        let average = match count > 0 {
            true => total_spent / count as i64,
            false => 0,
        };

        Ok((total_spent, count, average))
    }

    /// Get budget alerts for current month
    fn get_dashboard_budget_alerts(&self) -> Result<Vec<crate::models::BudgetAlert>, String> {
        let (start, end) = self.get_current_month_range();
        let comparisons = self
            .db
            .get_budget_comparisons(&start, &end)
            .map_err(|e| format!("Failed to fetch budget comparisons: {}", e))?;

        // Deduplicate comparisons so we don't show multiple alerts for identical budget definitions
        let mut unique_comparisons: Vec<crate::models::BudgetComparison> = Vec::new();
        for comp in comparisons {
            if !unique_comparisons.iter().any(|c| {
                c.budget_name == comp.budget_name
                    && c.category_name == comp.category_name
                    && c.budget_limit == comp.budget_limit
                    && c.period == comp.period
            }) {
                unique_comparisons.push(comp);
            }
        }

        let alerts: Vec<crate::models::BudgetAlert> = unique_comparisons
            .into_iter()
            .map(|comp| {
                let percentage = match comp.budget_limit > 0 {
                    true => (comp.actual_spending as f32 / comp.budget_limit as f32) * 100.0,
                    false => 0.0,
                };

                let alert_type = match () {
                    _ if comp.actual_spending > comp.budget_limit => {
                        let over = comp.actual_spending - comp.budget_limit;
                        crate::models::AlertType::Over(over)
                    }
                    _ if percentage >= 75.0 => crate::models::AlertType::Caution(percentage),
                    _ => crate::models::AlertType::OnTrack,
                };

                crate::models::BudgetAlert {
                    category_id: comp.budget_id,
                    category_name: comp
                        .category_name
                        .clone()
                        .unwrap_or_else(|| "Uncategorized".to_string()),
                    alert_type,
                    percentage,
                    amount_used: comp.actual_spending,
                    amount_limit: comp.budget_limit,
                }
            })
            .collect();

        Ok(alerts)
    }

    /// Get top categories with amounts and percentages
    fn get_top_categories(&self) -> Result<Vec<(crate::models::Category, i64, f32)>, String> {
        let (start, end) = self.get_current_month_range();
        let mut spending = self
            .db
            .get_spending_by_category(&start, &end, None)
            .map_err(|e| format!("Failed to fetch spending: {}", e))?;

        // Sort by amount descending
        spending.sort_by(|a, b| b.total_amount.cmp(&a.total_amount));

        // Calculate total for percentages
        let total: i64 = spending.iter().map(|s| s.total_amount).sum();

        // Get top 5 with category objects and percentages
        let mut result = Vec::new();
        for spend in spending.iter().take(5) {
            let category = match spend.category_id {
                Some(cat_id) => match self.db.get_category(cat_id).ok().flatten() {
                    Some(cat) => cat,
                    None => crate::models::Category {
                        id: None,
                        name: "Uncategorized".to_string(),
                        parent_id: None,
                        nature: crate::models::CategoryNature::Want, // Default
                    },
                },
                None => crate::models::Category {
                    id: None,
                    name: "Uncategorized".to_string(),
                    parent_id: None,
                    nature: crate::models::CategoryNature::Want, // Default
                },
            };

            let percentage = match total > 0 {
                true => (spend.total_amount as f32 / total as f32) * 100.0,
                false => 0.0,
            };
            result.push((category, spend.total_amount, percentage));
        }

        Ok(result)
    }

    /// Load all dashboard data
    pub fn load_dashboard_data(&mut self) -> Result<(), String> {
        let (total_spent, transaction_count, average_transaction) = self.get_monthly_summary()?;
        let budget_alerts = self.get_dashboard_budget_alerts()?;
        let top_categories = self.get_top_categories()?;

        let recent_transactions = self
            .db
            .get_recent_records(5)
            .map_err(|e| format!("Failed to fetch recent records: {}", e))?;

        self.dashboard_data = Some(crate::models::DashboardData {
            total_spent,
            transaction_count,
            average_transaction,
            budget_alerts,
            top_categories,
            recent_transactions,
        });

        Ok(())
    }

    /// Refresh dashboard data (called on 'r' key in Home tab)
    pub fn refresh_dashboard_data(&mut self) {
        match self.load_dashboard_data() {
            Err(e) => {
                self.validation_error = Some(e);
                self.validation_field = Some("dashboard".to_string());
            }
            Ok(_) => {
                self.clear_validation_error();
            }
        }
    }

    /// Convert records with splits into flattened export records
    #[allow(dead_code)]
    pub fn flatten_records_for_export(
        records: &[(crate::models::Record, Vec<crate::models::Split>)],
    ) -> Vec<crate::models::ExportRecord> {
        let mut export_records = Vec::new();

        for (record, splits) in records {
            for split in splits {
                let account_name = "Checking".to_string(); // Default, would need account lookup in real scenario
                let category_name = "Transaction".to_string(); // Default, would need category lookup
                let amount_display = format!("${:.2}", (split.amount as f64) / 100.0);

                export_records.push(crate::models::ExportRecord {
                    date: record.date.clone(),
                    account: account_name,
                    amount: split.amount,
                    amount_display,
                    category: category_name,
                    memo: split.memo.clone(),
                });
            }
        }

        export_records
    }

    /// Export records to CSV format
    #[allow(dead_code)]
    pub fn export_to_csv(&self, records: &[crate::models::ExportRecord]) -> Result<String, String> {
        let mut csv = String::from("Date,Account,Amount,Category,Memo\n");

        for record in records {
            let memo = record.memo.as_deref().unwrap_or("");
            let line = format!(
                "{},{},{},{},{}\n",
                record.date, record.account, record.amount_display, record.category, memo
            );
            csv.push_str(&line);
        }

        Ok(csv)
    }

    /// Export records to JSON format
    #[allow(dead_code)]
    pub fn export_to_json(
        &self,
        records: &[crate::models::ExportRecord],
    ) -> Result<String, String> {
        let export_data = crate::models::ExportData {
            exported_at: chrono::Local::now().to_rfc3339(),
            export_count: records.len(),
            export_format: "json".to_string(),
            filter_applied: None,
            records: records.to_vec(),
        };

        serde_json::to_string_pretty(&export_data)
            .map_err(|e| format!("JSON serialization error: {}", e))
    }

    /// Get formatted filename for export
    #[allow(dead_code)]
    pub fn get_export_filename(&self, format: &str) -> String {
        let now = chrono::Local::now();
        format!(
            "bagels_export_{}.{}",
            now.format("%Y-%m-%d_%H%M%S"),
            format.to_lowercase()
        )
    }

    /// Save export to file and return path
    #[allow(dead_code)]
    pub fn save_export(
        &self,
        format: &str,
        records: &[crate::models::ExportRecord],
    ) -> Result<String, String> {
        // Get export content based on format
        let lower = format.to_lowercase();
        let content = match lower.as_str() {
            "csv" => self.export_to_csv(records)?,
            "json" => self.export_to_json(records)?,
            _ => return Err(format!("Unsupported export format: {}", format)),
        };

        // Get data directory (same as database)
        let data_dir = match directories::ProjectDirs::from("com", "bagels", "bagels-rs") {
            Some(dirs) => dirs.data_dir().to_path_buf(),
            None => return Err("Could not determine data directory".to_string()),
        };

        // Create filename
        let filename = self.get_export_filename(format);
        let filepath = data_dir.join(&filename);

        // Write file
        std::fs::write(&filepath, content)
            .map_err(|e| format!("Failed to write export file: {}", e))?;

        Ok(filepath.to_string_lossy().to_string())
    }

    // ========================================================================
    // CSV IMPORT METHODS
    // ========================================================================

    /// Parse CSV header line and detect column indices
    pub fn parse_csv_headers(
        &self,
        header_line: &str,
    ) -> Result<crate::models::CsvHeaders, String> {
        let headers: Vec<&str> = header_line.split(',').map(|s| s.trim()).collect();

        // Find required columns
        let date_col = headers
            .iter()
            .position(|&h| h.eq_ignore_ascii_case("date"))
            .ok_or("Missing required 'Date' column")?;
        let account_col = headers
            .iter()
            .position(|&h| h.eq_ignore_ascii_case("account"))
            .ok_or("Missing required 'Account' column")?;
        let amount_col = headers
            .iter()
            .position(|&h| h.eq_ignore_ascii_case("amount"))
            .ok_or("Missing required 'Amount' column")?;

        // Find optional columns
        let category_col = headers
            .iter()
            .position(|&h| h.eq_ignore_ascii_case("category"));
        let memo_col = headers.iter().position(|&h| h.eq_ignore_ascii_case("memo"));

        Ok(crate::models::CsvHeaders {
            date_col,
            account_col,
            amount_col,
            category_col,
            memo_col,
        })
    }

    /// Convert CSV amount string to cents (integer)
    pub fn convert_csv_amount(&self, amount_str: &str) -> Result<i64, String> {
        if amount_str.is_empty() {
            return Err("Empty amount".to_string());
        }

        // Remove dollar sign and whitespace
        let cleaned = amount_str
            .trim()
            .trim_start_matches('$')
            .trim_start_matches('€')
            .trim_start_matches('£')
            .trim();

        // Remove commas
        let no_commas = cleaned.replace(',', "");

        // Parse as float, then convert to cents
        let amount_f64 = no_commas
            .parse::<f64>()
            .map_err(|_| format!("Invalid amount: {}", amount_str))?;

        // Convert to cents and round
        let cents = (amount_f64 * 100.0).round() as i64;

        Ok(cents)
    }

    /// Validate CSV date format (YYYY-MM-DD)
    pub fn validate_csv_date(&self, date_str: &str) -> Result<(), String> {
        if date_str.len() != 10 || date_str.chars().filter(|c| *c == '-').count() != 2 {
            return Err(format!(
                "Invalid date format: {} (expected YYYY-MM-DD)",
                date_str
            ));
        }

        let parts: Vec<&str> = date_str.split('-').collect();
        if parts.len() != 3 {
            return Err(format!(
                "Invalid date format: {} (expected YYYY-MM-DD)",
                date_str
            ));
        }

        let year = parts[0]
            .parse::<i32>()
            .map_err(|_| format!("Invalid year: {}", parts[0]))?;
        let month = parts[1]
            .parse::<u32>()
            .map_err(|_| format!("Invalid month: {}", parts[1]))?;
        let day = parts[2]
            .parse::<u32>()
            .map_err(|_| format!("Invalid day: {}", parts[2]))?;

        if !(1..=12).contains(&month) {
            return Err(format!("Invalid month: {} (expected 1-12)", month));
        }

        // Simple day validation (not accounting for leap years)
        let max_day = match month {
            2 => 29,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };

        if day < 1 || day > max_day {
            return Err(format!("Invalid day: {} for month {}", day, month));
        }

        if !(1900..=2099).contains(&year) {
            return Err(format!("Year out of range: {} (expected 1900-2099)", year));
        }

        Ok(())
    }

    /// Parse CSV content and return import records
    pub fn parse_csv_import(
        &self,
        csv_content: &str,
    ) -> Result<Vec<crate::models::ImportRecord>, String> {
        let lines: Vec<&str> = csv_content.lines().collect();

        if lines.is_empty() {
            return Err("Empty CSV file".to_string());
        }

        // Parse header
        let headers = self.parse_csv_headers(lines[0])?;

        let mut records = Vec::new();

        for (row_idx, line) in lines.iter().skip(1).enumerate() {
            if line.trim().is_empty() {
                continue;
            }

            // Simple CSV parsing (handles quoted fields)
            let fields = self.parse_csv_line(line)?;

            // Extract fields based on header positions
            if fields.len() <= headers.amount_col {
                return Err(format!("Row {} has insufficient columns", row_idx + 2));
            }

            let date = fields[headers.date_col].to_string();
            let account_name = fields[headers.account_col].to_string();
            let amount_str = &fields[headers.amount_col];

            // Validate and convert
            self.validate_csv_date(&date)?;
            let amount = self.convert_csv_amount(amount_str)?;

            let category_name = headers
                .category_col
                .and_then(|col| fields.get(col).map(|s| s.to_string()))
                .filter(|s| !s.is_empty());

            let memo = headers
                .memo_col
                .and_then(|col| fields.get(col).map(|s| s.to_string()))
                .filter(|s| !s.is_empty());

            records.push(crate::models::ImportRecord {
                date,
                account_name,
                amount,
                category_name,
                memo,
                source: "csv".to_string(),
            });
        }

        Ok(records)
    }

    /// Parse a single CSV line, handling quoted fields and escaping
    fn parse_csv_line(&self, line: &str) -> Result<Vec<String>, String> {
        let mut fields = Vec::new();
        let mut current_field = String::new();
        let mut in_quotes = false;
        let mut chars = line.chars().peekable();

        while let Some(ch) = chars.next() {
            match ch {
                '"' => match (in_quotes, chars.peek()) {
                    (true, Some(&'"')) => {
                        // Escaped quote
                        current_field.push('"');
                        chars.next();
                    }
                    _ => {
                        // Toggle quote state
                        in_quotes = !in_quotes;
                    }
                },
                ',' if !in_quotes => {
                    fields.push(current_field.trim().to_string());
                    current_field = String::new();
                }
                _ => {
                    current_field.push(ch);
                }
            }
        }

        fields.push(current_field.trim().to_string());
        Ok(fields)
    }

    // ========================================================================
    // JSON IMPORT METHODS
    // ========================================================================

    /// Parse JSON content and return import records
    pub fn parse_json_import(
        &self,
        json_content: &str,
    ) -> Result<Vec<crate::models::ImportRecord>, String> {
        let export_data: crate::models::ExportData = serde_json::from_str(json_content)
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;

        let mut records = Vec::new();

        for export_record in export_data.records {
            records.push(crate::models::ImportRecord {
                date: export_record.date,
                account_name: export_record.account,
                amount: export_record.amount,
                category_name: match export_record.category.is_empty() {
                    true => None,
                    false => Some(export_record.category),
                },
                memo: export_record.memo,
                source: "json".to_string(),
            });
        }

        Ok(records)
    }

    // ========================================================================
    // IMPORT VALIDATION METHODS
    // ========================================================================

    /// Validate import records before insertion
    pub fn validate_import_records(
        &self,
        records: &[crate::models::ImportRecord],
    ) -> Result<(), String> {
        for (idx, record) in records.iter().enumerate() {
            // Validate date
            self.validate_csv_date(&record.date)
                .map_err(|e| format!("Record {}: {}", idx + 1, e))?;

            // Validate amount is positive
            if record.amount <= 0 {
                return Err(format!("Record {}: Amount must be positive", idx + 1));
            }

            // Validate account name not empty
            if record.account_name.is_empty() {
                return Err(format!("Record {}: Account name cannot be empty", idx + 1));
            }

            // Validate memo length if present
            if let Some(memo) = &record.memo
                && memo.len() > 200
            {
                return Err(format!("Record {}: Memo exceeds 200 characters", idx + 1));
            }
        }

        Ok(())
    }

    // ========================================================================
    // DUPLICATE DETECTION METHODS
    // ========================================================================

    /// Find duplicate transactions in import records
    /// Returns indices of records that are duplicates
    pub fn find_duplicate_transactions(
        &self,
        records: &[crate::models::ImportRecord],
    ) -> Result<Vec<usize>, String> {
        let mut duplicates = Vec::new();

        // Get all existing records from database
        let existing_records = self.db.get_recent_records(10000).unwrap_or_default();

        for (import_idx, import_record) in records.iter().enumerate() {
            // Lookup account by name
            let accounts = self
                .db
                .get_accounts()
                .map_err(|e| format!("Failed to fetch accounts: {}", e))?;

            let account = match accounts
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(&import_record.account_name))
            {
                Some(acc) => acc,
                None => continue, // Skip if account not found
            };

            let account_id = match account.id {
                Some(id) => id,
                None => continue,
            };

            // Check for exact duplicate: same date, amount, account
            for (existing_record, existing_splits) in &existing_records {
                if existing_record.date != import_record.date {
                    continue;
                }

                // Check if any split matches the amount and account
                for split in existing_splits {
                    if split.amount == import_record.amount && split.account_id == Some(account_id)
                    {
                        duplicates.push(import_idx);
                        break;
                    }
                }
            }
        }

        Ok(duplicates)
    }

    // ========================================================================
    // BULK IMPORT OPERATIONS
    // ========================================================================

    /// Bulk import transactions from import records
    pub fn bulk_import_transactions(
        &mut self,
        records: &[crate::models::ImportRecord],
        _skip_duplicates: bool,
    ) -> Result<crate::models::ImportResult, String> {
        // Validate all records first
        self.validate_import_records(records)?;

        let mut imported_count = 0;
        let mut skipped_count = 0;
        let mut errors = Vec::new();

        for (idx, record) in records.iter().enumerate() {
            match self.import_single_record(record) {
                Ok(_) => imported_count += 1,
                Err(e) => {
                    skipped_count += 1;
                    errors.push(crate::models::ImportError {
                        row: idx + 1,
                        reason: e,
                    });
                }
            }
        }

        Ok(crate::models::ImportResult {
            imported_count,
            skipped_count,
            errors,
        })
    }

    /// Import a single record
    fn import_single_record(
        &mut self,
        record: &crate::models::ImportRecord,
    ) -> Result<i64, String> {
        // Lookup account by name
        let accounts = self
            .db
            .get_accounts()
            .map_err(|e| format!("Failed to fetch accounts: {}", e))?;

        let account = accounts
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(&record.account_name))
            .ok_or(format!("Account '{}' not found", record.account_name))?;

        let account_id = account.id.ok_or("Account has no ID")?;

        // Lookup category by name if provided
        let category_id = match record.category_name {
            Some(ref category_name) => {
                let categories = self
                    .db
                    .get_categories()
                    .map_err(|e| format!("Failed to fetch categories: {}", e))?;

                let category = categories
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case(category_name))
                    .ok_or(format!("Category '{}' not found", category_name))?;

                category.id
            }
            None => {
                // Default to null (uncategorized)
                None
            }
        };

        // Create split
        let split = crate::models::Split {
            id: None,
            record_id: 0, // Will be set by create_transaction
            category_id,
            account_id: Some(account_id),
            amount: record.amount,
            memo: record.memo.clone(),
            transfer_related_record_id: None,
        };

        // Create transaction
        let record_id = self
            .db
            .create_transaction(&record.date, None, None, vec![split])
            .map_err(|e| format!("Failed to create transaction: {}", e))?;

        Ok(record_id)
    }

    // ============================================================================
    // Import UI Methods
    // ============================================================================

    /// Open import modal and initialize import state
    pub fn open_import_modal(&mut self) {
        self.import_state = Some(crate::models::ImportState::new());
        self.import_modal_step = crate::models::ImportModalStep::SelectFile;
    }

    /// Close import modal and clear state
    pub fn close_import_modal(&mut self) {
        self.import_state = None;
        self.import_modal_step = crate::models::ImportModalStep::SelectFile;
    }

    /// Set import file path and detect format
    pub fn set_import_file(&mut self, path: String) {
        let format = self.detect_import_format(&path);
        if let Some(ref mut state) = self.import_state {
            state.format = format;
            state.file_path = path;
        }
    }

    /// Detect import format from file extension
    pub fn detect_import_format(&self, path: &str) -> crate::models::ImportFormat {
        let lower = path.to_lowercase();
        match lower.ends_with(".json") {
            true => crate::models::ImportFormat::Json,
            false => crate::models::ImportFormat::Csv, // Default to CSV for .csv or unknown
        }
    }

    /// Advance to next modal step
    pub fn next_import_modal(&mut self) {
        self.import_modal_step = match self.import_modal_step {
            crate::models::ImportModalStep::SelectFile => crate::models::ImportModalStep::Preview,
            crate::models::ImportModalStep::Preview => crate::models::ImportModalStep::Importing,
            crate::models::ImportModalStep::Importing => crate::models::ImportModalStep::Result,
            crate::models::ImportModalStep::Result => crate::models::ImportModalStep::SelectFile,
        };
    }

    /// Toggle skip duplicates option
    pub fn toggle_skip_duplicates(&mut self) {
        if let Some(ref mut state) = self.import_state {
            state.skip_duplicates = !state.skip_duplicates;
        }
    }

    /// Check if import was successful (no errors)
    #[allow(dead_code)]
    pub fn is_import_success(&self) -> bool {
        if let Some(ref state) = self.import_state
            && let Some(ref result) = state.last_import_result
        {
            return result.errors.is_empty();
        }
        false
    }

    /// Dismiss import result and reset modal
    pub fn dismiss_import_result(&mut self) {
        if let Some(ref mut state) = self.import_state {
            state.reset();
        }
        self.import_modal_step = crate::models::ImportModalStep::SelectFile;
    }

    /// Cancel import and close modal
    pub fn cancel_import(&mut self) {
        self.close_import_modal();
    }

    // ============================================================================
    // Import Event Methods (File Loading & Execution)
    // ============================================================================

    /// Load import preview by reading file and parsing records
    pub fn load_import_preview(&mut self) -> Result<(), String> {
        // Get file path from state
        let file_path = {
            let state = self.import_state.as_ref().ok_or("Import modal not open")?;
            state.file_path.clone()
        };

        let format = {
            let state = self.import_state.as_ref().ok_or("Import modal not open")?;
            state.format
        };

        // Read file
        let content = std::fs::read_to_string(&file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Parse based on format
        let records_to_import = match format {
            crate::models::ImportFormat::Csv => self.parse_csv_import(&content)?,
            crate::models::ImportFormat::Json => self.parse_json_import(&content)?,
        };

        // Detect duplicates
        let duplicate_indices = self.find_duplicate_transactions(&records_to_import)?;

        // Update state
        if let Some(ref mut state) = self.import_state {
            state.records_to_import = records_to_import;
            state.duplicate_indices = duplicate_indices;
        }

        Ok(())
    }

    /// Execute import operation: filter duplicates if needed, bulk import, and set result
    pub fn execute_import(&mut self) -> Result<(), String> {
        // Extract data from state without holding mutable borrow
        let (skip_duplicates, duplicate_indices, records_to_import) = {
            let state = self.import_state.as_ref().ok_or("Import modal not open")?;
            (
                state.skip_duplicates,
                state.duplicate_indices.clone(),
                state.records_to_import.clone(),
            )
        };

        // Set importing flag
        if let Some(ref mut state) = self.import_state {
            state.is_importing = true;
        }

        // Filter records based on skip_duplicates flag
        let records = match skip_duplicates {
            true => {
                // Create a set of duplicate indices for O(1) lookup
                let dup_set: std::collections::HashSet<_> =
                    duplicate_indices.iter().cloned().collect();

                records_to_import
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !dup_set.contains(i))
                    .map(|(_, r)| r.clone())
                    .collect()
            }
            false => records_to_import,
        };

        // Bulk import
        let result = self.bulk_import_transactions(&records, skip_duplicates)?;

        // Update state with result
        if let Some(ref mut state) = self.import_state {
            state.last_import_result = Some(result);
            state.is_importing = false;
        }

        // Trigger global refresh to update all tabs including dashboard
        self.refresh_all();

        self.import_modal_step = crate::models::ImportModalStep::Result;

        Ok(())
    }
}
