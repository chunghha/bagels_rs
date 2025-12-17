use bagels_rs::app::App;
use bagels_rs::db::Database;
use bagels_rs::models::{
    Account, Category, ImportFormat, ImportModalStep, ImportState, Record, Split,
};

#[test]
fn test_import_state_initialization() {
    let state = ImportState::new();
    assert_eq!(state.file_path, "");
    assert_eq!(state.format, ImportFormat::Csv);
    assert_eq!(state.records_to_import.len(), 0);
    assert_eq!(state.duplicate_indices.len(), 0);
    assert!(!state.skip_duplicates);
    assert!(!state.is_importing);
    assert_eq!(state.import_progress, 0);
    assert!(state.last_import_result.is_none());
    assert!(state.import_error.is_none());
}

#[test]
fn test_import_state_reset() {
    let mut state = ImportState::new();
    state.file_path = "test.csv".to_string();
    state.skip_duplicates = true;
    state.import_progress = 10;

    state.reset();

    assert_eq!(state.file_path, "");
    assert_eq!(state.format, ImportFormat::Csv);
    assert!(!state.skip_duplicates);
    assert_eq!(state.import_progress, 0);
}

#[test]
fn test_import_state_total_records_without_duplicates() {
    let mut state = ImportState::new();
    state.records_to_import.resize(10, Default::default());
    state.duplicate_indices = vec![2, 5, 8];
    state.skip_duplicates = false;

    assert_eq!(state.total_records_to_import(), 10);
}

#[test]
fn test_import_state_total_records_with_duplicates() {
    let mut state = ImportState::new();
    state.records_to_import.resize(10, Default::default());
    state.duplicate_indices = vec![2, 5, 8];
    state.skip_duplicates = true;

    assert_eq!(state.total_records_to_import(), 7);
}

#[test]
fn test_import_state_counts() {
    let mut state = ImportState::new();
    state.records_to_import.resize(10, Default::default());
    state.duplicate_indices = vec![2, 5, 8];

    assert_eq!(state.non_duplicate_count(), 7);
    assert_eq!(state.duplicate_count(), 3);
}

#[test]
fn test_open_import_modal() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();

    assert!(app.import_state.is_some());
    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);
}

#[test]
fn test_close_import_modal() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    assert!(app.import_state.is_some());

    app.close_import_modal();

    assert!(app.import_state.is_none());
    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);
}

#[test]
fn test_set_import_file_csv() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("test.csv".to_string());

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.file_path, "test.csv");
    assert_eq!(state.format, ImportFormat::Csv);
}

#[test]
fn test_set_import_file_json() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("export.json".to_string());

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.file_path, "export.json");
    assert_eq!(state.format, ImportFormat::Json);
}

#[test]
fn test_detect_import_format_csv() {
    let db = Database::new(":memory:").unwrap();
    let app = App::new(db);

    assert_eq!(app.detect_import_format("test.csv"), ImportFormat::Csv);
    assert_eq!(app.detect_import_format("data.CSV"), ImportFormat::Csv);
}

#[test]
fn test_detect_import_format_json() {
    let db = Database::new(":memory:").unwrap();
    let app = App::new(db);

    assert_eq!(app.detect_import_format("export.json"), ImportFormat::Json);
    assert_eq!(app.detect_import_format("data.JSON"), ImportFormat::Json);
}

#[test]
fn test_next_import_modal_selectfile_to_preview() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);

    app.next_import_modal();

    assert_eq!(app.import_modal_step, ImportModalStep::Preview);
}

#[test]
fn test_next_import_modal_preview_to_importing() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Preview;

    app.next_import_modal();

    assert_eq!(app.import_modal_step, ImportModalStep::Importing);
}

#[test]
fn test_toggle_skip_duplicates() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    assert!(!app.import_state.as_ref().unwrap().skip_duplicates);

    app.toggle_skip_duplicates();
    assert!(app.import_state.as_ref().unwrap().skip_duplicates);

    app.toggle_skip_duplicates();
    assert!(!app.import_state.as_ref().unwrap().skip_duplicates);
}

#[test]
fn test_is_import_success_true() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    let result = bagels_rs::models::ImportResult {
        imported_count: 10,
        skipped_count: 0,
        errors: vec![],
    };
    app.import_state.as_mut().unwrap().last_import_result = Some(result);

    assert!(app.is_import_success());
}

#[test]
fn test_is_import_success_with_errors() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    let result = bagels_rs::models::ImportResult {
        imported_count: 9,
        skipped_count: 1,
        errors: vec![bagels_rs::models::ImportError {
            row: 5,
            reason: "Invalid date".to_string(),
        }],
    };
    app.import_state.as_mut().unwrap().last_import_result = Some(result);

    assert!(!app.is_import_success());
}

#[test]
fn test_dismiss_import_result() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    let result = bagels_rs::models::ImportResult {
        imported_count: 5,
        skipped_count: 0,
        errors: vec![],
    };
    app.import_state.as_mut().unwrap().last_import_result = Some(result);

    app.dismiss_import_result();

    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);
}

#[test]
fn test_cancel_import_closes_modal() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    assert!(app.import_state.is_some());

    app.cancel_import();

    assert!(app.import_state.is_none());
}
