use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

pub const EXPENSE_CATEGORIES: &[&str] = &[
    "General",
    "Office Supplies",
    "Rent",
    "Utilities",
    "Travel",
    "Meals",
    "Software",
    "Marketing",
    "Professional Services",
    "Insurance",
    "Maintenance",
    "Other",
];

#[derive(Debug, Clone, Serialize)]
pub struct Expense {
    pub id: Option<i64>,
    pub date: NaiveDate,
    pub category: String,
    pub description: String,
    pub vendor: String,
    pub amount: Decimal,
    pub reference: String,
    pub notes: String,
}

impl Expense {
    pub fn new() -> Self {
        Self {
            id: None,
            date: chrono::Local::now().date_naive(),
            category: "General".to_string(),
            description: String::new(),
            vendor: String::new(),
            amount: Decimal::ZERO,
            reference: String::new(),
            notes: String::new(),
        }
    }
}

impl Default for Expense {
    fn default() -> Self {
        Self::new()
    }
}
