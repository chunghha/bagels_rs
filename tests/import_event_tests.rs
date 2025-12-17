use bagels_rs::app::App;
use bagels_rs::db::Database;
use bagels_rs::models::CategoryNature;
use std::fs;
use tempfile::TempDir;

fn setup_test_db() -> (Database, TempDir) {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");
    let db = Database::new(&db_path).unwrap();
    db.init().unwrap();

    // Create some test accounts for import
    db.create_account("Checking", "checking", 0).unwrap();
    db.create_account("Credit Card", "credit_card", 0).unwrap();

    // Create test categories
    db.create_category("Groceries", None, CategoryNature::Want)
        .unwrap();
    db.create_category("Utilities", None, CategoryNature::Want)
        .unwrap();

    (db, temp_dir)
}

fn create_test_csv_file(dir: &TempDir, filename: &str, content: &str) -> String {
    let path = dir.path().join(filename);
    fs::write(&path, content).unwrap();
    path.to_string_lossy().to_string()
}

fn create_test_json_file(dir: &TempDir, filename: &str, content: &str) -> String {
    let path = dir.path().join(filename);
    fs::write(&path, content).unwrap();
    path.to_string_lossy().to_string()
}

// ========================================================================
// LOAD IMPORT PREVIEW TESTS
// ========================================================================

#[test]
fn test_load_import_preview_csv() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Create test CSV file
    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Weekly shopping
2025-12-14,Credit Card,50.50,Utilities,Electric bill"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    // Open import modal and set file
    app.open_import_modal();
    app.set_import_file(file_path);

    // Load preview
    let result = app.load_import_preview();

    assert!(result.is_ok(), "load_import_preview should succeed");
    assert_eq!(
        app.import_state.as_ref().unwrap().records_to_import.len(),
        2
    );
}

#[test]
fn test_load_import_preview_json() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Create test JSON file
    let json_content = r#"{
  "exported_at": "2025-12-16T10:00:00Z",
  "export_count": 2,
  "export_format": "json",
  "filter_applied": null,
  "records": [
    {
      "date": "2025-12-15",
      "account": "Checking",
      "amount": 10000,
      "amount_display": "$100.00",
      "category": "Groceries",
      "memo": "Weekly shopping"
    },
    {
      "date": "2025-12-14",
      "account": "Credit Card",
      "amount": 5050,
      "amount_display": "$50.50",
      "category": "Utilities",
      "memo": "Electric bill"
    }
  ]
}"#;

    let file_path = create_test_json_file(&temp_dir, "test.json", json_content);

    // Open import modal and set file
    app.open_import_modal();
    app.set_import_file(file_path);

    // Load preview
    let result = app.load_import_preview();

    assert!(result.is_ok(), "load_import_preview should succeed");
    assert_eq!(
        app.import_state.as_ref().unwrap().records_to_import.len(),
        2
    );
}

#[test]
fn test_load_import_preview_file_not_found() {
    let (db, _temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Open import modal with non-existent file
    app.open_import_modal();
    app.set_import_file("/nonexistent/path/file.csv".to_string());

    // Load preview should fail
    let result = app.load_import_preview();

    assert!(
        result.is_err(),
        "load_import_preview should fail for non-existent file"
    );
}

#[test]
fn test_load_import_preview_invalid_csv_format() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Create invalid CSV (missing required column)
    let csv_content = r#"Name,Value
Test,100"#;

    let file_path = create_test_csv_file(&temp_dir, "invalid.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path);

    let result = app.load_import_preview();

    assert!(
        result.is_err(),
        "load_import_preview should fail for invalid CSV"
    );
}

#[test]
fn test_load_import_preview_detects_duplicates() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Create and import a transaction first
    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Shopping"#;
    let file_path = create_test_csv_file(&temp_dir, "first.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path.clone());
    app.load_import_preview().ok();
    app.execute_import().ok();
    app.close_import_modal();

    // Now try to import the same transaction
    app.open_import_modal();
    app.set_import_file(file_path);
    let result = app.load_import_preview();

    assert!(result.is_ok());
    assert!(
        !app.import_state
            .as_ref()
            .unwrap()
            .duplicate_indices
            .is_empty()
    );
}

#[test]
fn test_load_import_preview_sets_modal_step_to_preview() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount
2025-12-15,Checking,100.00"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path);

    // Initially on SelectFile step
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::SelectFile
    );

    // Load preview (but don't advance step yet)
    let _result = app.load_import_preview();

    // Step should still be SelectFile (advancing is separate)
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::SelectFile
    );
}

// ========================================================================
// EXECUTE IMPORT TESTS
// ========================================================================

#[test]
fn test_execute_import_all_records() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Shopping
2025-12-14,Credit Card,50.50,Utilities,Bill"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    // Setup import
    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();

    // Ensure skip_duplicates is false to import all
    if let Some(ref mut state) = app.import_state {
        state.skip_duplicates = false;
    }

    // Execute import
    let result = app.execute_import();

    assert!(result.is_ok(), "execute_import should succeed");
    assert!(
        app.import_state
            .as_ref()
            .unwrap()
            .last_import_result
            .is_some(),
        "should set import result"
    );

    let import_result = app
        .import_state
        .as_ref()
        .unwrap()
        .last_import_result
        .as_ref()
        .unwrap();
    assert_eq!(import_result.imported_count, 2);
}

#[test]
fn test_execute_import_skip_duplicates() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Import once
    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Shopping"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path.clone());
    app.load_import_preview().unwrap();
    app.execute_import().unwrap();
    app.close_import_modal();

    // Import again with skip_duplicates enabled
    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();

    if let Some(ref mut state) = app.import_state {
        state.skip_duplicates = true;
    }

    let result = app.execute_import();
    assert!(result.is_ok());

    // Should skip the duplicate
    let import_result = app
        .import_state
        .as_ref()
        .unwrap()
        .last_import_result
        .as_ref()
        .unwrap();
    assert_eq!(import_result.imported_count, 0);
}

#[test]
fn test_execute_import_sets_result_step() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount
2025-12-15,Checking,100.00"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();
    app.next_import_modal(); // Move to Preview step
    app.next_import_modal(); // Move to Importing step

    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::Importing
    );

    app.execute_import().unwrap();

    // After execution, should be on Result step
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::Result
    );
}

#[test]
fn test_execute_import_no_modal() {
    let (db, _temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Try to execute import without opening modal
    let result = app.execute_import();

    assert!(
        result.is_err(),
        "execute_import should fail without open modal"
    );
}

#[test]
fn test_execute_import_creates_transactions() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Shopping
2025-12-14,Credit Card,50.50,Utilities,Bill"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();
    app.execute_import().unwrap();

    // Reload data and verify transactions were created
    app.load_data();
    assert!(
        !app.recent_records.is_empty(),
        "should have created transactions"
    );
}

// ========================================================================
// INPUT BUFFER MANAGEMENT TESTS
// ========================================================================

#[test]
fn test_import_input_buffer_used_for_file_path() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount
2025-12-15,Checking,100.00"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    // Simulate user typing file path into input_buffer
    app.open_import_modal();
    app.input_buffer = file_path.clone();

    // Application would call set_import_file with input_buffer content
    app.set_import_file(app.input_buffer.clone());

    // Verify file path was set
    assert_eq!(app.import_state.as_ref().unwrap().file_path, file_path);
}

#[test]
fn test_import_input_buffer_cleared_after_file_selection() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount
2025-12-15,Checking,100.00"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.input_buffer = file_path;
    app.set_import_file(app.input_buffer.clone());

    // Simulate clearing input buffer after selection
    app.input_buffer.clear();

    assert_eq!(app.input_buffer, "");
}

// ========================================================================
// END-TO-END WORKFLOW TESTS
// ========================================================================

#[test]
fn test_full_import_workflow_selectfile_to_result() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,Checking,100.00,Groceries,Shopping
2025-12-14,Credit Card,50.50,Utilities,Bill"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    // Step 1: Open import modal (SelectFile step)
    assert_eq!(app.import_state, None);
    app.open_import_modal();
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::SelectFile
    );

    // Step 2: Set file and load preview
    app.set_import_file(file_path);
    let preview_result = app.load_import_preview();
    assert!(preview_result.is_ok());

    // Step 3: Advance to Preview step
    app.next_import_modal();
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::Preview
    );

    // Step 4: Toggle skip duplicates (optional)
    app.toggle_skip_duplicates();

    // Step 5: Advance to Importing step
    app.next_import_modal();
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::Importing
    );

    // Step 6: Execute import
    let exec_result = app.execute_import();
    assert!(exec_result.is_ok());

    // Step 7: Should be on Result step
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::Result
    );

    // Step 8: Dismiss result
    app.dismiss_import_result();
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::SelectFile
    );
}

#[test]
fn test_import_workflow_with_error() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    // Create CSV with invalid account name
    let csv_content = r#"Date,Account,Amount,Category,Memo
2025-12-15,InvalidAccount,100.00,Groceries,Shopping"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();
    app.next_import_modal();
    app.next_import_modal();

    app.execute_import().unwrap();

    // Check result for errors
    let import_result = app
        .import_state
        .as_ref()
        .unwrap()
        .last_import_result
        .as_ref()
        .unwrap();
    assert!(
        !import_result.errors.is_empty(),
        "should have recorded errors"
    );
    assert!(
        !app.is_import_success(),
        "should detect import as unsuccessful"
    );
}

#[test]
fn test_import_cancel_resets_state() {
    let (db, temp_dir) = setup_test_db();
    let mut app = App::new(db);
    app.load_data();

    let csv_content = r#"Date,Account,Amount
2025-12-15,Checking,100.00"#;

    let file_path = create_test_csv_file(&temp_dir, "test.csv", csv_content);

    // Start import
    app.open_import_modal();
    app.set_import_file(file_path);
    app.load_import_preview().unwrap();

    // Verify import state exists
    assert!(app.import_state.is_some());

    // Cancel import
    app.cancel_import();

    // Verify modal is closed
    assert!(app.import_state.is_none());
    assert_eq!(
        app.import_modal_step,
        bagels_rs::models::ImportModalStep::SelectFile
    );
}
