# Quick Start Guide for Developers

## Running the App

```bash
# Build and run
cargo run

# Or use the Taskfile
task run
```

## Running Tests

```bash
# All integration tests
cargo test --test integration_tests

# Specific test
cargo test test_account_crud

# With output
cargo test -- --nocapture
```

## Code Quality

```bash
# Format code
task fmt

# Check for issues
task clippy

# Full build pipeline
task build
```

## Database Operations

### Basic Pattern
```rust
let db = Database::new("path/to/bagels.db")?;
db.init()?; // Create tables

// Create
let account_id = db.create_account("Checking", "checking")?;

// Read
let accounts = db.get_accounts()?;

// Update
db.update_account(account_id, "Savings", true)?;

// Delete
db.delete_account(account_id)?;
```

### Working with Records
```rust
// Create record with splits
let split = Split {
    id: None,
    record_id: 0, // Set by create_transaction
    category_id: Some(cat_id),
    account_id: Some(acc_id),
    amount: 2500, // $25.00
    memo: Some("description".to_string()),
    transfer_related_record_id: None,
};

let record_id = db.create_transaction(
    "2025-01-15",
    Some(person_id),
    None,
    vec![split]
)?;

// Retrieve with splits
let (record, splits) = db.get_record(record_id)?
    .ok_or("Not found")?;
```

### Queries
```rust
// Recent records
let records = db.get_recent_records(50)?;

// Date range
let records = db.get_records_by_date("2025-01-01", "2025-01-31", 50)?;

// By account
let records = db.get_records_by_account(account_id, 50)?;

// Spending analysis
let spending = db.get_spending_by_category("2025-01-01", "2025-01-31")?;
for (category, amount_cents) in spending {
    println!("{}: ${:.2}", category, amount_cents as f64 / 100.0);
}
```

## UI Components

### Styling with Theme
```rust
use crate::theme;

// Use predefined colors
let style = Style::default()
    .fg(theme::FOREGROUND)
    .bg(theme::BACKGROUND);

let border_style = Style::default()
    .fg(theme::BORDER);

let accent_style = Style::default()
    .fg(theme::ACCENT);
```

### Available Colors
- `BACKGROUND` - Main background (#0a0e14)
- `FOREGROUND` - Main text (#b3e5fc)
- `BORDER` - Widget borders (#1a2332)
- `ACCENT` - Highlights (#00ff9f)
- `INFO` - Information (#26c6da)
- `SUCCESS` - Success state (#00ff9f)
- `WARNING` - Warning state (#ffa726)
- `MUTED_FOREGROUND` - Secondary text (#6b8e9e)

## Adding New Features

### 1. Add Database Method
```rust
// In src/db.rs
pub fn get_records_by_label(&self, label: &str) -> Result<Vec<(Record, Vec<Split>)>> {
    // Implementation...
}

// Add test in tests/integration_tests.rs
#[test]
fn test_get_records_by_label() {
    // Test implementation...
}

// Run: cargo test test_get_records_by_label
```

### 2. Add UI Component
```rust
// In src/ui.rs
fn render_new_section(f: &mut Frame, app: &App, area: Rect) {
    let styled_block = Block::default()
        .title("Section Title")
        .borders(Borders::ALL)
        .style(Style::default().fg(theme::BORDER));
    
    // Add your content...
}
```

### 3. Update Models
```rust
// In src/models.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewModel {
    pub id: Option<i64>,
    pub field: String,
}
```

## Common Tasks

### Add a New Table
1. Add schema in `Database::init()`
2. Create CRUD methods in `Database` impl
3. Add model struct in `models.rs`
4. Add integration tests

### Query Records by Custom Filter
1. Implement query method in `src/db.rs`
2. Add test in `tests/integration_tests.rs`
3. Call from UI handlers in `src/app.rs`

### Style a Widget
1. Import theme: `use crate::theme;`
2. Apply to style: `.style(Style::default().fg(theme::FOREGROUND))`
3. For borders: `.style(Style::default().fg(theme::BORDER))`

## Troubleshooting

### Test fails with "database is locked"
- SQLite doesn't like concurrent access. Use TempDir in tests.
- Each test gets its own temporary database file.

### Query returns no results
- Check date format: Must be ISO 8601 (YYYY-MM-DD)
- Check amounts: Stored in cents (e.g., $25.00 = 2500)
- Use `get_*` methods to debug individual records

### Compilation errors
```bash
# Clear build artifacts
cargo clean

# Rebuild
cargo build
```

### Style not applied
- Make sure using `theme::CONSTANT` (with ::)
- Check if widget supports the style (not all do)
- Try applying to parent Block first

## Documentation

- **DATABASE.md** - Schema and API reference
- **SQLITE_IMPLEMENTATION.md** - Implementation details
- **STATUS.md** - Project status and roadmap
- **PYTHON_CODEBASE_SUMMARY.md** - Reference for Python version

## Key Files

| File | Purpose |
|------|---------|
| `src/db.rs` | Database layer (20+ methods) |
| `src/models.rs` | Data models |
| `src/theme.rs` | Ghost in the Shell Dark colors |
| `src/ui.rs` | Terminal UI rendering |
| `src/app.rs` | Application state |
| `tests/integration_tests.rs` | 10 comprehensive tests |

## Architecture

```
┌─────────────────┐
│    UI Layer     │ (src/ui.rs, src/app.rs)
├─────────────────┤
│   Models        │ (src/models.rs)
├─────────────────┤
│   Database      │ (src/db.rs)
├─────────────────┤
│   SQLite        │ (accounts, categories, records, splits, budgets)
└─────────────────┘
```

## Development Workflow (TDD)

1. Write failing test in `tests/integration_tests.rs`
2. Implement feature in `src/db.rs` (or other module)
3. Run `cargo test` until passing
4. Run `task fmt && task clippy`
5. Commit when tests pass

## Next Phase Tasks

- [ ] Implement record templates
- [ ] Add form validation
- [ ] Advanced filtering system
- [ ] Insights/reports
- [ ] Autocomplete fields
- [ ] Budget tracking UI
