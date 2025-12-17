# Phase 3.10 Part 3: Event Integration & Keyboard Shortcuts - Planning

## Overview

Final phase of import UI integration. Wire up keyboard events and input handling to connect the UI with the state management system.

**Estimated Duration:** 2-3 hours  
**Target:** Full keyboard navigation and file import workflow  
**Expected Test Count:** 8-12 new tests  

---

## Scope

### 1. Keyboard Shortcuts (main.rs / event handling)

**Open Import Modal:**
- Bind 'i' key to `app.open_import_modal()`
- Available from Manager tab
- Shows file selection step

**Modal Navigation:**
- Enter key → `app.next_import_modal()` (advance step)
- Esc key → `app.cancel_import()` (close modal)
- Tab key → `app.toggle_skip_duplicates()` (when in Preview step)

### 2. File Input Handling (app.rs / event handling)

**File Selection Step:**
- User types file path into `input_buffer`
- Enter key:
  - Calls `app.set_import_file(input_buffer)`
  - Clears input buffer
  - Calls `app.load_import_preview()` (new method)
  - Advances to Preview step

**Load Import Preview:**
```rust
pub fn load_import_preview(&mut self) -> Result<(), String> {
    if let Some(ref mut state) = self.import_state {
        // Read file from state.file_path
        let content = std::fs::read_to_string(&state.file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Parse based on format
        match state.format {
            ImportFormat::CSV => {
                state.records_to_import = self.parse_csv_import(&content)?;
            }
            ImportFormat::JSON => {
                state.records_to_import = self.parse_json_import(&content)?;
            }
        }

        // Detect duplicates
        state.duplicate_indices = self.find_duplicate_transactions(&state.records_to_import)?;
        
        Ok(())
    } else {
        Err("Import modal not open".to_string())
    }
}
```

### 3. Import Execution (app.rs)

**Execute Import:**
- Called when user hits Enter at Preview step
- Sets `is_importing = true`
- Advances to Importing step
- Calls `app.execute_import()` (new method)

**Execute Import Method:**
```rust
pub fn execute_import(&mut self) -> Result<(), String> {
    if let Some(ref mut state) = self.import_state {
        state.is_importing = true;

        let records = if state.skip_duplicates {
            // Filter out duplicates
            let dup_set: std::collections::HashSet<_> = 
                state.duplicate_indices.iter().cloned().collect();
            state.records_to_import.iter()
                .enumerate()
                .filter(|(i, _)| !dup_set.contains(i))
                .map(|(_, r)| r.clone())
                .collect()
        } else {
            state.records_to_import.clone()
        };

        // Bulk import
        let result = self.bulk_import_transactions(&records)?;
        
        state.last_import_result = Some(result);
        state.is_importing = false;
        state.import_modal_step = ImportModalStep::Result;
        
        Ok(())
    } else {
        Err("Import modal not open".to_string())
    }
}
```

### 4. Result Handling

**Result Display Step:**
- User sees success/error summary
- Enter or Esc key:
  - Calls `app.dismiss_import_result()`
  - Resets modal to SelectFile step
  - Clears input buffer

---

## Implementation Steps

### Step 1: Add Preview Loading (app.rs)
- `load_import_preview()` method
- File reading and parsing
- Duplicate detection

### Step 2: Add Import Execution (app.rs)
- `execute_import()` method
- Filter duplicates if needed
- Call bulk_import_transactions()
- Update state with result

### Step 3: Event Handling (main.rs / event loop)
- Detect 'i' key → open import modal
- Detect Enter key → context-aware action
- Detect Esc key → cancel/close
- Detect Tab key → toggle skip_duplicates

### Step 4: Input Buffer Management (app.rs)
- Clear input after file selection
- Capture file path from input_buffer

### Step 5: Testing
- Test keyboard shortcut detection
- Test file path parsing
- Test import preview loading
- Test import execution
- Test modal navigation with keyboard

---

## Test Plan

### Event Integration Tests (5-6 tests)
1. `test_open_import_modal_with_i_key` - 'i' key opens modal
2. `test_advance_modal_with_enter_key` - Enter advances step
3. `test_cancel_import_with_esc_key` - Esc closes modal
4. `test_toggle_skip_duplicates_with_tab_key` - Tab toggles
5. `test_input_buffer_used_for_file_path` - File path from input

### File Loading Tests (3-4 tests)
1. `test_load_import_preview_csv` - Load CSV and parse
2. `test_load_import_preview_json` - Load JSON and parse
3. `test_load_import_preview_file_not_found` - Error handling
4. `test_load_import_preview_invalid_format` - Error handling

### Import Execution Tests (3-4 tests)
1. `test_execute_import_all_records` - Import all when skip=false
2. `test_execute_import_skip_duplicates` - Skip when skip=true
3. `test_execute_import_sets_result` - Result is set after import
4. `test_execute_import_advances_to_result_step` - Modal advances

### End-to-End Tests (1-2 tests)
1. `test_full_import_workflow` - SelectFile → Preview → Import → Result
2. `test_import_workflow_with_error` - Error path

---

## Code Changes Summary

### Modified Files

**src/app.rs** (~150 lines)
- `load_import_preview()` - Load and parse file
- `execute_import()` - Execute import operation
- Event handlers (in handle_input or main loop)

**src/main.rs** (~50 lines)
- Add 'i' key handler → `app.open_import_modal()`
- Add Enter key context handler
- Add Esc key handler → `app.cancel_import()`
- Add Tab key handler → toggle in preview
- Update input buffer clearing

**tests/import_event_tests.rs** (NEW, ~300 lines)
- 8-12 comprehensive tests

### New Methods
- `load_import_preview(&mut self) -> Result<(), String>`
- `execute_import(&mut self) -> Result<(), String>`

---

## Success Criteria

- ✅ 'i' key opens import modal
- ✅ Enter key advances through steps
- ✅ Esc key cancels/closes modal
- ✅ Tab key toggles skip_duplicates in preview
- ✅ File path loaded from input buffer
- ✅ CSV files parsed and loaded
- ✅ JSON files parsed and loaded
- ✅ Import executes and creates transactions
- ✅ Results displayed (success/error)
- ✅ Full workflow functional (file → preview → import → results)
- ✅ All 8-12 new tests passing
- ✅ Total test count 159-163
- ✅ No regressions
- ✅ Code formatted and linted

---

## Integration Points

### Database (db.rs)
- `create_transaction()` - Used in bulk_import_transactions
- `get_accounts()` - Used in duplicate detection
- `get_recent_records()` - Used in duplicate detection

### App (app.rs)
- `bulk_import_transactions()` - Already implemented in Phase 3.9
- `find_duplicate_transactions()` - Already implemented
- Input buffer management
- Event dispatch

### UI (ui.rs)
- Import modals already rendering
- Receives state from app
- No changes needed

### Models (models.rs)
- ImportState - Already has all needed fields
- ImportModalStep - Already defined
- No changes needed

---

## Notes for Implementation

1. **File Reading:** Use `std::fs::read_to_string()` with error handling
2. **Duplicate Filtering:** Use HashSet for O(1) lookups
3. **Progress Tracking:** Simulate or implement real progress updates
4. **Error Handling:** Collect all errors and display in result modal
5. **Input Buffer:** Clear after successful file selection

---

## Timeline Estimate

| Task | Duration |
|------|----------|
| Preview loading method | 20 min |
| Import execution method | 20 min |
| Event handlers (main.rs) | 20 min |
| Input buffer handling | 10 min |
| Tests (8-12) | 30 min |
| Format & lint | 10 min |
| **Total** | **110 min (1.8 hours)** |

---

## Related Documentation

- PHASE_3_10_IMPORT_UI.md - Original plan
- PHASE_3_10_IMPLEMENTATION.md - Part 1
- PHASE_3_10_PART2_IMPLEMENTATION.md - Part 2
- PHASE_3_9_IMPLEMENTATION.md - Backend implementation
- STATUS.md - Project status
