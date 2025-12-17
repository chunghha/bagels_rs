use bagels_rs::app::App;
use bagels_rs::db::Database;
use tempfile::TempDir;

/// Test: App initializes with default insights sub-tab
#[test]
fn test_app_insights_subtab_initialization() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = App::new(db);

    // Verify insights sub-tab defaults to Spending
    match app.insights_sub_tab {
        bagels_rs::app::InsightsSubTab::Spending => {
            // Expected
        }
        _ => panic!("Expected InsightsSubTab::Spending"),
    }
}

/// Test: App can navigate between insights sub-tabs
#[test]
fn test_app_next_insights_sub_tab() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let mut app = App::new(db);

    // Start at Spending
    match app.insights_sub_tab {
        bagels_rs::app::InsightsSubTab::Spending => {}
        _ => panic!("Expected Spending"),
    }

    // Move to Trends
    app.next_insights_sub_tab();
    match app.insights_sub_tab {
        bagels_rs::app::InsightsSubTab::Trends => {}
        _ => panic!("Expected Trends"),
    }

    // Move to Budgets
    app.next_insights_sub_tab();
    match app.insights_sub_tab {
        bagels_rs::app::InsightsSubTab::Budgets => {}
        _ => panic!("Expected Budgets"),
    }

    // Cycle back to Spending
    app.next_insights_sub_tab();
    match app.insights_sub_tab {
        bagels_rs::app::InsightsSubTab::Spending => {}
        _ => panic!("Expected Spending"),
    }
}

/// Test: App can refresh spending insights data
#[test]
fn test_app_refresh_spending_data() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test data
    let account_id = db.create_account("Checking", "checking").unwrap();
    let cat1_id = db.create_category("Food", None).unwrap();
    let person_id = db.create_person("Grocery Store").unwrap();

    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 2500, // $25.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };

    let _ = db.create_transaction("2025-12-01", Some(person_id), None, vec![split]);

    let mut app = App::new(db);

    // Initially empty
    assert_eq!(app.spending_data.len(), 0);

    // Refresh for December 2025
    app.refresh_spending_data("2025-12");

    // Should have one category with spending
    assert_eq!(app.spending_data.len(), 1);
    assert_eq!(app.spending_data[0].total_amount, 2500);
    assert_eq!(app.spending_data[0].category_name, Some("Food".to_string()));
}

/// Test: App spending data defaults to current month
#[test]
fn test_app_spending_data_uses_current_month_default() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let app = App::new(db);

    // Should have a selected_month field initialized
    assert!(!app.selected_month.is_empty());

    // Should be in YYYY-MM format
    let parts: Vec<&str> = app.selected_month.split('-').collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].len(), 4); // YYYY
    assert_eq!(parts[1].len(), 2); // MM
}

/// Test: Spending data formats correctly for display
#[test]
fn test_spending_data_display_formatting() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test data
    let account_id = db.create_account("Checking", "checking").unwrap();
    let cat1_id = db.create_category("Food", None).unwrap();
    let person_id = db.create_person("Grocery Store").unwrap();

    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 2500, // $25.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };

    let _ = db.create_transaction("2025-12-01", Some(person_id), None, vec![split]);

    let mut app = App::new(db);
    app.refresh_spending_data("2025-12");

    // Verify data is correctly loaded
    assert_eq!(app.spending_data.len(), 1);

    let spending = &app.spending_data[0];
    // Should store absolute value in cents
    assert_eq!(spending.total_amount, 2500);
    // Category name should be present
    assert_eq!(spending.category_name, Some("Food".to_string()));
    // Category ID should be set
    assert_eq!(spending.category_id, Some(cat1_id));

    // Verify percentage calculation would work
    let total: i64 = app.spending_data.iter().map(|s| s.total_amount).sum();
    assert_eq!(total, 2500);
    let pct = (spending.total_amount as f64 / total as f64) * 100.0;
    assert!(pct > 99.0 && pct <= 100.0); // Should be ~100%
}
