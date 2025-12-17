# Bagels SQLite Database Schema

## Overview
The Bagels application uses SQLite for data persistence. All amounts are stored in **cents** (not dollars) to avoid floating-point arithmetic issues.

## Schema

### accounts
Represents user bank accounts and financial accounts.

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| name | TEXT | NOT NULL | Account display name |
| type | TEXT | NOT NULL | Account type (checking, savings, credit_card, etc.) |
| active | BOOLEAN | NOT NULL DEFAULT 1 | Whether account is active |

### categories
Hierarchical category system for organizing transactions.

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| name | TEXT | NOT NULL | Category name |
| parent_id | INTEGER | FK to categories(id) | Supports subcategories |

### people
Tracks people for split transactions (shared expenses).

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| name | TEXT | NOT NULL | Person's name |

### records
Main transaction records.

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| date | TEXT | NOT NULL | ISO 8601 date (YYYY-MM-DD) |
| payee_id | INTEGER | FK to people(id) | Optional payee |
| note | TEXT | | Optional transaction note |

### splits
Individual line items within a record. Enables multi-category and multi-person transactions.

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| record_id | INTEGER | FK to records(id) ON DELETE CASCADE | Required |
| category_id | INTEGER | FK to categories(id) | Optional category |
| account_id | INTEGER | FK to accounts(id) | Optional account |
| amount | INTEGER | NOT NULL | Amount in cents |
| memo | TEXT | | Optional split description |
| transfer_related_record_id | INTEGER | | For tracking transfers |

### budgets
Budget tracking and spending limits.

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| id | INTEGER | PRIMARY KEY | Auto-increment |
| name | TEXT | NOT NULL | Budget name |
| category_id | INTEGER | FK to categories(id) | Optional category constraint |
| amount | INTEGER | NOT NULL | Budget limit in cents |
| period | TEXT | NOT NULL | Period (monthly, weekly, yearly) |

## Key Relationships

```
accounts ←── splits ──→ records ──→ people
               ↓
           categories (with parent-child relationship)

budgets ──→ categories
```

## API Methods

### Account Operations
- `create_account(name, type_) -> Result<i64>` - Create new account
- `get_account(id) -> Result<Option<Account>>` - Get single account
- `get_accounts() -> Result<Vec<Account>>` - Get all accounts
- `update_account(id, name, active) -> Result<()>` - Update account
- `delete_account(id) -> Result<()>` - Delete account

### Category Operations
- `create_category(name, parent_id) -> Result<i64>` - Create category
- `get_category(id) -> Result<Option<Category>>` - Get single category
- `get_categories() -> Result<Vec<Category>>` - Get all categories
- `update_category(id, name, parent_id) -> Result<()>` - Update category
- `delete_category(id) -> Result<()>` - Delete category

### Person Operations
- `create_person(name) -> Result<i64>` - Create person
- `get_person(id) -> Result<Option<Person>>` - Get single person
- `get_people() -> Result<Vec<Person>>` - Get all people
- `update_person(id, name) -> Result<()>` - Update person
- `delete_person(id) -> Result<()>` - Delete person

### Record Operations
- `create_transaction(date, payee_id, note, splits) -> Result<i64>` - Create record with splits (transactional)
- `get_record(id) -> Result<Option<(Record, Vec<Split>)>>` - Get record with splits
- `get_recent_records(limit) -> Result<Vec<(Record, Vec<Split>)>>` - Get recent records
- `get_records_by_date(start, end, limit) -> Result<Vec<(Record, Vec<Split>)>>` - Date range query
- `get_records_by_account(account_id, limit) -> Result<Vec<(Record, Vec<Split>)>>` - Account-filtered records
- `delete_record(id) -> Result<()>` - Delete record (cascades to splits)

### Budget Operations
- `create_budget(name, category_id, amount, period) -> Result<i64>` - Create budget
- `get_budgets() -> Result<Vec<Budget>>` - Get all budgets

### Analytics
- `get_spending_by_category(start_date, end_date) -> Result<Vec<(String, i64)>>` - Aggregate spending by category

## Usage Examples

### Create a Transaction with Split
```rust
let mut db = Database::new("bagels.db")?;

let account_id = db.create_account("Checking", "checking")?;
let category_id = db.create_category("Food", None)?;

let split = Split {
    id: None,
    record_id: 0, // Set by create_transaction
    category_id: Some(category_id),
    account_id: Some(account_id),
    amount: 2500, // $25.00
    memo: Some("Lunch".to_string()),
    transfer_related_record_id: None,
};

let record_id = db.create_transaction(
    "2025-01-15",
    None,
    None,
    vec![split]
)?;
```

### Query Records by Date
```rust
let records = db.get_records_by_date("2025-01-01", "2025-01-31", 50)?;
for (record, splits) in records {
    println!("Date: {}, Amount: {}", record.date, splits.iter().map(|s| s.amount).sum::<i64>());
}
```

### Get Spending Report
```rust
let spending = db.get_spending_by_category("2025-01-01", "2025-01-31")?;
for (category, total) in spending {
    println!("{}: ${:.2}", category, total as f64 / 100.0);
}
```

## Data Integrity

- **Foreign Keys**: Enabled by default (`PRAGMA foreign_keys = ON`)
- **Cascading Deletes**: Record deletion cascades to splits
- **Transactions**: Multi-insert operations (record + splits) use transactions for atomicity
- **Amount Storage**: All amounts stored in cents (integers) for precision

## Notes

- Amounts are integers representing cents, not floating-point dollars
- Dates are stored as ISO 8601 strings (YYYY-MM-DD)
- Category hierarchy supports arbitrary depth via parent_id
- N+1 queries are acceptable for this single-user local app
