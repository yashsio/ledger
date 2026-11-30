use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, Result};
use crate::models::Settings;

impl Database {
    pub fn get_settings(&self) -> Result<Settings> {
        let mut stmt = self.conn.prepare("SELECT key, value FROM settings")?;
        let mut map = std::collections::HashMap::new();
        let rows = stmt.query_map([], |row| {
            let key: String = row.get(0)?;
            let value: String = row.get(1)?;
            Ok((key, value))
        })?;
        for row in rows {
            let (k, v) = row?;
            map.insert(k, v);
        }
        Ok(Settings {
            company_name: map.get("company_name").cloned().unwrap_or_default(),
            company_address: map.get("company_address").cloned().unwrap_or_default(),
            company_phone: map.get("company_phone").cloned().unwrap_or_default(),
            company_email: map.get("company_email").cloned().unwrap_or_default(),
            company_tax_id: map.get("company_tax_id").cloned().unwrap_or_default(),
            company_logo_path: map.get("company_logo_path").cloned().unwrap_or_default(),
            default_currency: map
                .get("default_currency")
                .cloned()
                .unwrap_or_else(|| "$".to_string()),
            default_tax_rate: map
                .get("default_tax_rate")
                .and_then(|v| Decimal::from_str(v).ok())
                .unwrap_or_default(),
            default_tax_name: map
                .get("default_tax_name")
                .cloned()
                .unwrap_or_else(|| "Tax".to_string()),
            bank_name: map.get("bank_name").cloned().unwrap_or_default(),
            bank_account_name: map.get("bank_account_name").cloned().unwrap_or_default(),
            bank_account_number: map.get("bank_account_number").cloned().unwrap_or_default(),
            bank_iban: map.get("bank_iban").cloned().unwrap_or_default(),
            bank_swift: map.get("bank_swift").cloned().unwrap_or_default(),
            payment_link: map.get("payment_link").cloned().unwrap_or_default(),
        })
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let pairs = [
            ("company_name", &s.company_name),
            ("company_address", &s.company_address),
            ("company_phone", &s.company_phone),
            ("company_email", &s.company_email),
            ("company_tax_id", &s.company_tax_id),
            ("company_logo_path", &s.company_logo_path),
            ("default_currency", &s.default_currency),
            ("default_tax_rate", &s.default_tax_rate.to_string()),
            ("default_tax_name", &s.default_tax_name),
            ("bank_name", &s.bank_name),
            ("bank_account_name", &s.bank_account_name),
            ("bank_account_number", &s.bank_account_number),
            ("bank_iban", &s.bank_iban),
            ("bank_swift", &s.bank_swift),
            ("payment_link", &s.payment_link),
        ];
        for (key, value) in &pairs {
            tx.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![key, value],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}
