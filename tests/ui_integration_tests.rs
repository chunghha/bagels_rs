use bagels_rs::app::App;
use bagels_rs::db::Database;
use bagels_rs::models::CategoryNature;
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
    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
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
    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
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

/// Test: App can refresh trend data for all months
#[test]
fn test_app_refresh_trend_data() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test data across multiple months
    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Grocery Store").unwrap();

    // November transaction
    let split_nov = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 1500, // $15.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-11-15", Some(person_id), None, vec![split_nov]);

    // December transactions
    let split_dec1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 2500, // $25.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-12-01", Some(person_id), None, vec![split_dec1]);

    let split_dec2 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 3000, // $30.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-12-15", Some(person_id), None, vec![split_dec2]);

    let mut app = App::new(db);

    // Initially empty
    assert_eq!(app.trend_data.len(), 0);

    // Refresh trends
    app.refresh_trend_data();

    // Should have trend data for months with transactions
    assert!(!app.trend_data.is_empty(), "Trend data should be populated");

    // Should have entries sorted chronologically
    if app.trend_data.len() >= 2 {
        // Verify data is present and reasonable
        assert!(app.trend_data[0].total_spending > 0);
        assert!(app.trend_data[0].transaction_count > 0);
    }
}

/// Test: Trend data shows correct transaction counts
#[test]
fn test_trend_data_transaction_counts() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Store").unwrap();

    // Create 3 transactions in December
    for day in [1, 10, 20] {
        let split = bagels_rs::models::Split {
            id: None,
            record_id: 0,
            category_id: Some(cat1_id),
            account_id: Some(account_id),
            amount: 1000,
            memo: None,
            transfer_related_record_id: None,
        };
        let date = format!("2025-12-{:02}", day);
        let _ = db.create_transaction(&date, Some(person_id), None, vec![split]);
    }

    let mut app = App::new(db);
    app.refresh_trend_data();

    // Find December data
    let dec_trend = app.trend_data.iter().find(|t| t.period.contains("2025-12"));

    assert!(
        dec_trend.is_some(),
        "Should have trend data for December 2025"
    );

    let trend = dec_trend.unwrap();
    assert_eq!(
        trend.transaction_count, 3,
        "December should have 3 transactions"
    );
    assert_eq!(
        trend.total_spending, 3000,
        "December spending should be $30.00"
    );
}

/// Test: Trend data displays correctly with statistics
#[test]
fn test_trend_data_statistics() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Store").unwrap();

    // Create transactions in 3 months with increasing amounts
    let months_amounts = vec![
        ("2025-10-15", 1000), // October: $10
        ("2025-11-15", 2000), // November: $20
        ("2025-12-15", 3000), // December: $30
    ];

    for (date, amount) in months_amounts {
        let split = bagels_rs::models::Split {
            id: None,
            record_id: 0,
            category_id: Some(cat1_id),
            account_id: Some(account_id),
            amount,
            memo: None,
            transfer_related_record_id: None,
        };
        let _ = db.create_transaction(date, Some(person_id), None, vec![split]);
    }

    let mut app = App::new(db);
    app.refresh_trend_data();

    // Verify we have 3 months of data
    assert_eq!(app.trend_data.len(), 3, "Should have 3 months of data");

    // Verify total spending
    let total: i64 = app.trend_data.iter().map(|t| t.total_spending).sum();
    assert_eq!(total, 6000, "Total spending should be $60");

    // Verify average calculation works
    let avg = total / app.trend_data.len() as i64;
    assert_eq!(avg, 2000, "Average should be $20");

    // Note: data is returned in DESC order (newest first), so verify amounts decrease
    let dec_amount = app.trend_data[0].total_spending; // December: $30
    let nov_amount = app.trend_data[1].total_spending; // November: $20
    let oct_amount = app.trend_data[2].total_spending; // October: $10
    assert_eq!(dec_amount, 3000, "December should be $30");
    assert_eq!(nov_amount, 2000, "November should be $20");
    assert_eq!(oct_amount, 1000, "October should be $10");
}

/// Test: App can refresh budget comparison data
#[test]
fn test_app_refresh_budget_data() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test data
    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Store").unwrap();

    // Create budget for Food category: $100/month
    let budget_id = db
        .create_budget("Food Budget", Some(cat1_id), 10000, "monthly")
        .unwrap();

    // Create spending: $50 in December
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 5000, // $50.00
        memo: Some("Groceries".to_string()),
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-12-15", Some(person_id), None, vec![split]);

    let mut app = App::new(db);

    // Initially empty
    assert_eq!(app.budget_comparisons.len(), 0);

    // Refresh budget data for December
    app.refresh_budget_data("2025-12");

    // Should have budget comparison data
    assert_eq!(app.budget_comparisons.len(), 1);

    let comparison = &app.budget_comparisons[0];
    assert_eq!(comparison.budget_id, budget_id);
    assert_eq!(comparison.budget_name, "Food Budget");
    assert_eq!(comparison.budget_limit, 10000); // $100.00
    assert_eq!(comparison.actual_spending, 5000); // $50.00
}

/// Test: Budget comparison calculates percentage correctly
#[test]
fn test_budget_comparison_percentage() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Store").unwrap();

    // Create budget: $100/month
    let _budget_id = db
        .create_budget("Food Budget", Some(cat1_id), 10000, "monthly")
        .unwrap();

    // Create spending: $75 in December (75% of budget)
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 7500, // $75.00
        memo: None,
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-12-15", Some(person_id), None, vec![split]);

    let mut app = App::new(db);
    app.refresh_budget_data("2025-12");

    assert_eq!(app.budget_comparisons.len(), 1);

    let comparison = &app.budget_comparisons[0];
    // Verify calculation: actual_spending / budget_limit = 7500 / 10000 = 75%
    let percentage = (comparison.actual_spending as f64 / comparison.budget_limit as f64) * 100.0;
    assert!(percentage > 74.0 && percentage < 76.0, "Should be ~75%");

    // Verify still under budget
    assert!(comparison.actual_spending < comparison.budget_limit);
}

/// Test: Budget comparison detects overspending
#[test]
fn test_budget_comparison_overspending() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let mut db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    let account_id = db.create_account("Checking", "checking", 0).unwrap();
    let cat1_id = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let person_id = db.create_person("Store").unwrap();

    // Create budget: $100/month
    let _budget_id = db
        .create_budget("Food Budget", Some(cat1_id), 10000, "monthly")
        .unwrap();

    // Create spending: $120 in December (120% of budget - over!)
    let split = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: Some(cat1_id),
        account_id: Some(account_id),
        amount: 12000, // $120.00
        memo: None,
        transfer_related_record_id: None,
    };
    let _ = db.create_transaction("2025-12-15", Some(person_id), None, vec![split]);

    let mut app = App::new(db);
    app.refresh_budget_data("2025-12");

    assert_eq!(app.budget_comparisons.len(), 1);

    let comparison = &app.budget_comparisons[0];
    // Verify overspending detected
    assert!(comparison.actual_spending > comparison.budget_limit);

    let percentage = (comparison.actual_spending as f64 / comparison.budget_limit as f64) * 100.0;
    assert!(percentage > 119.0 && percentage < 121.0, "Should be ~120%");
}

/// Test: App can search categories
#[test]
fn test_app_search_categories() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test categories
    let _ = db
        .create_category("Food & Groceries", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Utilities", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Food Court", None, CategoryNature::Want)
        .unwrap();

    let app = App::new(db);

    // Search for "food" (case-insensitive)
    if let Ok(results) = app.db.search_categories("food", 10) {
        // Should find "Food & Groceries" and "Food Court"
        assert_eq!(results.len(), 2, "Should find 2 categories matching 'food'");
        assert!(results.iter().any(|c| c.name == "Food & Groceries"));
        assert!(results.iter().any(|c| c.name == "Food Court"));
        assert!(!results.iter().any(|c| c.name == "Utilities"));
    } else {
        panic!("Search should succeed");
    }
}

/// Test: App can search accounts
#[test]
fn test_app_search_accounts() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test accounts
    let _acc1_id = db
        .create_account("Checking Account", "checking", 0)
        .unwrap();
    let _acc2_id = db.create_account("Savings Account", "savings", 0).unwrap();
    let _acc3_id = db.create_account("Credit Card", "credit", 0).unwrap();

    let app = App::new(db);

    // Search for "account"
    if let Ok(results) = app.db.search_accounts("account", 10) {
        // Should find "Checking Account" and "Savings Account"
        assert_eq!(
            results.len(),
            2,
            "Should find 2 accounts matching 'account'"
        );
        assert!(results.iter().any(|a| a.name == "Checking Account"));
        assert!(results.iter().any(|a| a.name == "Savings Account"));
        assert!(!results.iter().any(|a| a.name == "Credit Card"));
    } else {
        panic!("Search should succeed");
    }
}

/// Test: App can search people
#[test]
fn test_app_search_people() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test people
    let _p1_id = db.create_person("Alice Johnson").unwrap();
    let _p2_id = db.create_person("Bob Johnson").unwrap();
    let _p3_id = db.create_person("Charlie Brown").unwrap();

    let app = App::new(db);

    // Search for "johnson"
    if let Ok(results) = app.db.search_people("johnson", 10) {
        // Should find "Alice Johnson" and "Bob Johnson"
        assert_eq!(results.len(), 2, "Should find 2 people matching 'johnson'");
        assert!(results.iter().any(|p| p.name == "Alice Johnson"));
        assert!(results.iter().any(|p| p.name == "Bob Johnson"));
        assert!(!results.iter().any(|p| p.name == "Charlie Brown"));
    } else {
        panic!("Search should succeed");
    }
}

/// Test: App respects search limit
#[test]
fn test_app_search_respects_limit() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create 5 categories with similar names
    for i in 1..=5 {
        let _ = db
            .create_category(&format!("Category {}", i), None, CategoryNature::Want)
            .unwrap();
    }

    let app = App::new(db);

    // Search with limit of 2
    if let Ok(results) = app.db.search_categories("category", 2) {
        assert_eq!(results.len(), 2, "Should respect limit of 2");
    } else {
        panic!("Search should succeed");
    }

    // Search with limit of 10 (should get all 5)
    if let Ok(results) = app.db.search_categories("category", 10) {
        assert_eq!(results.len(), 5, "Should return all 5 when limit > results");
    } else {
        panic!("Search should succeed");
    }
}

/// Test: App can perform category search and update state
#[test]
fn test_app_perform_category_search() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    // db is unused here directly other than for setup
    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test categories
    let _ = db
        .create_category("Food & Groceries", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Utilities", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Food Court", None, CategoryNature::Want)
        .unwrap();

    let mut app = App::new(db);

    // Initially no search results
    assert_eq!(app.search_results.len(), 0);

    // Perform search
    app.search_categories("food");

    // Should have 2 results
    assert_eq!(app.search_results.len(), 2);

    // Verify results are categories
    for result in &app.search_results {
        match result {
            bagels_rs::app::SearchResult::Category(cat) => {
                assert!(cat.name.contains("Food"));
            }
            _ => panic!("Expected Category search result"),
        }
    }
}

/// Test: App can perform account search and update state
#[test]
fn test_app_perform_account_search() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    // db is unused here directly other than for setup
    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test accounts
    let _ = db
        .create_account("Checking Account", "checking", 0)
        .unwrap();
    let _ = db.create_account("Savings Account", "savings", 0).unwrap();
    let _ = db.create_account("Credit Card", "credit", 0).unwrap();

    let mut app = App::new(db);

    // Perform search
    app.search_accounts("account");

    // Should have 2 results
    assert_eq!(app.search_results.len(), 2);

    // Verify results are accounts
    for result in &app.search_results {
        match result {
            bagels_rs::app::SearchResult::Account(acc) => {
                assert!(acc.name.contains("Account"));
            }
            _ => panic!("Expected Account search result"),
        }
    }
}

/// Test: App can clear search results
#[test]
fn test_app_clear_search_results() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create test categories
    let _ = db
        .create_category("Food", None, CategoryNature::Want)
        .unwrap();
    let _ = db
        .create_category("Transport", None, CategoryNature::Want)
        .unwrap();

    let mut app = App::new(db);

    // Perform search
    app.search_categories("food");
    assert_eq!(app.search_results.len(), 1);

    // Clear search
    app.clear_search();
    assert_eq!(app.search_results.len(), 0);
}
