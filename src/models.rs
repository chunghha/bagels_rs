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
