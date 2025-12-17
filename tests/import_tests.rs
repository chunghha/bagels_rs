use bagels_rs::app::App;
use bagels_rs::db::Database;
use bagels_rs::models::CategoryNature;
use bagels_rs::models::ImportRecord;

/// Helper to create test app with temp database
fn create_test_app() -> App {
    let db = Database::new(":memory:").expect("Failed to create test database");
    db.init().expect("Failed to initialize database");
    App::new(db)
}

// ============================================================================
// CSV HEADER DETECTION TESTS
// ============================================================================

#[test]
fn test_csv_headers_detect_basic() {
    let app = create_test_app();
    let header_line = "Date,Account,Amount,Category,Memo";

    let result = app.parse_csv_headers(header_line);
    assert!(result.is_ok());

    let headers = result.unwrap();
    assert_eq!(headers.date_col, 0);
    assert_eq!(headers.account_col, 1);
    assert_eq!(headers.amount_col, 2);
    assert_eq!(headers.category_col, Some(3));
    assert_eq!(headers.memo_col, Some(4));
}

#[test]
fn test_csv_headers_minimal() {
    let app = create_test_app();
    let header_line = "Date,Account,Amount";

    let result = app.parse_csv_headers(header_line);
    assert!(result.is_ok());

    let headers = result.unwrap();
    assert_eq!(headers.date_col, 0);
    assert_eq!(headers.account_col, 1);
    assert_eq!(headers.amount_col, 2);
    assert_eq!(headers.category_col, None);
    assert_eq!(headers.memo_col, None);
}

#[test]
fn test_csv_headers_reordered() {
    let app = create_test_app();
    let header_line = "Amount,Date,Category,Account,Memo";

    let result = app.parse_csv_headers(header_line);
    assert!(result.is_ok());

    let headers = result.unwrap();
    assert_eq!(headers.date_col, 1);
    assert_eq!(headers.account_col, 3);
    assert_eq!(headers.amount_col, 0);
    assert_eq!(headers.category_col, Some(2));
    assert_eq!(headers.memo_col, Some(4));
}

#[test]
fn test_csv_headers_missing_required() {
    let app = create_test_app();
    let header_line = "Date,Category,Amount"; // Missing Account

    let result = app.parse_csv_headers(header_line);
    assert!(result.is_err());
}

// ============================================================================
// AMOUNT CONVERSION TESTS
// ============================================================================

#[test]
fn test_convert_amount_dollars_cents() {
    let app = create_test_app();

    assert_eq!(app.convert_csv_amount("$5200.00").unwrap(), 520000);
    assert_eq!(app.convert_csv_amount("$1500.00").unwrap(), 150000);
    assert_eq!(app.convert_csv_amount("$127.43").unwrap(), 12743);
}

#[test]
fn test_convert_amount_no_dollar() {
    let app = create_test_app();

    assert_eq!(app.convert_csv_amount("5200.00").unwrap(), 520000);
    assert_eq!(app.convert_csv_amount("1500").unwrap(), 150000);
}

#[test]
fn test_convert_amount_with_thousands() {
    let app = create_test_app();

    assert_eq!(app.convert_csv_amount("$1,234.56").unwrap(), 123456);
    assert_eq!(app.convert_csv_amount("$5,200.00").unwrap(), 520000);
}

#[test]
fn test_convert_amount_invalid() {
    let app = create_test_app();

    assert!(app.convert_csv_amount("invalid").is_err());
    assert!(app.convert_csv_amount("").is_err());
    assert!(app.convert_csv_amount("$abc.de").is_err());
}

// ============================================================================
// DATE VALIDATION TESTS
// ============================================================================

#[test]
fn test_validate_date_valid() {
    let app = create_test_app();

    assert!(app.validate_csv_date("2025-01-15").is_ok());
    assert!(app.validate_csv_date("2025-12-31").is_ok());
    assert!(app.validate_csv_date("2000-01-01").is_ok());
}

#[test]
fn test_validate_date_invalid_format() {
    let app = create_test_app();

    assert!(app.validate_csv_date("01/15/2025").is_err());
    assert!(app.validate_csv_date("2025-1-15").is_err());
    assert!(app.validate_csv_date("15-01-2025").is_err());
}

#[test]
fn test_validate_date_invalid_calendar() {
    let app = create_test_app();

    assert!(app.validate_csv_date("2025-13-01").is_err()); // Invalid month
    assert!(app.validate_csv_date("2025-02-30").is_err()); // Invalid day
    assert!(app.validate_csv_date("2025-04-31").is_err()); // April has 30 days
}

// ============================================================================
// CSV PARSING TESTS
// ============================================================================

#[test]
fn test_parse_csv_valid() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount,Category,Memo
2025-01-15,Checking,$5200.00,Salary,Monthly salary
2025-01-16,Checking,$1500.00,Rent,January rent";

    let result = app.parse_csv_import(csv_content);
    assert!(result.is_ok());

    let records = result.unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].date, "2025-01-15");
    assert_eq!(records[0].account_name, "Checking");
    assert_eq!(records[0].amount, 520000);
    assert_eq!(records[0].category_name, Some("Salary".to_string()));
    assert_eq!(records[0].memo, Some("Monthly salary".to_string()));
}

#[test]
fn test_parse_csv_minimal() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount
2025-01-15,Checking,$5200.00
2025-01-16,Checking,$1500.00";

    let result = app.parse_csv_import(csv_content);
    assert!(result.is_ok());

    let records = result.unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].category_name, None);
    assert_eq!(records[0].memo, None);
}

#[test]
fn test_parse_csv_with_quoted_fields() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount,Category,Memo
2025-01-15,\"Checking Account\",\"$5,200.00\",\"Salary\",\"Monthly, recurring\"";

    let result = app.parse_csv_import(csv_content);
    assert!(result.is_ok());

    let records = result.unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].account_name, "Checking Account");
}

#[test]
fn test_parse_csv_invalid_date() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount,Category,Memo
01/15/2025,Checking,$5200.00,Salary,Monthly salary";

    let result = app.parse_csv_import(csv_content);
    // Should handle error gracefully
    assert!(result.is_err() || result.unwrap().is_empty());
}

#[test]
fn test_parse_csv_invalid_amount() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount,Category,Memo
2025-01-15,Checking,invalid,Salary,Monthly salary";

    let result = app.parse_csv_import(csv_content);
    // Should handle error gracefully
    assert!(result.is_err() || result.unwrap().is_empty());
}

#[test]
fn test_parse_csv_empty_file() {
    let app = create_test_app();
    let csv_content = "";

    let result = app.parse_csv_import(csv_content);
    assert!(result.is_err());
}

#[test]
fn test_parse_csv_header_only() {
    let app = create_test_app();
    let csv_content = "Date,Account,Amount,Category,Memo";

    let result = app.parse_csv_import(csv_content);
    assert!(result.is_ok());

    let records = result.unwrap();
    assert_eq!(records.len(), 0);
}

// ============================================================================
// JSON PARSING TESTS
// ============================================================================

#[test]
fn test_parse_json_valid() {
    let app = create_test_app();
    let json_content = r#"{
        "exported_at": "2025-12-16T14:30:45Z",
        "export_count": 2,
        "export_format": "json",
        "filter_applied": null,
        "records": [
            {
                "date": "2025-01-15",
                "account": "Checking",
                "amount": 520000,
                "amount_display": "$5200.00",
                "category": "Salary",
                "memo": "Monthly salary"
            },
            {
                "date": "2025-01-16",
                "account": "Checking",
                "amount": 150000,
                "amount_display": "$1500.00",
                "category": "Rent",
                "memo": null
            }
        ]
    }"#;

    let result = app.parse_json_import(json_content);
    assert!(result.is_ok());

    let records = result.unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].date, "2025-01-15");
    assert_eq!(records[0].account_name, "Checking");
    assert_eq!(records[0].amount, 520000);
    assert_eq!(records[0].category_name, Some("Salary".to_string()));
    assert_eq!(records[1].memo, None);
}

#[test]
fn test_parse_json_invalid() {
    let app = create_test_app();
    let json_content = "{ invalid json }";

    let result = app.parse_json_import(json_content);
    assert!(result.is_err());
}

// ============================================================================
// IMPORT RECORD VALIDATION TESTS
// ============================================================================

#[test]
fn test_validate_import_record_valid() {
    let app = create_test_app();
    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: Some("Salary".to_string()),
        memo: Some("Monthly salary".to_string()),
        source: "csv".to_string(),
    }];

    let result = app.validate_import_records(&records);
    assert!(result.is_ok());
}

#[test]
fn test_validate_import_record_negative_amount() {
    let app = create_test_app();
    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: -520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let result = app.validate_import_records(&records);
    assert!(result.is_err());
}

#[test]
fn test_validate_import_record_invalid_date() {
    let app = create_test_app();
    let records = vec![ImportRecord {
        date: "invalid".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let result = app.validate_import_records(&records);
    assert!(result.is_err());
}

// ============================================================================
// DUPLICATE DETECTION TESTS
// ============================================================================

#[test]
fn test_find_duplicate_exact_match() {
    let mut app = create_test_app();

    // Create account
    let account_id = app
        .db_mut()
        .create_account("Checking", "checking", 0)
        .unwrap();

    // Create initial record
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: None,
        account_id: Some(account_id),
        amount: 520000,
        memo: Some("Salary".to_string()),
        transfer_related_record_id: None,
    };

    app.db_mut()
        .create_transaction("2025-01-15", None, None, vec![split1])
        .unwrap();

    // Try to find duplicate with same date/amount/account
    let duplicate_records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let duplicates = app.find_duplicate_transactions(&duplicate_records).unwrap();
    assert_eq!(duplicates.len(), 1);
    assert_eq!(duplicates[0], 0);
}

#[test]
fn test_find_duplicate_no_match() {
    let app = create_test_app();

    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let duplicates = app.find_duplicate_transactions(&records).unwrap();
    assert_eq!(duplicates.len(), 0);
}

#[test]
fn test_find_duplicate_different_account() {
    let mut app = create_test_app();

    // Create two accounts
    let account1 = app
        .db_mut()
        .create_account("Checking", "checking", 0)
        .unwrap();
    let _account2 = app
        .db_mut()
        .create_account("Savings", "savings", 0)
        .unwrap();

    // Create record in first account
    let split1 = bagels_rs::models::Split {
        id: None,
        record_id: 0,
        category_id: None,
        account_id: Some(account1),
        amount: 520000,
        memo: None,
        transfer_related_record_id: None,
    };

    app.db_mut()
        .create_transaction("2025-01-15", None, None, vec![split1])
        .unwrap();

    // Try to find duplicate in second account (should not match)
    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Savings".to_string(),
        amount: 520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let duplicates = app.find_duplicate_transactions(&records).unwrap();
    assert_eq!(duplicates.len(), 0);
}

// ============================================================================
// BULK IMPORT TESTS
// ============================================================================

#[test]
fn test_bulk_import_single_record() {
    let mut app = create_test_app();

    // Create account first
    app.db_mut()
        .create_account("Checking", "checking", 0)
        .unwrap();

    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: None,
        memo: Some("Monthly salary".to_string()),
        source: "csv".to_string(),
    }];

    let result = app.bulk_import_transactions(&records, false);
    assert!(result.is_ok());

    let import_result = result.unwrap();
    assert_eq!(import_result.imported_count, 1);
    assert_eq!(import_result.skipped_count, 0);
    assert_eq!(import_result.errors.len(), 0);
}

#[test]
fn test_bulk_import_multiple_records() {
    let mut app = create_test_app();

    // Create accounts
    app.db_mut()
        .create_account("Checking", "checking", 0)
        .unwrap();

    let records = vec![
        ImportRecord {
            date: "2025-01-15".to_string(),
            account_name: "Checking".to_string(),
            amount: 520000,
            category_name: None,
            memo: None,
            source: "csv".to_string(),
        },
        ImportRecord {
            date: "2025-01-16".to_string(),
            account_name: "Checking".to_string(),
            amount: 150000,
            category_name: None,
            memo: None,
            source: "csv".to_string(),
        },
    ];

    let result = app.bulk_import_transactions(&records, false);
    assert!(result.is_ok());

    let import_result = result.unwrap();
    assert_eq!(import_result.imported_count, 2);
    assert_eq!(import_result.skipped_count, 0);
}

#[test]
fn test_bulk_import_account_not_found() {
    let mut app = create_test_app();

    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "NonExistent".to_string(),
        amount: 520000,
        category_name: None,
        memo: None,
        source: "csv".to_string(),
    }];

    let result = app.bulk_import_transactions(&records, false);
    // Should handle error gracefully
    assert!(result.is_err() || result.unwrap().imported_count == 0);
}

#[test]
fn test_bulk_import_with_category() {
    let mut app = create_test_app();

    // Create account and category
    app.db_mut()
        .create_account("Checking", "checking", 0)
        .unwrap();
    app.db_mut()
        .create_category("Salary", None, CategoryNature::Income)
        .unwrap();

    let records = vec![ImportRecord {
        date: "2025-01-15".to_string(),
        account_name: "Checking".to_string(),
        amount: 520000,
        category_name: Some("Salary".to_string()),
        memo: Some("Monthly salary".to_string()),
        source: "csv".to_string(),
    }];

    let result = app.bulk_import_transactions(&records, false);
    assert!(result.is_ok());

    let import_result = result.unwrap();
    assert_eq!(import_result.imported_count, 1);
}
