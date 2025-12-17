# Test Data for Bagels Rust Application

This directory contains sample JSON data for testing and development of the Bagels financial tracking application. All test data is aligned with the Rust data models in `src/models.rs`.

## Files Overview

### accounts.json
Contains sample bank and financial accounts.

**Format:**
```json
{
  "id": 1,
  "name": "Chase Checking",
  "type_": "checking",
  "active": true
}
```

**Fields:**
- `id`: Optional auto-increment identifier
- `name`: Account display name (max 50 chars)
- `type_`: Account type - "checking", "savings", "credit_card", "investment", etc.
- `active`: Boolean, whether account is actively tracked

**Data Model:** Matches `Account` struct in `src/models.rs`

---

### categories.json
Hierarchical category system for organizing transactions.

**Format:**
```json
{
  "id": 1,
  "name": "Groceries",
  "parent_id": null
}
```

**Fields:**
- `id`: Optional auto-increment identifier
- `name`: Category name (max 50 chars)
- `parent_id`: Optional parent category ID for subcategories

**Features:**
- Supports unlimited nesting via parent_id
- Categories are flat in this test data (no subcategories)

**Data Model:** Matches `Category` struct in `src/models.rs`

---

### people.json
Payees and people for tracking shared expenses and splits.

**Format:**
```json
{
  "id": 1,
  "name": "My Employer"
}
```

**Fields:**
- `id`: Optional auto-increment identifier
- `name`: Person's name (max 50 chars)

**Data Model:** Matches `Person` struct in `src/models.rs`

---

### transactions.json
Complete transaction records with splits (line items).

**Format:**
```json
{
  "record": {
    "id": 1,
    "date": "2025-01-15",
    "payee_id": 1,
    "note": "Monthly salary deposit"
  },
  "splits": [
    {
      "id": 1,
      "record_id": 1,
      "category_id": 1,
      "account_id": 1,
      "amount": 520000,
      "memo": "Salary",
      "transfer_related_record_id": null
    }
  ]
}
```

**Record Fields:**
- `id`: Optional auto-increment identifier
- `date`: ISO 8601 date string (YYYY-MM-DD)
- `payee_id`: Optional reference to person/payee
- `note`: Optional transaction note (max 200 chars)

**Split Fields:**
- `id`: Optional auto-increment identifier
- `record_id`: Reference to parent record
- `category_id`: Optional category for this split
- `account_id`: Optional account for this split
- `amount`: Amount in cents (integer, e.g., 520000 = $5,200.00)
- `memo`: Optional split description (max 200 chars)
- `transfer_related_record_id`: Optional reference to related transfer record

**Features:**
- Amounts stored as cents (integers) for precision
- Single split per transaction in test data (support for multi-split transactions)
- Transfer tracking via `transfer_related_record_id`

**Data Model:** Matches `Record` and `Split` structs in `src/models.rs`

---

### budgets.json
Budget limits and spending targets.

**Format:**
```json
{
  "id": 1,
  "name": "Housing",
  "category_id": 2,
  "amount": 150000,
  "period": "monthly"
}
```

**Fields:**
- `id`: Optional auto-increment identifier
- `name`: Budget name (max 50 chars)
- `category_id`: Optional category this budget applies to
- `amount`: Budget limit in cents (e.g., 150000 = $1,500.00)
- `period`: Budget period - "weekly", "monthly", or "yearly"

**Data Model:** Matches `Budget` struct in `src/models.rs`

---

## Data Format Notes

### Amount Storage
All monetary amounts are stored as **cents (integers)**, not dollars with decimals.
- $100.00 = 10000
- $5.50 = 550
- $0.99 = 99

This prevents floating-point precision errors.

### Date Format
All dates use **ISO 8601** format: `YYYY-MM-DD`
- Example: "2025-01-15"

### String Field Constraints
- Account names: max 50 characters
- Category names: max 50 characters
- Person names: max 50 characters
- Budget names: max 50 characters
- Transaction notes: max 200 characters
- Split memos: max 200 characters

### Foreign Key Relationships
```
accounts ←── splits ──→ records ──→ people
              ↓
          categories (with parent-child relationship)

budgets ──→ categories
```

---

## Using Test Data

### Loading into Database
To load test data into the SQLite database:

```rust
use bagels::db::Database;
use std::fs;

// Load accounts
let accounts_json = fs::read_to_string("test-data/accounts.json")?;
let accounts: Vec<Account> = serde_json::from_str(&accounts_json)?;

for account in accounts {
    db.create_account(&account.name, &account.type_)?;
}
```

### Rust Model Deserialization
Test data JSON is fully serializable/deserializable with the Rust models:

```rust
use bagels::models::*;

// Deserialize accounts
let accounts: Vec<Account> = serde_json::from_str(&json_str)?;

// Deserialize transactions (with splits)
#[derive(Deserialize)]
struct TransactionData {
    record: Record,
    splits: Vec<Split>,
}

let transactions: Vec<TransactionData> = serde_json::from_str(&json_str)?;
```

---

## Sample Data Characteristics

### Accounts (7 total)
- 2 Checking accounts
- 3 Savings accounts
- 1 Credit card
- 1 Investment account
- Mix of active and inactive

### Categories (20 total)
- Common expense categories (Groceries, Rent, Utilities, etc.)
- Income categories (Salary, Freelance)
- Special categories (Transfer, Investment, Uncategorized)

### People (47 total)
- Employers and payees
- Service providers
- Merchants
- Banks and institutions

### Transactions (20 total)
- Mix of income and expenses
- Various categories
- January through February dates
- Amounts range from $12.99 to $5,200.00

### Budgets (15 total)
- Monthly budgets (13)
- Yearly budgets (2)
- Covers main expense categories
- Budget limits range from $150 to $15,000 per period

---

## Validation

All test data follows these rules:
- ✅ Valid ISO 8601 dates
- ✅ Positive amounts in cents
- ✅ Foreign key references exist
- ✅ String fields within length limits
- ✅ Valid period values ("weekly", "monthly", "yearly")
- ✅ Valid account types
- ✅ Serializable to/from JSON with serde

---

## Future Enhancements

### Phase 3.9: Data Import
Test data format supports CSV import:
- Transaction import from CSV
- Account and category matching
- Duplicate detection
- Bulk transaction insertion

### Extended Test Data
Possible additions for future phases:
- `rules.json` - Categorization rules
- `splits_advanced.json` - Multi-category transactions
- `export_samples.json` - Sample CSV/JSON exports
- `import_samples.csv` - Sample CSV files for import testing

---

## Notes

- All `id` fields in test data are for reference only
- In actual database usage, `id` is auto-generated (use `None` when creating)
- Foreign key constraints are enabled (`PRAGMA foreign_keys = ON`)
- Cascading deletes remove orphaned splits when records are deleted
- Test data represents a typical user's financial data for January-February 2025
