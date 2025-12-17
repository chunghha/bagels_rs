# Phase 3.9: Data Import - Planning Document

## Executive Summary

Implement CSV and JSON import functionality to allow users to bulk load financial data. This phase complements Phase 3.8 (Data Export) by enabling the reverse operation: reading exported files or third-party data sources into the application.

**Status:** READY FOR IMPLEMENTATION  
**Estimated Effort:** 8-10 hours  
**Test Coverage Target:** 50+ new tests  
**Complexity:** Medium

---

## Objectives

1. ✅ Parse CSV files with automatic column detection
2. ✅ Parse JSON files matching export format
3. ✅ Validate imported data for correctness
4. ✅ Detect and handle duplicate transactions
5. ✅ Support bulk transaction insertion
6. ✅ Provide import progress and error reporting
7. ✅ Integrate with existing UI (import modal, keyboard shortcuts)

---

## Data Import Formats

### CSV Import

**Expected Format:**
```csv
Date,Account,Amount,Category,Memo
2025-01-15,Checking,$5200.00,Salary,Monthly salary
2025-01-16,Checking,$1500.00,Rent,January rent
2025-01-17,Brex Card,$127.43,Groceries,Weekly shopping
```

**Column Mapping:**
| CSV Column | Data Model | Required | Notes |
|------------|------------|----------|-------|
| Date | Record.date | Yes | ISO 8601 (YYYY-MM-DD) |
| Account | Account lookup | Yes | Must match existing account name |
| Amount | Split.amount | Yes | Currency format ($X.XX) → cents |
| Category | Category lookup | No | Optional, defaults to Uncategorized |
| Memo | Split.memo | No | Optional split description |

**CSV Parsing Features:**
- Header row detection (auto-detect columns)
- Flexible column ordering
- Amount format conversion ($1,234.56 → 123456 cents)
- Date format validation (YYYY-MM-DD)
- Empty field handling
- Quote handling (standard CSV escaping)

### JSON Import

**Expected Format (matches Phase 3.8 export):**
```json
{
  "exported_at": "2025-12-16T14:30:45.123456789-08:00",
  "export_count": 3,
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
    }
  ]
}
```

**Features:**
- Direct deserialization with serde_json
- Preserves full metadata
- Amount in cents (no conversion needed)
- Type-safe parsing

---

## Implementation Plan

### Phase 3.9.1: CSV Import Parser

**New Methods to Add (app.rs):**

```rust
pub fn parse_csv_import(csv_content: &str) -> Result<Vec<ImportRecord>, String>
pub fn parse_csv_headers(header_line: &str) -> Result<CsvHeaders, String>
pub fn convert_csv_amount(amount_str: &str) -> Result<i64, String>
pub fn validate_csv_date(date_str: &str) -> Result<(), String>
```

**New Types to Add (models.rs):**

```rust
pub struct ImportRecord {
    pub date: String,
    pub account_name: String,
    pub amount: i64,           // In cents
    pub category_name: Option<String>,
    pub memo: Option<String>,
    pub source: ImportSource,  // CSV or JSON
}

pub enum ImportSource {
    Csv,
    Json,
}

pub struct CsvHeaders {
    pub date_col: usize,
    pub account_col: usize,
    pub amount_col: usize,
    pub category_col: Option<usize>,
    pub memo_col: Option<usize>,
}

pub struct ImportResult {
    pub imported_count: usize,
    pub skipped_count: usize,
    pub errors: Vec<ImportError>,
}

pub struct ImportError {
    pub row: usize,
    pub reason: String,
}
```

**CSV Parsing Algorithm:**

```
1. Read first line → detect headers
2. Map column indices (date, account, amount, category, memo)
3. For each subsequent line:
   a. Parse CSV fields (handle quoting, escaping)
   b. Validate date format (ISO 8601)
   c. Parse amount ($X.XX → cents)
   d. Lookup account by name
   e. Lookup category by name (optional)
   f. Create ImportRecord
   g. Handle errors → ImportError
4. Return Vec<ImportRecord>
```

**Test Cases:**
- ✅ Valid CSV with all columns
- ✅ CSV with optional columns missing
- ✅ CSV with headers in different order
- ✅ CSV with quoted fields containing commas
- ✅ CSV with currency formatting ($1,234.56)
- ✅ Invalid date format handling
- ✅ Invalid amount format handling
- ✅ Missing required columns error
- ✅ Account name not found error
- ✅ Empty file handling

### Phase 3.9.2: JSON Import Parser

**New Methods to Add (app.rs):**

```rust
pub fn parse_json_import(json_content: &str) -> Result<Vec<ImportRecord>, String>
pub fn validate_import_records(records: &[ImportRecord]) -> Result<(), String>
```

**JSON Parsing Algorithm:**

```
1. Deserialize JSON to ExportData struct
2. For each record in records array:
   a. Extract fields (date, account, amount, category, memo)
   b. Validate amount is valid i64
   c. Create ImportRecord
3. Return Vec<ImportRecord>
```

**Test Cases:**
- ✅ Valid JSON export format
- ✅ JSON with null optional fields
- ✅ JSON with metadata fields
- ✅ Invalid JSON syntax handling
- ✅ Malformed amount values
- ✅ Missing required fields

### Phase 3.9.3: Duplicate Detection

**New Methods to Add (db.rs):**

```rust
pub fn find_duplicate_transactions(
    &self,
    records: &[ImportRecord]
) -> Result<Vec<usize>, String>

pub fn detect_transaction_duplicate(
    &self,
    date: &str,
    amount: i64,
    account_id: i64
) -> Result<bool, String>
```

**Detection Algorithm:**

```
For each import record:
  1. Find transactions with same:
     - Date (exact match)
     - Amount (exact match in cents)
     - Account (exact match)
  2. If found within last 30 days → potential duplicate
  3. Score confidence (high/medium/low)
  4. Flag for user review or skip
```

**Duplicate Handling Options:**
- Skip all duplicates
- Skip with prompt
- Allow duplicates (preserve option)
- Merge splits (for multi-category)

**Test Cases:**
- ✅ Exact duplicate detection
- ✅ Same date, amount, account
- ✅ Similar transactions (date off by 1 day)
- ✅ No duplicate found
- ✅ Multiple duplicates handling

### Phase 3.9.4: Bulk Import Transaction

**New Methods to Add (db.rs):**

```rust
pub fn bulk_import_transactions(
    &self,
    records: &[ImportRecord],
    skip_duplicates: bool
) -> Result<ImportResult, String>

pub fn import_single_record(
    &self,
    record: &ImportRecord
) -> Result<i64, String>
```

**Bulk Import Algorithm:**

```
1. Begin transaction
2. For each import record:
   a. Lookup account by name
   b. Lookup category by name (if provided)
   c. Create splits array
   d. Call create_transaction()
   e. Handle errors (log, continue)
3. Commit transaction
4. Return ImportResult with counts
```

**Atomic Operations:**
- All or nothing commit (transaction-based)
- Rollback on critical errors
- Non-critical errors logged and continued

**Test Cases:**
- ✅ Single record import
- ✅ Bulk import 10 records
- ✅ Bulk import 100 records
- ✅ Skip duplicates on import
- ✅ Account not found error handling
- ✅ Category not found → auto-create or default
- ✅ Transaction rollback on error
- ✅ Import progress tracking

### Phase 3.9.5: UI Integration

**New UI Components:**

```
App State:
  - import_modal_visible: bool
  - import_file_path: String
  - import_preview: Vec<ImportRecord>
  - import_errors: Vec<ImportError>
  - import_status: ImportStatus

enum ImportStatus {
  Idle,
  Selecting,
  Parsing,
  Validating,
  Importing(usize, usize), // current, total
  Success,
  Failed(String),
}
```

**Import Modal:**

```
┌─ IMPORT DATA ────────────────────────────┐
│                                          │
│ Import from file:                        │
│ [c] CSV format                           │
│ [j] JSON format                          │
│ [e] Select file...                       │
│                                          │
│ Preview (5 records):                     │
│ Date       Account    Amount    Category │
│ 2025-01-15 Checking   $520.00   Salary   │
│ 2025-01-16 Checking   $150.00   Rent     │
│ ...                                      │
│                                          │
│ Options:                                 │
│ [s] Skip duplicates (enabled)            │
│ [a] Auto-create categories (disabled)    │
│                                          │
│ [Enter] Import | [Esc] Cancel            │
│                                          │
└──────────────────────────────────────────┘
```

**Event Handlers:**
- [c] - Show CSV file browser
- [j] - Show JSON file browser
- [s] - Toggle skip duplicates
- [a] - Toggle auto-create categories
- [Enter] - Execute import
- [Esc] - Cancel

**Import Progress:**

```
┌─ IMPORTING ──────────────────────────────┐
│                                          │
│ Processing... [████████░░] 80/100        │
│                                          │
│ Imported: 78                             │
│ Skipped: 2 (duplicates)                  │
│ Errors: 0                                │
│                                          │
│ Processing: 2025-02-10 Whole Foods...    │
│                                          │
└──────────────────────────────────────────┘
```

**Success Message:**

```
✅ Import Successful
Imported 100 transactions
Skipped 2 duplicates
Duration: 1.2s
```

**Error Display:**

```
❌ Import Failed
Errors during import:

Row 15: Account "Bank of America" not found
Row 27: Invalid date format "01/15/25"
Row 42: Invalid amount "$X"

Would you like to:
[r] Retry failed rows only
[s] Skip errors and import rest
[c] Cancel import
```

### Phase 3.9.6: Testing

**New Test Module: tests/import_tests.rs**

**Test Categories:**

1. CSV Parsing (15 tests)
   - Valid CSV parsing
   - Header detection
   - Amount conversion
   - Date validation
   - Error handling

2. JSON Parsing (10 tests)
   - Valid JSON deserialization
   - Malformed JSON handling
   - Type validation

3. Duplicate Detection (10 tests)
   - Exact duplicates
   - Similar transactions
   - Date range handling

4. Bulk Import (12 tests)
   - Single and bulk operations
   - Transaction atomicity
   - Error recovery

5. Integration (10 tests)
   - Full import workflow
   - UI interactions
   - File handling

**Total Test Target:** 50+ tests, 100% pass rate

---

## Validation Rules

### Date Validation
- Format: YYYY-MM-DD
- Range: 1900-2099
- Must be valid calendar date
- No future dates beyond 30 days (warning)

### Amount Validation
- Positive integer (cents)
- No amounts > $1,000,000
- Currency formats: $X.XX, X.XX, X, $X

### Account Validation
- Must exist in database
- Must be active (warning if inactive)
- Case-insensitive lookup

### Category Validation
- Optional field
- If provided, must exist in database
- Option to auto-create (future enhancement)
- Case-insensitive lookup
- Defaults to "Uncategorized" if missing

### Record Validation
- All required fields present
- Data types correct
- No malicious content

---

## Error Handling

### Import Errors

| Error Type | Severity | Action |
|-----------|----------|--------|
| Invalid date format | High | Skip row, log |
| Invalid amount format | High | Skip row, log |
| Account not found | High | Skip row, log |
| Category not found | Low | Use Uncategorized, continue |
| Duplicate transaction | Medium | Skip if enabled, log |
| Empty file | High | Abort, error message |
| Malformed JSON/CSV | High | Abort, syntax error |

### Recovery Strategies
- Continue on non-critical errors
- Collect error details for user review
- Option to retry or skip
- Transaction rollback on failure
- Partial import with error report

---

## Performance Considerations

### Bulk Import Performance
- **Target:** Import 1000 records < 5 seconds
- **Optimizations:**
  - Batch transaction grouping
  - Indexed lookups (account, category)
  - Minimal allocations
  - Streaming CSV parsing

### Memory Usage
- **CSV:** Stream parsing (constant memory)
- **JSON:** Full deserialization (O(n) with n = record count)
- **Duplicates:** Indexed hash set for detection

### Database Impact
- Single transaction per bulk import
- No locking during parse phase
- Lock held during commit (brief)

---

## File Handling

### Supported Formats
- CSV (.csv) - exported from Phase 3.8
- JSON (.json) - exported from Phase 3.8
- Tab-separated (.tsv) - future enhancement
- Excel (.xlsx) - future enhancement

### File Size Limits
- Maximum: 50 MB (configurable)
- Minimum: 1 byte (header only)
- Typical: < 5 MB for 1000 records

### File Reading
- File browser dialog
- User data directory default
- Recent files list (future)

---

## Integration Points

### Database Layer (db.rs)
- `bulk_import_transactions()`
- `find_duplicate_transactions()`
- Transaction management

### Models (models.rs)
- `ImportRecord`
- `ImportResult`
- `ImportError`

### App Layer (app.rs)
- Import modal handling
- File selection
- Preview generation

### UI Layer (ui.rs)
- Import modal rendering
- Progress bar
- Error display

---

## Success Criteria

- ✅ CSV and JSON import working
- ✅ Duplicate detection accurate
- ✅ Bulk import atomic and safe
- ✅ Error handling graceful
- ✅ UI intuitive and responsive
- ✅ 50+ tests passing
- ✅ Performance < 5s for 1000 records
- ✅ Complete documentation

---

## Risk Assessment

### Technical Risks

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|-----------|
| File parsing errors | Low | High | Comprehensive error handling |
| Duplicate detection errors | Low | Medium | Thorough testing |
| Database transaction failure | Very Low | High | Transaction rollback |
| UI responsiveness | Low | Medium | Async processing (future) |
| Large file memory issue | Low | Low | Stream parsing for CSV |

### Mitigation Strategies
- Comprehensive unit and integration tests
- Extensive error validation
- Transaction-based atomicity
- User confirmation for destructive ops
- Detailed error reporting

---

## Dependencies

### Required
- `serde_json` - JSON parsing
- `csv` crate - CSV parsing (may add)
- SQLite (existing)
- Rust std library

### Optional
- Progress bar UI enhancement
- Async file operations
- Cloud storage integration

---

## Documentation Plan

### To Be Created
1. **PHASE_3_9_DATA_IMPORT.md** - This document
2. **IMPORT_GUIDE.md** - User guide for data import
3. **API_REFERENCE.md** - Import API documentation
4. **CSV_FORMAT_SPEC.md** - CSV format specification
5. **JSON_FORMAT_SPEC.md** - JSON format specification

### Updated
1. **STATUS.md** - Add Phase 3.9 completion section
2. **PHASE_3_9_SUMMARY.md** - Summary on completion
3. **README.md** - Add import feature overview

---

## Timeline Estimate

| Task | Hours | Notes |
|------|-------|-------|
| CSV parser implementation | 2 | Simple line-by-line parsing |
| JSON parser implementation | 1 | Direct deserialization |
| Duplicate detection | 1.5 | Hash-based lookup |
| Bulk import transaction | 1.5 | DB transaction handling |
| UI integration | 1.5 | Modal and file dialogs |
| Testing (50+ tests) | 2.5 | CSV, JSON, duplicates, bulk |
| Documentation | 1 | Usage guides, specifications |
| **Total** | **10 hours** | Estimated effort |

---

## Next Steps

1. ✅ Review and approve plan
2. ⏳ Implement Phase 3.9.1: CSV Import Parser
3. ⏳ Implement Phase 3.9.2: JSON Import Parser
4. ⏳ Implement Phase 3.9.3: Duplicate Detection
5. ⏳ Implement Phase 3.9.4: Bulk Import
6. ⏳ Implement Phase 3.9.5: UI Integration
7. ⏳ Implement Phase 3.9.6: Comprehensive Testing
8. ⏳ Create documentation
9. ⏳ Final validation and sign-off

---

## Sign-Off

**Plan Status:** ✅ READY FOR IMPLEMENTATION

This comprehensive plan for Phase 3.9 (Data Import) is ready for development. All components are well-defined with clear requirements, test cases, and success criteria.

**Prerequisite Status:**
- ✅ Phase 3.8 (Data Export) complete
- ✅ Test data migrated and validated
- ✅ Core models and database layer stable
- ✅ UI framework established

**Ready to begin Phase 3.9 implementation.**

---

## References

- **PHASE_3_8_SUMMARY.md** - Complementary export functionality
- **DATABASE.md** - Database schema and API
- **test-data/README.md** - Test data format documentation
- **TEST_DATA_MIGRATION.md** - Test data alignment with models
- **STATUS.md** - Project status tracker
