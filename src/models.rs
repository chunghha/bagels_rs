use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Option<i64>,
    pub name: String,
    pub type_: String, // "checking", "savings", "credit_card", etc.
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Option<i64>,
    pub name: String,
    pub parent_id: Option<i64>,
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
