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
    pub selected_month: String, // "YYYY-MM" format

    // Search State
    pub search_results: Vec<SearchResult>,
    pub search_selected_index: usize,

    // Validation State
    pub validation_error: Option<String>,
    pub validation_field: Option<String>,

    // Dashboard Data
    pub dashboard_data: Option<crate::models::DashboardData>,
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
            dashboard_data: None,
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
                // Format: "Name;Type" (Type is optional)
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                let name = parts
                    .first()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();

                match self.validate_and_create_account(&name) {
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
                // Format: "Name;ParentID" (ParentID optional)
                let parts: Vec<&str> = self.input_buffer.split(';').collect();
                let name = parts
                    .first()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let parent_id = parts.get(1).and_then(|s| s.trim().parse().ok());

                match self.validate_and_create_category(&name, parent_id) {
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

    /// Get current month in YYYY-MM format
    fn get_current_month_range(&self) -> (String, String) {
        let now = Local::now();
        let year = now.year();
        let month = now.month();
        let start = format!("{:04}-{:02}-01", year, month);
        let end = format!("{:04}-{:02}-31", year, month); // Will be clamped by DB
        (start, end)
    }

    /// Get monthly summary: (total_spent, transaction_count, average)
    fn get_monthly_summary(&self) -> Result<(i64, usize, i64), String> {
        let (start, end) = self.get_current_month_range();
        let records = self
            .db
            .get_records_by_date(&start, &end, 1000)
            .map_err(|e| format!("Failed to fetch records: {}", e))?;

        let total_spent: i64 = records
            .iter()
            .flat_map(|(_, splits)| splits.iter())
            .map(|s| s.amount.abs())
            .sum();

        let count = records.len();
        let average = if count > 0 {
            total_spent / count as i64
        } else {
            0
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

        let alerts: Vec<crate::models::BudgetAlert> = comparisons
            .iter()
            .map(|comp| {
                let percentage = if comp.budget_limit > 0 {
                    (comp.actual_spending as f32 / comp.budget_limit as f32) * 100.0
                } else {
                    0.0
                };

                let alert_type = if comp.actual_spending > comp.budget_limit {
                    let over = comp.actual_spending - comp.budget_limit;
                    crate::models::AlertType::Over(over)
                } else if percentage >= 75.0 {
                    crate::models::AlertType::Caution(percentage)
                } else {
                    crate::models::AlertType::OnTrack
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
            .get_spending_by_category(&start, &end)
            .map_err(|e| format!("Failed to fetch spending: {}", e))?;

        // Sort by amount descending
        spending.sort_by(|a, b| b.total_amount.cmp(&a.total_amount));

        // Calculate total for percentages
        let total: i64 = spending.iter().map(|s| s.total_amount).sum();

        // Get top 5 with category objects and percentages
        let mut result = Vec::new();
        for spend in spending.iter().take(5) {
            if let Some(cat_id) = spend.category_id {
                if let Ok(Some(category)) = self.db.get_category(cat_id) {
                    let percentage = if total > 0 {
                        (spend.total_amount as f32 / total as f32) * 100.0
                    } else {
                        0.0
                    };
                    result.push((category, spend.total_amount, percentage));
                }
            }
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
        let _ = self.load_dashboard_data();
    }
}
