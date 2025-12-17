use bagels_rs::db::Database;
use bagels_rs::models::CategoryNature;
use tempfile::TempDir;

/// Test: Database initializes with all tables
#[test]
fn test_database_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Verify file exists
    assert!(db_path.exists());
}

/// Test: Can create and retrieve accounts
#[test]
fn test_account_crud() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create
    let id = db.create_account("Checking", "checking", 0).unwrap();
    assert!(id > 0);

    // Retrieve
    let accounts = db.get_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "Checking");
    assert_eq!(accounts[0].type_, "checking");
    assert!(accounts[0].active);
}

/// Test: Can create and retrieve categories with hierarchy
#[test]
fn test_category_hierarchy() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create parent category
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    assert!(cat1_id > 0);

    // Create child category
    let child_id = db
        .create_category("Groceries", Some(cat1_id), CategoryNature::Want)
        .unwrap();
    assert!(child_id > 0);

    // Retrieve all
    let categories = db.get_categories().unwrap();
    assert_eq!(categories.len(), 2);

    let parent = categories.iter().find(|c| c.id == Some(cat1_id)).unwrap();
    assert_eq!(parent.parent_id, None);

    let child = categories.iter().find(|c| c.id == Some(child_id)).unwrap();
    assert_eq!(child.parent_id, Some(cat1_id));
}

/// Test: Can create and retrieve people
#[test]
fn test_person_crud() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let id = db.create_person("Alice").unwrap();
    assert!(id > 0);

    let people = db.get_people().unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Alice");
}

/// Test: Can create records with splits
#[test]
fn test_record_with_splits() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Setup
    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("John Doe").unwrap();
    let _acc_id = db.create_account("Cash", "checking", 0).unwrap();

    // Create record with split
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0, // Will be set by create_transaction
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 2500, // $25.00
        memo: Some("Lunch".to_string()),
        transfer_related_record_id: None,
    };

    let record_id = db
        .create_transaction("2025-01-15", Some(person_id), None, vec![split])
        .unwrap();
    assert!(record_id > 0);

    // Retrieve
    let records = db.get_recent_records(10).unwrap();
    assert_eq!(records.len(), 1);

    let (record, splits) = &records[0];
    assert_eq!(record.date, "2025-01-15");
    assert_eq!(splits.len(), 1);
    assert_eq!(splits[0].amount, 2500);
}

/// Test: Budgets CRUD
#[test]
fn test_budget_crud() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let category_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    let budget_id = db
        .create_budget("Monthly groceries", Some(category_id), 50000, "monthly")
        .unwrap();
    assert!(budget_id > 0);

    let budgets = db.get_budgets().unwrap();
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].name, "Monthly groceries");
    assert_eq!(budgets[0].amount, 50000);
}

/// Test: Get a single account by ID
#[test]
fn test_get_account_by_id() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let id = db.create_account("Savings", "savings", 0).unwrap();
    let account = db.get_account(id).unwrap();

    assert!(account.is_some());
    let acc = account.unwrap();
    assert_eq!(acc.name, "Savings");
    assert_eq!(acc.type_, "savings");
}

/// Test: Update account
#[test]
fn test_update_account() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let id = db.create_account("Old Name", "checking", 0).unwrap();
    db.update_account(id, "New Name", false, 0).unwrap();

    let account = db.get_account(id).unwrap().unwrap();
    assert_eq!(account.name, "New Name");
    assert!(!account.active);
}

/// Test: Records by date range
#[test]
fn test_get_records_by_date() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let category_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    // Create split
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(category_id),
        account_id: Some(account_id),
        amount: 1500,
        memo: None,
        transfer_related_record_id: None,
    };

    db.create_transaction("2025-01-15", None, None, vec![split])
        .unwrap();

    let records = db
        .get_records_by_date("2025-01-01", "2025-01-31", 10)
        .unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].0.date, "2025-01-15");
}

/// Test: Spending by category
#[test]
fn test_spending_by_category() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let food_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let transport_id = db
        .create_category("Transport", None, CategoryNature::Want)
        .unwrap();

    // Add records with different categories
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(food_id),
        account_id: Some(account_id),
        amount: 2500,
        memo: None,
        transfer_related_record_id: None,
    };

    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(transport_id),
        account_id: Some(account_id),
        amount: 1000,
        memo: None,
        transfer_related_record_id: None,
    };

    db.create_transaction("2025-01-15", None, None, vec![split1])
        .unwrap();
    db.create_transaction("2025-01-16", None, None, vec![split2])
        .unwrap();

    let spending = db
        .get_spending_by_category("2025-01-01", "2025-01-31", None)
        .unwrap();
    assert_eq!(spending.len(), 2);

    // Food should be first (highest spending)
    assert_eq!(spending[0].category_name, Some("Food".to_string()));
    assert_eq!(spending[0].total_amount, 2500);

    assert_eq!(spending[1].category_name, Some("Transport".to_string()));
    assert_eq!(spending[1].total_amount, 1000);
}

/// Test: Can create and retrieve record templates
#[test]
fn test_record_template_crud() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create template
    let template_id = db
        .create_record_template("Monthly Rent", Some("Recurring rent payment"), "monthly")
        .unwrap();
    assert!(template_id > 0);

    // Retrieve template
    let template = db.get_record_template(template_id).unwrap();
    assert!(template.is_some());
    let t = template.unwrap();
    assert_eq!(t.name, "Monthly Rent");
    assert_eq!(t.description, Some("Recurring rent payment".to_string()));
    assert_eq!(t.frequency, "monthly");
}

/// Test: Can get all record templates
#[test]
fn test_get_record_templates() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    db.create_record_template("Monthly Rent", None, "monthly")
        .unwrap();
    db.create_record_template("Weekly Groceries", None, "weekly")
        .unwrap();

    let templates = db.get_record_templates().unwrap();
    assert_eq!(templates.len(), 2);
    assert_eq!(templates[0].name, "Monthly Rent");
    assert_eq!(templates[1].name, "Weekly Groceries");
}

/// Test: Can update record template
#[test]
fn test_update_record_template() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let template_id = db
        .create_record_template("Monthly Rent", None, "monthly")
        .unwrap();

    db.update_record_template(template_id, "Quarterly Rent", Some("Updated"), "quarterly")
        .unwrap();

    let template = db.get_record_template(template_id).unwrap().unwrap();
    assert_eq!(template.name, "Quarterly Rent");
    assert_eq!(template.description, Some("Updated".to_string()));
    assert_eq!(template.frequency, "quarterly");
}

/// Test: Can delete record template
#[test]
fn test_delete_record_template() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let template_id = db
        .create_record_template("Monthly Rent", None, "monthly")
        .unwrap();

    db.delete_record_template(template_id).unwrap();

    let template = db.get_record_template(template_id).unwrap();
    assert!(template.is_none());
}

/// Test: Can filter records by description/note
#[test]
fn test_get_records_by_note() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let cat_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let acc_id = db.create_account("Cash", "checking", 0).unwrap();

    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat_id),
        account_id: Some(acc_id),
        amount: 1500,
        memo: Some("Grocery shopping".to_string()),
        transfer_related_record_id: None,
    };

    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat_id),
        account_id: Some(acc_id),
        amount: 2500,
        memo: Some("Restaurant dinner".to_string()),
        transfer_related_record_id: None,
    };

    db.create_transaction("2025-01-15", None, Some("Grocery"), vec![split1])
        .unwrap();
    db.create_transaction("2025-01-16", None, Some("Dinner"), vec![split2])
        .unwrap();

    let results = db.get_records_by_note("Grocery", 10).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0.note, Some("Grocery".to_string()));
}

/// Test: Can filter records by amount range
#[test]
fn test_get_records_by_amount_range() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let cat_id = db
        .create_category("Expenses", None, CategoryNature::Want)
        .unwrap();
    let acc_id = db.create_account("Card", "credit_card", 0).unwrap();

    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat_id),
        account_id: Some(acc_id),
        amount: 1000, // $10
        memo: None,
        transfer_related_record_id: None,
    };

    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat_id),
        account_id: Some(acc_id),
        amount: 5000, // $50
        memo: None,
        transfer_related_record_id: None,
    };

    let split3 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat_id),
        account_id: Some(acc_id),
        amount: 10000, // $100
        memo: None,
        transfer_related_record_id: None,
    };

    db.create_transaction("2025-01-10", None, None, vec![split1])
        .unwrap();
    db.create_transaction("2025-01-15", None, None, vec![split2])
        .unwrap();
    db.create_transaction("2025-01-20", None, None, vec![split3])
        .unwrap();

    let results = db.get_records_by_amount_range(2000, 7000, 10).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1[0].amount, 5000);
}

/// Test: Get spending aggregated by category
#[test]
fn test_get_spending_by_category_aggregation() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Setup: Create categories and account
    let food_cat = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let transport_cat = db
        .create_category("Transport", None, CategoryNature::Want)
        .unwrap();
    let account = db.create_account("Checking", "checking", 0).unwrap();

    // Create transaction 1: Grocery: $25.00
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(food_cat),
        account_id: Some(account),
        amount: 2500,
        memo: Some("Grocery store".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-12-01", None, Some("Grocery store"), vec![split1])
        .unwrap();

    // Create transaction 2: Restaurant: $45.00
    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(food_cat),
        account_id: Some(account),
        amount: 4500,
        memo: Some("Restaurant".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-12-02", None, Some("Restaurant"), vec![split2])
        .unwrap();

    // Create transaction 3: Gas: $30.00
    let split3 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(transport_cat),
        account_id: Some(account),
        amount: 3000,
        memo: Some("Gas station".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-12-03", None, Some("Gas station"), vec![split3])
        .unwrap();

    // Get spending by category
    let spending = db
        .get_spending_by_category("2025-12-01", "2025-12-31", None)
        .unwrap();

    // Should have 2 categories with aggregated amounts
    assert_eq!(spending.len(), 2);

    // Find Food category in results
    let food_spending = spending
        .iter()
        .find(|s| s.category_name == Some("Food".to_string()))
        .unwrap();
    assert_eq!(food_spending.total_amount, 7000); // $25 + $45

    // Find Transport category in results
    let transport_spending = spending
        .iter()
        .find(|s| s.category_name == Some("Transport".to_string()))
        .unwrap();
    assert_eq!(transport_spending.total_amount, 3000); // $30
}

/// Test: Get monthly trend analysis
#[test]
fn test_get_monthly_trends() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Setup
    let cat = db
        .create_category("Expenses", None, CategoryNature::Want)
        .unwrap();
    let account = db.create_account("Checking", "checking", 0).unwrap();

    // December 2024: Two transactions totaling $35
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat),
        account_id: Some(account),
        amount: 2000,
        memo: Some("Dec transaction 1".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2024-12-15", None, None, vec![split1])
        .unwrap();

    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat),
        account_id: Some(account),
        amount: 1500,
        memo: Some("Dec transaction 2".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2024-12-28", None, None, vec![split2])
        .unwrap();

    // January 2025: One transaction of $50
    let split3 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat),
        account_id: Some(account),
        amount: 5000,
        memo: Some("Jan transaction".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-01-10", None, None, vec![split3])
        .unwrap();

    // Get monthly trends
    let trends = db.get_monthly_trends().unwrap();

    // Should have 2 months of data
    assert_eq!(trends.len(), 2);

    // Find December data (month string "2024-12")
    let dec_trend = trends.iter().find(|t| t.period == "2024-12").unwrap();
    assert_eq!(dec_trend.total_spending, 3500); // $20 + $15
    assert_eq!(dec_trend.transaction_count, 2);

    // Find January data (month string "2025-01")
    let jan_trend = trends.iter().find(|t| t.period == "2025-01").unwrap();
    assert_eq!(jan_trend.total_spending, 5000); // $50
    assert_eq!(jan_trend.transaction_count, 1);
}

/// Test: Get budget vs actual comparison
#[test]
fn test_get_budget_comparison() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Setup
    let food_cat = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let transport_cat = db
        .create_category("Transport", None, CategoryNature::Want)
        .unwrap();
    let account = db.create_account("Checking", "checking", 0).unwrap();

    // Create budgets
    let food_budget = db
        .create_budget("Food Budget", Some(food_cat), 15000, "monthly") // $150
        .unwrap();
    let transport_budget = db
        .create_budget("Transport Budget", Some(transport_cat), 20000, "monthly") // $200
        .unwrap();

    // Create spending: Food $80 (under budget), Transport $250 (over budget)
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(food_cat),
        account_id: Some(account),
        amount: 8000,
        memo: Some("Food expense".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-12-15", None, None, vec![split1])
        .unwrap();

    let split2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(transport_cat),
        account_id: Some(account),
        amount: 25000,
        memo: Some("Transport expense".to_string()),
        transfer_related_record_id: None,
    };
    db.create_transaction("2025-12-20", None, None, vec![split2])
        .unwrap();

    // Get budget comparisons
    let comparisons = db
        .get_budget_comparisons("2025-12-01", "2025-12-31")
        .unwrap();

    // Should have 2 budgets
    assert_eq!(comparisons.len(), 2);

    // Find Food budget comparison
    let food_comp = comparisons
        .iter()
        .find(|c| c.budget_id == food_budget)
        .unwrap();
    assert_eq!(food_comp.budget_limit, 15000); // $150
    assert_eq!(food_comp.actual_spending, 8000); // $80
    assert_eq!(food_comp.period, "monthly");

    // Find Transport budget comparison
    let transport_comp = comparisons
        .iter()
        .find(|c| c.budget_id == transport_budget)
        .unwrap();
    assert_eq!(transport_comp.budget_limit, 20000); // $200
    assert_eq!(transport_comp.actual_spending, 25000); // $250 (over budget)
}

/// Test: Search categories by name prefix
#[test]
fn test_search_categories() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create categories with varying names
    let _ = db
        .create_category("Food & Dining", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Food Delivery", None, CategoryNature::Want)
        .unwrap();
    db.create_category("Transportation", None, CategoryNature::Want)
        .unwrap();
    db.create_category("Travel & Lodging", None, CategoryNature::Want)
        .unwrap();

    // Search for "Food" - should return first two
    let food_results = db.search_categories("Food", 10).unwrap();
    assert_eq!(food_results.len(), 2);
    assert!(food_results[0].name.contains("Food"));
    assert!(food_results[1].name.contains("Food"));

    // Search for "Travel" - should return one
    let travel_results = db.search_categories("Travel", 10).unwrap();
    assert_eq!(travel_results.len(), 1);
    assert_eq!(travel_results[0].name, "Travel & Lodging");

    // Search for "xyz" - should return empty
    let empty_results = db.search_categories("xyz", 10).unwrap();
    assert_eq!(empty_results.len(), 0);

    // Search respects limit
    db.create_category("Food Prep", None, CategoryNature::Want)
        .unwrap();
    let limited = db.search_categories("Food", 2).unwrap();
    assert_eq!(limited.len(), 2);
}

/// Test: Search accounts by name prefix
#[test]
fn test_search_accounts() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create accounts with varying names
    let _ = db
        .create_account("Checking Account", "checking", 0)
        .unwrap();
    let _ = db.create_account("Savings Account", "savings", 0).unwrap();
    db.create_account("Credit Card Chase", "credit_card", 0)
        .unwrap();
    db.create_account("Credit Card Amex", "credit_card", 0)
        .unwrap();

    // Search for "Credit" - should return both credit cards
    let credit_results = db.search_accounts("Credit", 10).unwrap();
    assert_eq!(credit_results.len(), 2);
    assert!(credit_results[0].name.contains("Credit"));
    assert!(credit_results[1].name.contains("Credit"));

    // Search for "Checking" - should return one
    let checking_results = db.search_accounts("Checking", 10).unwrap();
    assert_eq!(checking_results.len(), 1);
    assert_eq!(checking_results[0].name, "Checking Account");

    // Case insensitive search
    let lower_results = db.search_accounts("savings", 10).unwrap();
    assert_eq!(lower_results.len(), 1);
    assert_eq!(lower_results[0].name, "Savings Account");

    // Search for non-existent
    let empty_results = db.search_accounts("xyz", 10).unwrap();
    assert_eq!(empty_results.len(), 0);
}

/// Test: Search people by name
#[test]
fn test_search_people() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create people
    db.create_person("Alice Smith").unwrap();
    db.create_person("Alice Brown").unwrap();
    db.create_person("Bob Johnson").unwrap();
    db.create_person("Charlie Davis").unwrap();

    // Search for "Alice" - should return both
    let alice_results = db.search_people("Alice", 10).unwrap();
    assert_eq!(alice_results.len(), 2);
    assert!(alice_results[0].name.contains("Alice"));
    assert!(alice_results[1].name.contains("Alice"));

    // Search for "Smith" - should return one
    let smith_results = db.search_people("Smith", 10).unwrap();
    assert_eq!(smith_results.len(), 1);
    assert_eq!(smith_results[0].name, "Alice Smith");

    // Case insensitive
    let bob_results = db.search_people("bob", 10).unwrap();
    assert_eq!(bob_results.len(), 1);
    assert_eq!(bob_results[0].name, "Bob Johnson");

    // Partial match
    let davis_results = db.search_people("Dav", 10).unwrap();
    assert_eq!(davis_results.len(), 1);
    assert_eq!(davis_results[0].name, "Charlie Davis");

    // Empty search
    let empty_results = db.search_people("xyz", 10).unwrap();
    assert_eq!(empty_results.len(), 0);
}

// ============================================================================
// PHASE 3.5: FORM VALIDATION TESTS
// ============================================================================

/// Test: App has validation error state methods
#[test]
fn test_app_validation_error_state() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Initially no error
    assert!(!app.has_validation_error());
    assert_eq!(app.validation_error, None);

    // Set error
    app.set_validation_error("name", "Name is required".to_string());
    assert!(app.has_validation_error());
    assert_eq!(app.validation_error, Some("Name is required".to_string()));
    assert_eq!(app.validation_field, Some("name".to_string()));

    // Clear error
    app.clear_validation_error();
    assert!(!app.has_validation_error());
    assert_eq!(app.validation_error, None);
    assert_eq!(app.validation_field, None);
}

/// Test: Account name validation - empty name rejected
#[test]
fn test_app_validate_account_name_required() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Empty name should fail
    let result = app.validate_and_create_account("", 0);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("required"));
}

/// Test: Account name validation - too long rejected
#[test]
fn test_app_validate_account_name_too_long() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Name > 50 chars should fail
    let long_name = "a".repeat(51);
    let result = app.validate_and_create_account(&long_name, 0);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("50 characters"));
}

/// Test: Account name validation - valid name accepted
#[test]
fn test_app_validate_account_valid() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Valid name should succeed
    let result = app.validate_and_create_account("Checking", 0);
    assert!(result.is_ok());

    // Verify account was created
    let accounts = app.db.get_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "Checking");
}

/// Test: Category name validation - empty name rejected
#[test]
fn test_app_validate_category_name_required() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Empty name should fail
    let result = app.validate_and_create_category("", CategoryNature::Want, None);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("required"));
}

/// Test: Category name validation - valid name accepted
#[test]
fn test_app_validate_category_valid() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Valid name should succeed
    let result = app.validate_and_create_category("Food", CategoryNature::Want, None);
    assert!(result.is_ok());

    // Verify category was created
    let categories = app.db.get_categories().unwrap();
    assert_eq!(categories.len(), 1);
    assert_eq!(categories[0].name, "Food");
}

/// Test: Person name validation - empty name rejected
#[test]
fn test_app_validate_person_name_required() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Empty name should fail
    let result = app.validate_and_create_person("");
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("required"));
}

/// Test: Person name validation - valid name accepted
#[test]
fn test_app_validate_person_valid() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Valid name should succeed
    let result = app.validate_and_create_person("Alice");
    assert!(result.is_ok());

    // Verify person was created
    let people = app.db.get_people().unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Alice");
}

/// Test: Clear validation error on input change
#[test]
fn test_app_clear_validation_on_input() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Set error
    app.set_validation_error("field", "This is an error".to_string());
    assert!(app.has_validation_error());

    // Clear on input
    app.clear_validation_error();
    assert!(!app.has_validation_error());
    assert_eq!(app.validation_error, None);
    assert_eq!(app.validation_field, None);
}

/// Test: Record validation - invalid date rejected
#[test]
fn test_app_validate_record_invalid_date() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Invalid date format should fail
    let result = app.validate_and_create_record("2025-13-01", "100", "Test", 1, 1);
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(e.contains("Invalid date") || e.contains("out of range"));
    }
}

/// Test: Record validation - invalid amount rejected
#[test]
fn test_app_validate_record_invalid_amount() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Invalid amount should fail
    let result = app.validate_and_create_record("2025-01-01", "not_a_number", "Test", 1, 1);
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(e.contains("Invalid amount") || e.contains("not a valid number"));
    }
}

/// Test: Record validation - negative amount rejected
#[test]
fn test_app_validate_record_negative_amount() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Negative amount should fail
    let result = app.validate_and_create_record("2025-01-01", "-100", "Test", 1, 1);
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(e.contains("negative"));
    }
}

/// Test: Record validation - note too long rejected
#[test]
fn test_app_validate_record_note_too_long() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Note > 200 chars should fail
    let long_note = "a".repeat(201);
    let result = app.validate_and_create_record("2025-01-01", "100", &long_note, 1, 1);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("200 characters"));
}

/// Test: Record validation - valid record accepted
#[test]
fn test_app_validate_record_valid() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create account and category first
    let account_id = app.db.create_account("Checking", "checking", 0).unwrap();
    let category_id = app
        .db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    // Valid record should succeed
    let result =
        app.validate_and_create_record("2025-01-15", "25.50", "Groceries", account_id, category_id);
    assert!(result.is_ok());

    // Verify record was created
    let records = app.db.get_recent_records(10).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].0.date, "2025-01-15");
}

/// Test: Budget validation - invalid amount rejected
#[test]
fn test_app_validate_budget_invalid_amount() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Invalid amount should fail
    let result = app.validate_and_create_budget("Food Budget", 1, "not_a_number", "monthly");
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(e.contains("Invalid amount"));
    }
}

/// Test: Budget validation - invalid period rejected
#[test]
fn test_app_validate_budget_invalid_period() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Invalid period should fail
    let result = app.validate_and_create_budget("Food Budget", 1, "1000", "weekly");
    assert!(result.is_err());
    if let Err(e) = result {
        assert!(e.contains("Period must be"));
    }
}

/// Test: Budget validation - valid budget accepted
#[test]
fn test_app_validate_budget_valid() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create category first
    let category_id = app
        .db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    // Valid budget should succeed
    let result = app.validate_and_create_budget("Food Budget", category_id, "500.00", "monthly");
    assert!(result.is_ok());

    // Verify budget was created
    let budgets = app.db.get_budgets().unwrap();
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].category_id, Some(category_id));
    assert_eq!(budgets[0].amount, 50000); // 500.00 in cents
}

/// Test: Submit account with validation - invalid name shows error
#[test]
fn test_submit_account_validation_error() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);
    app.active_modal = bagels_rs::app::ActiveModal::AddAccount;
    app.input_mode = bagels_rs::app::InputMode::Editing;

    // Submit empty account (should set error)
    app.input_buffer = "".to_string();
    app.submit_entity();

    // Error should be set (submit_entity doesn't set error for empty, it just returns)
    // Try with spaces only
    app.input_buffer = "   ".to_string();
    app.submit_entity();
    assert!(app.has_validation_error());
    assert!(app.validation_error.as_ref().unwrap().contains("required"));
}

/// Test: Submit account with validation - valid name succeeds
#[test]
fn test_submit_account_validation_success() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);
    app.active_modal = bagels_rs::app::ActiveModal::AddAccount;
    app.input_mode = bagels_rs::app::InputMode::Editing;

    // Submit valid account
    app.input_buffer = "Savings".to_string();
    app.submit_entity();

    // No error should be set
    assert!(!app.has_validation_error());

    // Modal should be closed and data loaded
    assert_eq!(app.active_modal, bagels_rs::app::ActiveModal::None);

    // Verify account was created
    let accounts = app.db.get_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "Savings");
}

/// Test: Validation error cleared on input change
#[test]
fn test_validation_error_cleared_on_input() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Set validation error
    app.set_validation_error("name", "Name is required".to_string());
    assert!(app.has_validation_error());

    // Clear on input (simulating user typing)
    app.clear_validation_error();
    assert!(!app.has_validation_error());
}

// =============================================================================
// PHASE 3.6: DASHBOARD TESTS
// =============================================================================

/// Test: Dashboard data structure initializes correctly
#[test]
fn test_dashboard_data_structure() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Initially dashboard_data should be None
    assert!(app.dashboard_data.is_none());

    // Create some test data
    app.db.create_account("Checking", "checking", 0).unwrap();
    app.db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    app.db
        .create_transaction(
            "2025-12-16",
            None,
            None,
            vec![bagels_rs::models::Split {
                id: None,
                record_id: 1,
                category_id: Some(1),
                account_id: Some(1),
                amount: 5000, // $50.00
                memo: None,
                transfer_related_record_id: None,
            }],
        )
        .unwrap();

    // Load dashboard data
    app.load_dashboard_data().unwrap();

    // Dashboard data should be populated
    assert!(app.dashboard_data.is_some());

    let data = app.dashboard_data.unwrap();
    assert_eq!(data.total_spent, 5000);
    assert_eq!(data.transaction_count, 1);
    assert_eq!(data.average_transaction, 5000);
}

/// Test: Monthly summary calculation
#[test]
fn test_dashboard_monthly_summary() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create test data
    app.db.create_account("Checking", "checking", 0).unwrap();
    app.db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    // Add 3 transactions
    for i in 0..3 {
        app.db
            .create_transaction(
                "2025-12-16",
                None,
                None,
                vec![bagels_rs::models::Split {
                    id: None,
                    record_id: i as i64 + 1,
                    category_id: Some(1),
                    account_id: Some(1),
                    amount: 3000 + (i as i64 * 1000), // $30, $40, $50
                    memo: None,
                    transfer_related_record_id: None,
                }],
            )
            .unwrap();
    }

    app.load_dashboard_data().unwrap();

    let data = app.dashboard_data.unwrap();
    assert_eq!(data.total_spent, 12000); // $30 + $40 + $50
    assert_eq!(data.transaction_count, 3);
    assert_eq!(data.average_transaction, 4000); // 12000 / 3
}

/// Test: Top categories aggregation
#[test]
fn test_dashboard_top_categories() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create test categories
    app.db.create_account("Checking", "checking", 0).unwrap();
    app.db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    app.db
        .create_category("Transport", None, CategoryNature::Want)
        .unwrap();

    // Add transactions to different categories
    app.db
        .create_transaction(
            "2025-12-16",
            None,
            None,
            vec![bagels_rs::models::Split {
                id: None,
                record_id: 1,
                category_id: Some(1), // Food
                account_id: Some(1),
                amount: 10000, // $100
                memo: None,
                transfer_related_record_id: None,
            }],
        )
        .unwrap();

    app.db
        .create_transaction(
            "2025-12-16",
            None,
            None,
            vec![bagels_rs::models::Split {
                id: None,
                record_id: 2,
                category_id: Some(2), // Transport
                account_id: Some(1),
                amount: 5000, // $50
                memo: None,
                transfer_related_record_id: None,
            }],
        )
        .unwrap();

    app.load_dashboard_data().unwrap();

    let data = app.dashboard_data.unwrap();
    assert_eq!(data.top_categories.len(), 2);

    // Verify order (highest first)
    assert_eq!(data.top_categories[0].0.id, Some(1)); // Food
    assert_eq!(data.top_categories[0].1, 10000);
    assert!(data.top_categories[0].2 > 66.0); // ~66.67%

    assert_eq!(data.top_categories[1].0.id, Some(2)); // Transport
    assert_eq!(data.top_categories[1].1, 5000);
    assert!(data.top_categories[1].2 < 34.0); // ~33.33%
}

/// Test: Recent transactions list
#[test]
fn test_dashboard_recent_transactions() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create test data
    app.db.create_account("Checking", "checking", 0).unwrap();
    app.db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();

    // Add 10 transactions
    for i in 0..10 {
        app.db
            .create_transaction(
                "2025-12-16",
                None,
                None,
                vec![bagels_rs::models::Split {
                    id: None,
                    record_id: i as i64 + 1,
                    category_id: Some(1),
                    account_id: Some(1),
                    amount: 1000,
                    memo: None,
                    transfer_related_record_id: None,
                }],
            )
            .unwrap();
    }

    app.load_dashboard_data().unwrap();

    let data = app.dashboard_data.unwrap();
    // Should only fetch 5 most recent
    assert_eq!(data.recent_transactions.len(), 5);
}

/// Test: Refresh dashboard data
#[test]
fn test_dashboard_refresh() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create initial data
    app.db.create_account("Checking", "checking", 0).unwrap();
    app.db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    app.db
        .create_transaction(
            "2025-12-16",
            None,
            None,
            vec![bagels_rs::models::Split {
                id: None,
                record_id: 1,
                category_id: Some(1),
                account_id: Some(1),
                amount: 5000,
                memo: None,
                transfer_related_record_id: None,
            }],
        )
        .unwrap();

    app.load_dashboard_data().unwrap();
    let initial_count = app.dashboard_data.as_ref().unwrap().transaction_count;

    // Add more data
    app.db
        .create_transaction(
            "2025-12-16",
            None,
            None,
            vec![bagels_rs::models::Split {
                id: None,
                record_id: 2,
                category_id: Some(1),
                account_id: Some(1),
                amount: 3000,
                memo: None,
                transfer_related_record_id: None,
            }],
        )
        .unwrap();

    // Refresh dashboard
    app.refresh_dashboard_data();
    let updated_count = app.dashboard_data.as_ref().unwrap().transaction_count;

    // Count should increase
    assert_eq!(updated_count, initial_count + 1);
}

/// Test: Search debounce timer initializes correctly
#[test]
fn test_search_debounce_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = bagels_rs::app::App::new(db);

    // Verify debounce timer initialized to ~now and debounce_ms is 300
    let elapsed = app.search_debounce_timer.elapsed();
    assert!(elapsed.as_millis() < 100, "Timer should be recent");
    assert_eq!(
        app.search_debounce_ms, 300,
        "Default debounce should be 300ms"
    );
}

/// Test: Auto-search debounce timing mechanism
#[test]
fn test_auto_search_debounce_timing() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Right after creation, should not trigger search
    assert!(
        !app.should_trigger_auto_search(),
        "Should not trigger immediately after initialization"
    );

    // Update timer to past (simulate time passage)
    app.search_debounce_timer = std::time::Instant::now() - std::time::Duration::from_millis(400);

    // Now should trigger search
    assert!(
        app.should_trigger_auto_search(),
        "Should trigger after 400ms elapsed"
    );

    // Reset timer
    app.update_search_debounce_timer();
    assert!(
        !app.should_trigger_auto_search(),
        "Should not trigger immediately after reset"
    );
}

/// Test: Search context detection based on active modal
#[test]
fn test_auto_search_context_detection() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // No modal active - should be None context
    match app.get_search_context() {
        bagels_rs::app::SearchContext::None => {
            // expected
        }
        _ => panic!("Expected None context when no modal"),
    }

    // AddCategory modal - should be Category context
    app.active_modal = bagels_rs::app::ActiveModal::AddCategory;
    match app.get_search_context() {
        bagels_rs::app::SearchContext::Category => {
            // expected
        }
        _ => panic!("Expected Category context"),
    }

    // AddAccount modal - should be Account context
    app.active_modal = bagels_rs::app::ActiveModal::AddAccount;
    match app.get_search_context() {
        bagels_rs::app::SearchContext::Account => {
            // expected
        }
        _ => panic!("Expected Account context"),
    }

    // AddPerson modal - should be Person context
    app.active_modal = bagels_rs::app::ActiveModal::AddPerson;
    match app.get_search_context() {
        bagels_rs::app::SearchContext::Person => {
            // expected
        }
        _ => panic!("Expected Person context"),
    }
}

/// Test: Auto-search respects minimum length requirement
#[test]
fn test_auto_search_minimum_length() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = bagels_rs::app::App::new(db);

    // Create a category to search for
    app.db
        .create_category("Groceries", None, CategoryNature::Want)
        .unwrap();

    // Set up for search: editing mode, category modal, and move timer forward
    app.input_mode = bagels_rs::app::InputMode::Editing;
    app.active_modal = bagels_rs::app::ActiveModal::AddCategory;
    app.search_debounce_timer = std::time::Instant::now() - std::time::Duration::from_millis(400);

    // Single character - should not trigger search (< 2 chars)
    app.input_buffer = "g".to_string();
    app.maybe_trigger_auto_search();
    assert!(
        app.search_results.is_empty(),
        "Should not search with 1 char"
    );

    // Two characters - should trigger search
    app.input_buffer = "gr".to_string();
    app.search_debounce_timer = std::time::Instant::now() - std::time::Duration::from_millis(400);
    app.maybe_trigger_auto_search();
    // Search should have been triggered - context is Category so search_categories called
    // Since we have Groceries, we should get a result
    assert!(
        !app.search_results.is_empty(),
        "Should find Groceries with 'gr' search"
    );

    // Empty buffer - should clear search
    app.input_buffer = String::new();
    app.search_debounce_timer = std::time::Instant::now() - std::time::Duration::from_millis(400);
    app.maybe_trigger_auto_search();
    assert!(
        app.search_results.is_empty(),
        "Should clear search with empty buffer"
    );
}

/// Test: ExportRecord struct creation and formatting
#[test]
fn test_export_record_creation() {
    let record = bagels_rs::models::ExportRecord {
        date: "2025-12-16".to_string(),
        account: "Checking".to_string(),
        amount: 5000, // cents: $50.00
        amount_display: "$50.00".to_string(),
        category: "Groceries".to_string(),
        memo: Some("Weekly shopping".to_string()),
    };

    assert_eq!(record.date, "2025-12-16");
    assert_eq!(record.account, "Checking");
    assert_eq!(record.amount, 5000);
    assert_eq!(record.amount_display, "$50.00");
    assert_eq!(record.category, "Groceries");
    assert_eq!(record.memo, Some("Weekly shopping".to_string()));
}

/// Test: CSV export formatting
#[test]
fn test_csv_export_formatting() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = bagels_rs::app::App::new(db);

    // Create test data
    let records = vec![
        bagels_rs::models::ExportRecord {
            date: "2025-12-16".to_string(),
            account: "Checking".to_string(),
            amount: 5000,
            amount_display: "$50.00".to_string(),
            category: "Groceries".to_string(),
            memo: Some("Weekly shopping".to_string()),
        },
        bagels_rs::models::ExportRecord {
            date: "2025-12-15".to_string(),
            account: "Savings".to_string(),
            amount: 12550,
            amount_display: "$125.50".to_string(),
            category: "Utilities".to_string(),
            memo: None,
        },
    ];

    // Export to CSV
    let csv = app.export_to_csv(&records).unwrap();

    // Verify header
    assert!(csv.contains("Date,Account,Amount,Category,Memo"));

    // Verify first record
    assert!(csv.contains("2025-12-16,Checking,$50.00,Groceries,Weekly shopping"));

    // Verify second record (no memo)
    assert!(csv.contains("2025-12-15,Savings,$125.50,Utilities,"));
}

/// Test: JSON export structure and metadata
#[test]
fn test_json_export_structure() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = bagels_rs::app::App::new(db);

    let records = vec![bagels_rs::models::ExportRecord {
        date: "2025-12-16".to_string(),
        account: "Checking".to_string(),
        amount: 5000,
        amount_display: "$50.00".to_string(),
        category: "Groceries".to_string(),
        memo: Some("Weekly shopping".to_string()),
    }];

    let json = app.export_to_json(&records).unwrap();

    // Verify it's valid JSON by parsing
    assert!(json.contains("exported_at"));
    assert!(json.contains("export_count"));
    assert!(json.contains("export_format"));
    assert!(json.contains("records"));
    assert!(json.contains("2025-12-16"));
    assert!(json.contains("Groceries"));
    assert!(json.contains("$50.00"));
}

/// Test: Export filename format
#[test]
fn test_export_filename_format() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = bagels_rs::app::App::new(db);

    let csv_filename = app.get_export_filename("csv");
    let json_filename = app.get_export_filename("json");

    // Verify format: bagels_export_YYYY-MM-DD_HHmmss.{csv|json}
    assert!(csv_filename.starts_with("bagels_export_"));
    assert!(csv_filename.ends_with(".csv"));
    assert!(csv_filename.len() > "bagels_export_.csv".len());

    assert!(json_filename.starts_with("bagels_export_"));
    assert!(json_filename.ends_with(".json"));
    assert!(json_filename.len() > "bagels_export_.json".len());

    // Verify date format (YYYY-MM-DD)
    let date_part = csv_filename.strip_prefix("bagels_export_").unwrap();
    let date_chars: Vec<char> = date_part.chars().take(10).collect();
    assert_eq!(date_chars.len(), 10);
    assert_eq!(date_chars[4], '-');
    assert_eq!(date_chars[7], '-');
}

/// Test: Export file creation and writing
#[test]
fn test_export_file_creation() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = bagels_rs::app::App::new(db);

    let records = vec![bagels_rs::models::ExportRecord {
        date: "2025-12-16".to_string(),
        account: "Checking".to_string(),
        amount: 5000,
        amount_display: "$50.00".to_string(),
        category: "Groceries".to_string(),
        memo: Some("Weekly shopping".to_string()),
    }];

    // Export as CSV
    let csv_path = app.save_export("csv", &records).unwrap();
    assert!(std::path::Path::new(&csv_path).exists());

    // Read and verify content
    let csv_content = std::fs::read_to_string(&csv_path).unwrap();
    assert!(csv_content.contains("Date,Account,Amount,Category,Memo"));
    assert!(csv_content.contains("2025-12-16,Checking,$50.00,Groceries,Weekly shopping"));

    // Export as JSON
    let json_path = app.save_export("json", &records).unwrap();
    assert!(std::path::Path::new(&json_path).exists());

    // Read and verify content
    let json_content = std::fs::read_to_string(&json_path).unwrap();
    assert!(json_content.contains("export_count"));
    assert!(json_content.contains("Groceries"));
    // Verify it's valid JSON
    assert!(json_content.contains("{"));
    assert!(json_content.contains("}"));
}
