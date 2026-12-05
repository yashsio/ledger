use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

pub const PAYMENT_METHODS: &[&str] = &[
    "Cash",
    "Bank Transfer",
    "Credit Card",
    "Debit Card",
    "Check",
    "PayPal",
    "Other",
];

#[derive(Debug, Clone, Serialize)]
pub struct Payment {
    pub id: Option<i64>,
    pub invoice_id: i64,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub method: String,
    pub reference: String,
    pub notes: String,
}

impl Payment {
    pub fn new(invoice_id: i64) -> Self {
        Self {
            id: None,
            invoice_id,
            date: chrono::Local::now().date_naive(),
            amount: Decimal::ZERO,
            method: "Cash".to_string(),
            reference: String::new(),
            notes: String::new(),
        }
    }
}
