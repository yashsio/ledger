use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, DbError, Result};
use crate::models::Item;

impl Database {
    pub fn insert_item(&self, item: &Item) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO items (name, description, unit_price, tax_rate, unit, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                item.name,
                item.description,
                item.unit_price.to_string(),
                item.tax_rate.to_string(),
                item.unit,
                item.is_active as i32,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_item(&self, item: &Item) -> Result<()> {
        let id = item.id.ok_or(DbError::NotFound)?;
        let rows = self.conn.execute(
            "UPDATE items SET name=?1, description=?2, unit_price=?3, tax_rate=?4, unit=?5, is_active=?6 WHERE id=?7",
            rusqlite::params![
                item.name,
                item.description,
                item.unit_price.to_string(),
                item.tax_rate.to_string(),
                item.unit,
                item.is_active as i32,
                id,
            ],
        )?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn delete_item(&self, id: i64) -> Result<()> {
        let rows = self.conn.execute("DELETE FROM items WHERE id = ?1", [id])?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn get_all_items(&self) -> Result<Vec<Item>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, unit_price, tax_rate, unit, is_active FROM items ORDER BY name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Item {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                unit_price: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                tax_rate: Decimal::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                unit: row.get(5)?,
                is_active: row.get::<_, i32>(6)? != 0,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_active_items(&self) -> Result<Vec<Item>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, unit_price, tax_rate, unit, is_active FROM items
             WHERE is_active = 1 ORDER BY name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Item {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                unit_price: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                tax_rate: Decimal::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                unit: row.get(5)?,
                is_active: row.get::<_, i32>(6)? != 0,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn search_items(&self, query: &str) -> Result<Vec<Item>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, unit_price, tax_rate, unit, is_active FROM items
             WHERE (name LIKE ?1 OR description LIKE ?1) AND is_active = 1
             ORDER BY name",
        )?;
        let rows = stmt.query_map([&pattern], |row| {
            Ok(Item {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                unit_price: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                tax_rate: Decimal::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                unit: row.get(5)?,
                is_active: row.get::<_, i32>(6)? != 0,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }
}
