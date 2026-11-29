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
        })
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let pairs = [
            ("company_name", &s.company_name),
            ("company_address", &s.company_address),
            ("company_phone", &s.company_phone),
            ("company_email", &s.company_email),
            ("default_currency", &s.default_currency),
            ("default_tax_rate", &s.default_tax_rate.to_string()),
            ("default_tax_name", &s.default_tax_name),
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
