# Phase 3.8: Data Export - Planning Document

## Objective

Implement CSV and JSON export functionality allowing users to export filtered transaction records with associated splits and categories. Exports will be timestamped and saved to user's data directory.

## Current State

**From Phase 3.7 (Search Auto-trigger):**
- Filtering and searching fully implemented
- Recent records displayed in dashboard
- Record retrieval methods in database layer
- 51 tests passing

**Required for Export:**
- Transaction records with splits
- Categories and account information
- Date-based filtering
- Amount filtering capabilities

## Design

### 1. Export Data Structure

**Export-specific models (models.rs):**
```rust
pub struct ExportRecord {
    pub date: String,
    pub account: String,
    pub amount: i64,
    pub amount_display: String,  // formatted as $X.XX
    pub category: String,
    pub memo: Option<String>,
}

pub struct ExportData {
    pub records: Vec<ExportRecord>,
    pub exported_at: String,
    pub export_format: String,
    pub filter_applied: Option<String>,
}
```

### 2. Export Methods (app.rs & db.rs)

**Database layer (db.rs):**
```rust
pub fn get_all_records_with_splits(&self) -> Result<Vec<(Record, Vec<Split>)>>
pub fn get_records_by_date_range(&self, start: &str, end: &str) -> Result<Vec<(Record, Vec<Split>)>>
pub fn flatten_records_for_export(&self, records: Vec<(Record, Vec<Split>)>) -> Vec<ExportRecord>
```

**App layer (app.rs):**
```rust
pub fn export_to_csv(&self, records: &[ExportRecord]) -> Result<String>
pub fn export_to_json(&self, records: &[ExportRecord]) -> Result<String>
pub fn get_export_filename(&self, format: &str) -> String
pub fn save_export(&self, format: &str, records: &[ExportRecord]) -> Result<String>
```

### 3. CSV Format

**Simple tabular format:**
```
Date,Account,Amount,Category,Memo
2025-12-16,$500.00,Checking,Groceries,Weekly shopping
2025-12-16,$45.00,Checking,Dining,Lunch with client
2025-12-15,$125.50,Savings,Utilities,Electric bill
```

**Features:**
- Proper CSV escaping (quotes, commas)
- Amounts formatted as $X.XX for readability
- Categories from split data
- Memo field for notes
- Chronological ordering (newest first)

### 4. JSON Format

**Structured format:**
```json
{
  "exported_at": "2025-12-16T10:30:45Z",
  "export_count": 42,
  "filter": null,
  "records": [
    {
      "date": "2025-12-16",
      "account": "Checking",
      "amount": 50000,
      "amount_display": "$500.00",
      "category": "Groceries",
      "memo": "Weekly shopping"
    }
  ]
}
```

**Features:**
- ISO 8601 timestamp
- Record count
- Filter information
- Structured metadata
- Amounts in cents (for precision) + formatted display

### 5. File Naming

**Pattern:** `bagels_export_YYYY-MM-DD_HHmmss.{csv|json}`

**Examples:**
- `bagels_export_2025-12-16_103045.csv`
- `bagels_export_2025-12-16_103045.json`

**Location:** User's data directory (same as bagels.db)

### 6. Export Triggers (main.rs)

**Keyboard shortcuts:**
- `e` in Normal mode → Export modal (select format)
- `e` in Insights/Manager tabs → Export filtered view
- Modal options:
  - `c` → Export as CSV
  - `j` → Export as JSON
  - `esc` → Cancel

## Implementation Plan

### Phase 3.8.1: Export Models ✓ TDD
1. Write test: `test_export_record_struct`
2. Add `ExportRecord` and `ExportData` structs to models.rs
3. Add helper to flatten record+splits to export format

### Phase 3.8.2: CSV Export ✓ TDD
1. Write test: `test_csv_export_formatting`
2. Implement `export_to_csv()` method
3. Handle escaping, amounts, categories
4. Test with sample data

### Phase 3.8.3: JSON Export ✓ TDD
1. Write test: `test_json_export_structure`
2. Implement `export_to_json()` method
3. Add metadata (timestamp, count, filter)
4. Test with sample data

### Phase 3.8.4: File Operations ✓ TDD
1. Write test: `test_export_file_creation`
2. Implement `get_export_filename()` method
3. Implement `save_export()` method
4. Verify file written to correct location

### Phase 3.8.5: UI Integration ✓ TDD
1. Write test: `test_export_modal_renders`
2. Add `ActiveModal::Export` variant
3. Add export modal UI in ui.rs
4. Add keyboard handler in main.rs
5. Display success/error messages

## Code Changes Summary

### models.rs
**Add:**
```rust
pub struct ExportRecord { ... }
pub struct ExportData { ... }
```
~30 lines

### db.rs
**Add methods:**
```rust
pub fn flatten_records_for_export(&self, records: Vec<(Record, Vec<Split>)>) -> Vec<ExportRecord>
pub fn get_all_records_with_splits(&self) -> Result<Vec<(Record, Vec<Split>)>>
```
~40 lines

### app.rs
**Add fields:**
```rust
pub export_format: Option<String>,
pub export_status: Option<String>,
```

**Add methods:**
```rust
pub fn export_to_csv(&self, records: &[ExportRecord]) -> Result<String>
pub fn export_to_json(&self, records: &[ExportRecord]) -> Result<String>
pub fn get_export_filename(&self, format: &str) -> String
pub fn save_export(&self, format: &str) -> Result<String>
pub fn toggle_export_modal(&mut self)
pub fn handle_export_selection(&mut self, format: &str)
```
~150 lines

### ui.rs
**Add function:**
```rust
pub fn render_export_modal(...)
```
~80 lines

### main.rs
**Add:**
- `KeyCode::Char('e')` handler
- Export modal handling
~20 lines

### tests/integration_tests.rs
**Add tests:**
- test_export_record_creation
- test_csv_export_formatting
- test_csv_export_escaping
- test_json_export_structure
- test_export_file_creation
- test_export_filename_format
- test_export_with_timestamps
~150 lines

## Test Plan

### New Tests (7 total)

1. `test_export_record_creation`
   - Verify ExportRecord struct creation
   - Test amount formatting ($X.XX)

2. `test_csv_export_formatting`
   - Verify CSV header row
   - Test basic row formatting
   - Verify proper column order

3. `test_csv_export_escaping`
   - Test comma escaping in quotes
   - Test quote escaping in fields
   - Test newline handling

4. `test_json_export_structure`
   - Verify JSON metadata (timestamp, count)
   - Test record array serialization
   - Verify amount fields (both formats)

5. `test_export_file_creation`
   - Verify file created in data directory
   - Test timestamp in filename
   - Verify content matches export data

6. `test_export_filename_format`
   - Verify format: `bagels_export_YYYY-MM-DD_HHmmss.{csv|json}`
   - Test both CSV and JSON variants

7. `test_export_with_timestamps`
   - Verify exported_at field in JSON
   - Test timezone handling

## Expected Behavior

### User Flow

**Export All Records:**
```
1. User presses 'e' in normal mode
2. Export modal appears with format options
3. User presses 'c' for CSV or 'j' for JSON
4. File saved: bagels_export_2025-12-16_143022.csv
5. Success message: "Exported 42 records to bagels.db/bagels_export_2025-12-16_143022.csv"
6. Modal closes
```

**Export Filtered Records (future enhancement):**
```
1. User applies filter in Insights tab (e.g., categories=Food,Dining)
2. User presses 'e' in Insights tab
3. Export modal shows "Export 15 filtered records?"
4. User selects format
5. File saved with records matching filter
```

## Performance Considerations

- **Memory:** Loads all records into memory for export (~1MB per 1000 records)
- **Disk I/O:** Single write operation per export (~milliseconds)
- **CSV/JSON serialization:** <100ms for typical datasets
- **No blocking:** Export happens in UI thread (acceptable for local app)

## Dependencies

**New crates (Cargo.toml):**
- `serde_json` - Already available? Check
- `csv` - For proper CSV handling (optional, can use manual)
- `chrono` - Already in use for timestamps

**No breaking changes to existing code.**

## Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| File write fails | Return Result, display error in UI |
| Export file overwrite | Timestamps make collisions unlikely |
| Large dataset export | User can filter first (future phase) |
| CSV special chars | Proper escaping/quoting |
| JSON serialization | Use serde, test edge cases |

## Success Criteria

✅ All 51 existing tests still pass (100%)
✅ 7 new tests for export functionality (100% passing)
✅ CSV export works with proper formatting
✅ JSON export includes all metadata
✅ Files saved to correct location with proper names
✅ Export modal integrated with keyboard ('e' key)
✅ Success/error messages displayed
✅ No performance degradation
✅ Code formatted with rustfmt
✅ Linted with clippy (no new warnings)

## Next Phases

### Phase 3.9: Data Import
- Import from CSV files
- Validation during import
- Duplicate detection
- Bulk record creation

### Phase 4: Advanced Features
- Multi-currency support
- Recurring transactions
- Budget automation
- Advanced reporting

## References

- **STATUS.md** - Overall project status
- **PHASE_3_7_SUMMARY.md** - Previous phase completion
- **DATABASE.md** - Schema reference
- **src/db.rs** - Current database methods
- **src/models.rs** - Data structures
