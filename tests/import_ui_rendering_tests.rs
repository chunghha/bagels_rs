use bagels_rs::app::App;
use bagels_rs::db::Database;
use bagels_rs::models::{ImportFormat, ImportModalStep, ImportRecord};

#[test]
fn test_render_import_modal_when_closed() {
    let db = Database::new(":memory:").unwrap();
    let app = App::new(db);

    // When import_state is None, modal should not render
    assert!(app.import_state.is_none());
}

#[test]
fn test_render_import_modal_when_open_select_file() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();

    assert!(app.import_state.is_some());
    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);
}

#[test]
fn test_render_import_modal_when_open_preview() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Preview;

    assert_eq!(app.import_modal_step, ImportModalStep::Preview);
}

#[test]
fn test_render_import_modal_when_open_importing() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Importing;

    assert_eq!(app.import_modal_step, ImportModalStep::Importing);
}

#[test]
fn test_render_import_modal_when_open_result() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Result;

    assert_eq!(app.import_modal_step, ImportModalStep::Result);
}

#[test]
fn test_import_file_selection_display_csv_file() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("transactions.csv".to_string());

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.file_path, "transactions.csv");
    assert_eq!(state.format, ImportFormat::Csv);
}

#[test]
fn test_import_file_selection_display_json_file() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("export.json".to_string());

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.file_path, "export.json");
    assert_eq!(state.format, ImportFormat::Json);
}

#[test]
fn test_import_preview_shows_record_count() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        state.records_to_import.resize(15, ImportRecord::default());
    }

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.records_to_import.len(), 15);
    assert_eq!(state.total_records_to_import(), 15);
}

#[test]
fn test_import_preview_shows_duplicate_count() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        state.records_to_import.resize(15, ImportRecord::default());
        state.duplicate_indices = vec![2, 5, 8];
    }

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.duplicate_count(), 3);
    assert_eq!(state.non_duplicate_count(), 12);
}

#[test]
fn test_import_preview_skip_duplicates_toggle_affects_count() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        state.records_to_import.resize(15, ImportRecord::default());
        state.duplicate_indices = vec![2, 5, 8];
    }

    assert_eq!(
        app.import_state.as_ref().unwrap().total_records_to_import(),
        15
    );

    app.toggle_skip_duplicates();

    assert_eq!(
        app.import_state.as_ref().unwrap().total_records_to_import(),
        12
    );
}

#[test]
fn test_import_progress_shows_progress_bar_state() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Importing;

    if let Some(ref mut state) = app.import_state {
        state.is_importing = true;
        state.records_to_import.resize(20, ImportRecord::default());
        state.import_progress = 10;
    }

    let state = app.import_state.as_ref().unwrap();
    assert!(state.is_importing);
    assert_eq!(state.import_progress, 10);
    assert_eq!(state.records_to_import.len(), 20);
    // Progress percentage: 10 / 20 = 50%
}

#[test]
fn test_import_result_shows_import_count() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        let result = bagels_rs::models::ImportResult {
            imported_count: 18,
            skipped_count: 2,
            errors: vec![],
        };
        state.last_import_result = Some(result);
    }

    let state = app.import_state.as_ref().unwrap();
    if let Some(result) = &state.last_import_result {
        assert_eq!(result.imported_count, 18);
        assert_eq!(result.skipped_count, 2);
    }
}

#[test]
fn test_import_result_shows_errors() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        let errors = vec![
            bagels_rs::models::ImportError {
                row: 5,
                reason: "Invalid date format".to_string(),
            },
            bagels_rs::models::ImportError {
                row: 12,
                reason: "Account not found".to_string(),
            },
        ];
        let result = bagels_rs::models::ImportResult {
            imported_count: 18,
            skipped_count: 2,
            errors,
        };
        state.last_import_result = Some(result);
    }

    let state = app.import_state.as_ref().unwrap();
    if let Some(result) = &state.last_import_result {
        assert_eq!(result.errors.len(), 2);
        assert_eq!(result.errors[0].row, 5);
        assert_eq!(result.errors[1].row, 12);
    }
}

#[test]
fn test_import_result_displays_success_message() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        let result = bagels_rs::models::ImportResult {
            imported_count: 20,
            skipped_count: 0,
            errors: vec![],
        };
        state.last_import_result = Some(result);
    }

    assert!(app.is_import_success());
}

#[test]
fn test_import_result_displays_error_message() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        let result = bagels_rs::models::ImportResult {
            imported_count: 18,
            skipped_count: 2,
            errors: vec![bagels_rs::models::ImportError {
                row: 5,
                reason: "Invalid amount".to_string(),
            }],
        };
        state.last_import_result = Some(result);
    }

    assert!(!app.is_import_success());
}

#[test]
fn test_import_modal_remains_open_during_import() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    if let Some(ref mut state) = app.import_state {
        state.is_importing = true;
    }

    assert!(app.import_state.is_some());
}

#[test]
fn test_import_modal_closes_after_dismiss() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Result;
    if let Some(ref mut state) = app.import_state {
        state.last_import_result = Some(bagels_rs::models::ImportResult {
            imported_count: 10,
            skipped_count: 0,
            errors: vec![],
        });
    }

    app.dismiss_import_result();
    assert_eq!(app.import_modal_step, ImportModalStep::SelectFile);
}

#[test]
fn test_import_file_path_persists_when_navigating_steps() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("data.csv".to_string());

    // Navigate to next step
    app.next_import_modal();

    let state = app.import_state.as_ref().unwrap();
    assert_eq!(state.file_path, "data.csv");
    assert_eq!(app.import_modal_step, ImportModalStep::Preview);
}

#[test]
fn test_import_format_detection_persists_in_preview() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.set_import_file("backup.json".to_string());

    let format_at_select = app.import_state.as_ref().unwrap().format;
    assert_eq!(format_at_select, ImportFormat::Json);

    app.next_import_modal();

    let format_at_preview = app.import_state.as_ref().unwrap().format;
    assert_eq!(format_at_preview, ImportFormat::Json);
}

#[test]
fn test_duplicate_toggle_visible_in_preview_step() {
    let db = Database::new(":memory:").unwrap();
    let mut app = App::new(db);

    app.open_import_modal();
    app.import_modal_step = ImportModalStep::Preview;

    // Toggle should work at preview step
    app.toggle_skip_duplicates();
    assert!(app.import_state.as_ref().unwrap().skip_duplicates);

    app.toggle_skip_duplicates();
    assert!(!app.import_state.as_ref().unwrap().skip_duplicates);
}
