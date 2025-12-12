use crate::db::Database;

pub enum CurrentTab {
    Home,
    Manager,
    Insights,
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

pub struct App {
    pub db: Database,
    pub should_quit: bool,
    pub current_tab: CurrentTab,
    pub manager_sub_tab: ManagerSubTab,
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
}

impl App {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            should_quit: false,
            current_tab: CurrentTab::Home,
            manager_sub_tab: ManagerSubTab::Accounts,
            input_mode: InputMode::Normal,
            active_modal: ActiveModal::None,
            input_buffer: String::new(),
            accounts: Vec::new(),
            categories: Vec::new(),
            people: Vec::new(),
            budgets: Vec::new(),
            recent_records: Vec::new(),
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
}
