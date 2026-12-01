use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub unit_price: Decimal,
    pub tax_rate: Decimal,
    pub unit: String,
    pub is_active: bool,
}

impl Item {
    pub fn new() -> Self {
        Self {
            id: None,
            name: String::new(),
            description: String::new(),
            unit_price: Decimal::ZERO,
            tax_rate: Decimal::ZERO,
            unit: "unit".to_string(),
            is_active: true,
        }
    }
}

impl Default for Item {
    fn default() -> Self {
        Self::new()
    }
}
