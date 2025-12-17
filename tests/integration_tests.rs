use bagels_rs::db::Database;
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
    let id = db.create_account("Checking", "checking").unwrap();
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
    let parent_id = db.create_category("Food", None).unwrap();
    assert!(parent_id > 0);

    // Create child category
    let child_id = db.create_category("Groceries", Some(parent_id)).unwrap();
    assert!(child_id > 0);

    // Retrieve all
    let categories = db.get_categories().unwrap();
    assert_eq!(categories.len(), 2);

    let parent = categories.iter().find(|c| c.id == Some(parent_id)).unwrap();
    assert_eq!(parent.parent_id, None);

    let child = categories.iter().find(|c| c.id == Some(child_id)).unwrap();
    assert_eq!(child.parent_id, Some(parent_id));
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
    let account_id = db.create_account("Checking", "checking").unwrap();
    let category_id = db.create_category("Food", None).unwrap();
    let person_id = db.create_person("Alice").unwrap();

    // Create record with split
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0, // Will be set by create_transaction
        category_id: Some(category_id),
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

    let category_id = db.create_category("Food", None).unwrap();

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

    let id = db.create_account("Savings", "savings").unwrap();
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

    let id = db.create_account("Old Name", "checking").unwrap();
    db.update_account(id, "New Name", false).unwrap();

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

    let account_id = db.create_account("Checking", "checking").unwrap();
    let category_id = db.create_category("Food", None).unwrap();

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

    let account_id = db.create_account("Checking", "checking").unwrap();
    let food_id = db.create_category("Food", None).unwrap();
    let transport_id = db.create_category("Transport", None).unwrap();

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
        .get_spending_by_category("2025-01-01", "2025-01-31")
        .unwrap();
    assert_eq!(spending.len(), 2);

    // Food should be first (highest spending)
    assert_eq!(spending[0].0, "Food");
    assert_eq!(spending[0].1, 2500);

    assert_eq!(spending[1].0, "Transport");
    assert_eq!(spending[1].1, 1000);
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

    let cat_id = db.create_category("Food", None).unwrap();
    let acc_id = db.create_account("Cash", "checking").unwrap();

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

    let cat_id = db.create_category("Expenses", None).unwrap();
    let acc_id = db.create_account("Card", "credit_card").unwrap();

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
