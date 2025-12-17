# Phase 3.10: Import UI Integration

## Executive Summary

Integrate data import functionality with the UI, allowing users to:
- Open files and import transaction data
- Choose between CSV and JSON formats
- Preview and confirm duplicate handling
- See real-time import progress
- Handle import errors gracefully

**Phase:** 3.10 (UI Integration)
**Status:** In Progress  
**Target:** All import operations user-accessible via modal dialogs
**Tests Target:** 15-20 new tests

---

## Scope

### Features to Implement

1. **Import Modal**
   - File selection input
   - Format detection (CSV vs JSON)
   - File validation before parsing
   - Cancel and Submit buttons

2. **Import Preview**
   - Show number of records to import
   - List detected duplicates
   - Allow skip duplicates toggle
   - Show import summary

3. **Progress Indication**
   - Progress bar during import
   - Current record count display
   - Cancel operation support
   - Elapsed time tracking

4. **Result Display**
   - Success count
   - Skipped count
   - Error list with details
   - Dismissible success notification

5. **Integration Points**
   - Manager tab menu (Import option)
   - Keyboard shortcut (e.g., 'i' for import)
   - Modal navigation
   - Error handling consistency

---

## Implementation Plan

### 1. UI Models (models.rs)

Add state management structures:

```rust
pub struct ImportState {
    pub file_path: String,
    pub format: ImportFormat,
    pub records_to_import: Vec<ImportRecord>,
    pub duplicate_indices: Vec<usize>,
    pub skip_duplicates: bool,
    pub is_importing: bool,
    pub import_progress: usize,
    pub last_import_result: Option<ImportResult>,
    pub import_error: Option<String>,
}

pub enum ImportFormat {
    CSV,
    JSON,
}

pub enum ImportModal {
    SelectFile,
    Preview,
    Importing,
    Result,
}
```

### 2. App State (app.rs)

Add import fields to App struct:

```rust
pub struct App {
    // ... existing fields ...
    import_state: Option<ImportState>,
    import_modal: Option<ImportModal>,
}
```

Add methods:

```rust
// Navigation
pub fn open_import_modal(&mut self) { }
pub fn close_import_modal(&mut self) { }
pub fn next_import_modal(&mut self) { }

// File handling
pub fn set_import_file(&mut self, path: String) { }
pub fn detect_import_format(&self, path: &str) -> ImportFormat { }

// Preview
pub fn load_import_preview(&mut self) -> Result<(), String> { }
pub fn toggle_skip_duplicates(&mut self) { }

// Execution
pub fn execute_import(&mut self) -> Result<(), String> { }
pub fn cancel_import(&mut self) { }

// Result display
pub fn is_import_success(&self) -> bool { }
pub fn dismiss_import_result(&mut self) { }
```

### 3. UI Rendering (ui.rs)

Add rendering components:

```rust
// In render_manager_tab():
fn render_import_modal(&self, frame: &mut Frame) { }

// Modal steps:
fn render_file_selection(&self, frame: &mut Frame) { }
fn render_import_preview(&self, frame: &mut Frame) { }
fn render_import_progress(&self, frame: &mut Frame) { }
fn render_import_result(&self, frame: &mut Frame) { }
```

### 4. Event Handling (main.rs / app.rs)

Handle user input:

```rust
// Keyboard shortcuts
'i' => app.open_import_modal()

// Modal navigation
Enter => advance_modal()
Esc => close_modal()
Tab => toggle_skip_duplicates()
```

---

## Testing Strategy

### Unit Tests

1. **State Management** (3 tests)
   - `test_import_state_initialization`
   - `test_import_format_detection`
   - `test_import_modal_transitions`

2. **File Handling** (3 tests)
   - `test_open_import_modal`
   - `test_set_import_file_path`
   - `test_detect_csv_vs_json_format`

3. **Preview Loading** (3 tests)
   - `test_load_import_preview_csv`
   - `test_load_import_preview_json`
   - `test_duplicate_detection_in_preview`

4. **Import Execution** (3 tests)
   - `test_execute_import_success`
   - `test_execute_import_with_skip_duplicates`
   - `test_execute_import_with_errors`

5. **Result Display** (2 tests)
   - `test_import_result_summary_generation`
   - `test_dismiss_import_result`

6. **UI Rendering** (3 tests)
   - `test_render_file_selection_modal`
   - `test_render_import_preview_modal`
   - `test_render_import_result_modal`

### Integration Tests

1. Full import workflow (file → preview → import → result)
2. Error handling and recovery
3. Keyboard navigation
4. Cancel at various stages

---

## Design Decisions

| Decision | Rationale |
|----------|-----------|
| Modal-based UI | Fits existing UI pattern, non-disruptive |
| Step-wise wizard | Guides user through process, prevents errors |
| Preview before import | Users can review before committing |
| Skip duplicates toggle | Flexible duplicate handling |
| Progress bar | Feedback for long imports |
| Error collection | Show all issues, not just first |

---

## File Structure

```
src/
  ├── app.rs           (ImportState, import methods)
  ├── models.rs        (ImportState, ImportFormat, ImportModal enums)
  ├── ui.rs            (Rendering functions)
  └── main.rs          (Event loop integration)

tests/
  └── import_ui_tests.rs  (15-20 new tests)
```

---

## Success Criteria

- ✅ File selection modal works
- ✅ Format auto-detection works
- ✅ Preview shows correct record counts
- ✅ Duplicate detection visible in preview
- ✅ Import executes without blocking UI
- ✅ Progress indication updates
- ✅ Results displayed correctly
- ✅ Errors handled gracefully
- ✅ All 15+ tests passing
- ✅ Keyboard navigation works
- ✅ No functionality regression

---

## Next Steps (Phase 3.11)

1. **Advanced Import Options**
   - Auto-create missing accounts
   - Auto-create missing categories
   - Amount format auto-detection
   - Date format auto-detection

2. **Import Rules Engine**
   - User-defined mapping rules
   - Auto-categorization rules
   - Duplicate detection refinement
   - Fuzzy matching for transactions

3. **Batch Operations**
   - Import multiple files
   - Scheduled imports
   - Import templates

---

## Estimated Time

- Implementation: 3-4 hours
- Testing: 1-2 hours
- Documentation: 0.5 hours
- **Total: 4-6.5 hours**

---

## Related Documentation

- PHASE_3_9_IMPLEMENTATION.md - Import backend
- PHASE_3_8_SUMMARY.md - Export UI pattern
- STATUS.md - Project overview
