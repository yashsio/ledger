use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Settings {
    pub company_name: String,
    pub company_address: String,
    pub company_phone: String,
    pub company_email: String,
    pub company_tax_id: String,
    pub company_logo_path: String,
    pub default_currency: String,
    pub default_tax_rate: Decimal,
    pub default_tax_name: String,
    pub bank_name: String,
    pub bank_account_name: String,
    pub bank_account_number: String,
    pub bank_iban: String,
    pub bank_swift: String,
    pub payment_link: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            company_name: String::new(),
            company_address: String::new(),
            company_phone: String::new(),
            company_email: String::new(),
            company_tax_id: String::new(),
            company_logo_path: String::new(),
            default_currency: "$".to_string(),
            default_tax_rate: Decimal::ZERO,
            default_tax_name: "Tax".to_string(),
            bank_name: String::new(),
            bank_account_name: String::new(),
            bank_account_number: String::new(),
            bank_iban: String::new(),
            bank_swift: String::new(),
            payment_link: String::new(),
        }
    }
}

impl Settings {
    pub fn has_bank_details(&self) -> bool {
        !self.bank_name.trim().is_empty()
            || !self.bank_account_name.trim().is_empty()
            || !self.bank_account_number.trim().is_empty()
            || !self.bank_iban.trim().is_empty()
            || !self.bank_swift.trim().is_empty()
    }

    pub fn has_payment_details(&self) -> bool {
        self.has_bank_details() || !self.payment_link.trim().is_empty()
    }
}
