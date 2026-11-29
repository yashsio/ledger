use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct Settings {
    pub company_name: String,
    pub company_address: String,
    pub company_phone: String,
    pub company_email: String,
    pub default_currency: String,
    pub default_tax_rate: Decimal,
    pub default_tax_name: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            company_name: String::new(),
            company_address: String::new(),
            company_phone: String::new(),
            company_email: String::new(),
            default_currency: "$".to_string(),
            default_tax_rate: Decimal::ZERO,
            default_tax_name: "Tax".to_string(),
        }
    }
}
