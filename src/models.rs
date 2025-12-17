use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CategoryNature {
    Must,
    Need,
    Want,
    Income,
}

impl std::str::FromStr for CategoryNature {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "must" => Ok(CategoryNature::Must),
            "need" => Ok(CategoryNature::Need),
            "income" => Ok(CategoryNature::Income),
            _ => Ok(CategoryNature::Want), // Default to Want
        }
    }
}

impl CategoryNature {
    pub fn as_str(&self) -> &'static str {
        match self {
            CategoryNature::Must => "Must",
            CategoryNature::Need => "Need",
            CategoryNature::Want => "Want",
            CategoryNature::Income => "Income",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Option<i64>,
    pub name: String,
    pub type_: String, // "checking", "savings", "credit_card", etc.
    pub active: bool,
    #[serde(default)]
    pub initial_balance: i64, // Added initial balance in cents
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Option<i64>,
    pub name: String,
    pub parent_id: Option<i64>,
    #[serde(default = "default_nature")]
    pub nature: CategoryNature, // Added nature field
}

fn default_nature() -> CategoryNature {
    CategoryNature::Want
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: Option<i64>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: Option<i64>,
    pub date: String, // ISO 8601 YYYY-MM-DD
    pub payee_id: Option<i64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Split {
    pub id: Option<i64>,
    pub record_id: i64,
    pub category_id: Option<i64>,
    pub account_id: Option<i64>,
    pub amount: i64, // Cents
    pub memo: Option<String>,
    pub transfer_related_record_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    pub id: Option<i64>,
    pub name: String,
    pub category_id: Option<i64>,
    pub amount: i64,    // Budget limit in cents
    pub period: String, // "monthly", "weekly", "yearly"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct RecordTemplate {
    pub id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub frequency: String, // "daily", "weekly", "monthly", "yearly"
}

/// Spending aggregated by category
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CategorySpending {
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub total_amount: i64, // Cents (absolute value)
}

/// Spending trend data for time-based analysis
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrendData {
    pub period: String,      // Week/Month in ISO format (e.g., "2025-W01", "2025-12")
    pub total_spending: i64, // Cents (absolute value)
    pub transaction_count: i64,
    pub daily_spending: Vec<(u32, i64)>, // Day, Cumulative Total
}

/// Budget comparison data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BudgetComparison {
    pub budget_id: i64,
    pub budget_name: String,
    pub category_name: Option<String>,
    pub budget_limit: i64,    // Cents
    pub actual_spending: i64, // Cents (absolute value)
    pub period: String,
}

/// Budget alert for dashboard display
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BudgetAlert {
    pub category_id: i64,
    pub category_name: String,
    pub alert_type: AlertType,
    pub percentage: f32,
    pub amount_used: i64,  // Cents
    pub amount_limit: i64, // Cents
}

/// Alert type for budget status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertType {
    OnTrack,
    Caution(f32), // percentage
    Over(i64),    // amount over in cents
}

/// Dashboard data aggregation
#[derive(Debug, Clone)]
pub struct DashboardData {
    pub total_spent: i64,                               // Cents this month
    pub transaction_count: usize,                       // Count this month
    pub average_transaction: i64,                       // Cents
    pub budget_alerts: Vec<BudgetAlert>,                // Alerts for current period
    pub top_categories: Vec<(Category, i64, f32)>,      // (category, amount, percentage)
    pub recent_transactions: Vec<(Record, Vec<Split>)>, // Last 5 transactions
}

/// Single record for export (CSV/JSON)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRecord {
    pub date: String,           // ISO 8601 YYYY-MM-DD
    pub account: String,        // Account name
    pub amount: i64,            // Amount in cents
    pub amount_display: String, // Formatted as $X.XX
    pub category: String,       // Category name
    pub memo: Option<String>,   // Optional memo/note
}

/// Export data container with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportData {
    pub exported_at: String,            // ISO 8601 timestamp
    pub export_count: usize,            // Number of records exported
    pub export_format: String,          // "csv" or "json"
    pub filter_applied: Option<String>, // Filter description if any
    pub records: Vec<ExportRecord>,     // Exported records
}

/// Single record for import from CSV/JSON
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ImportRecord {
    pub date: String,                  // ISO 8601 YYYY-MM-DD
    pub account_name: String,          // Account name (lookup)
    pub amount: i64,                   // Amount in cents
    pub category_name: Option<String>, // Category name (optional lookup)
    pub memo: Option<String>,          // Optional memo/note
    pub source: String,                // "csv" or "json"
}

/// Result of import operation
#[derive(Debug, Clone, PartialEq)]
pub struct ImportResult {
    pub imported_count: usize,
    pub skipped_count: usize,
    pub errors: Vec<ImportError>,
}

/// Single import error
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ImportError {
    pub row: usize,
    pub reason: String,
}

/// CSV column headers mapping
#[derive(Debug, Clone)]
pub struct CsvHeaders {
    pub date_col: usize,
    pub account_col: usize,
    pub amount_col: usize,
    pub category_col: Option<usize>,
    pub memo_col: Option<usize>,
}

/// Import format detection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFormat {
    Csv,
    Json,
}

/// Current step in import modal wizard
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportModalStep {
    SelectFile,
    Preview,
    Importing,
    Result,
}

/// State management for import operations
#[derive(Debug, Clone, PartialEq)]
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

impl Default for ImportState {
    fn default() -> Self {
        Self::new()
    }
}

impl ImportState {
    /// Create new import state
    pub fn new() -> Self {
        ImportState {
            file_path: String::new(),
            format: ImportFormat::Csv,
            records_to_import: Vec::new(),
            duplicate_indices: Vec::new(),
            skip_duplicates: false,
            is_importing: false,
            import_progress: 0,
            last_import_result: None,
            import_error: None,
        }
    }

    /// Clear all state for new import
    pub fn reset(&mut self) {
        self.file_path.clear();
        self.format = ImportFormat::Csv;
        self.records_to_import.clear();
        self.duplicate_indices.clear();
        self.skip_duplicates = false;
        self.is_importing = false;
        self.import_progress = 0;
        self.last_import_result = None;
        self.import_error = None;
    }

    /// Get total records (excluding duplicates if skip_duplicates is true)
    #[allow(dead_code)]
    pub fn total_records_to_import(&self) -> usize {
        match self.skip_duplicates {
            true => self.records_to_import.len() - self.duplicate_indices.len(),
            false => self.records_to_import.len(),
        }
    }

    /// Get number of non-duplicate records
    pub fn non_duplicate_count(&self) -> usize {
        self.records_to_import.len() - self.duplicate_indices.len()
    }

    /// Get number of detected duplicates
    pub fn duplicate_count(&self) -> usize {
        self.duplicate_indices.len()
    }
}
