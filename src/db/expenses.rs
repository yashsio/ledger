use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, DbError, Result};
use crate::models::Expense;

impl Database {
    pub fn insert_expense(&self, e: &Expense) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO expenses (date, category, description, vendor, amount, reference, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                e.date.to_string(),
                e.category,
                e.description,
                e.vendor,
                e.amount.to_string(),
                e.reference,
                e.notes,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_expense(&self, e: &Expense) -> Result<()> {
        let id = e.id.ok_or(DbError::NotFound)?;
        let rows = self.conn.execute(
            "UPDATE expenses SET date=?1, category=?2, description=?3, vendor=?4, amount=?5, reference=?6, notes=?7 WHERE id=?8",
            rusqlite::params![
                e.date.to_string(),
                e.category,
                e.description,
                e.vendor,
                e.amount.to_string(),
                e.reference,
                e.notes,
                id,
            ],
        )?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn delete_expense(&self, id: i64) -> Result<()> {
        let rows = self
            .conn
            .execute("DELETE FROM expenses WHERE id = ?1", [id])?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn get_all_expenses(&self) -> Result<Vec<Expense>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, category, description, vendor, amount, reference, notes
             FROM expenses ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let date_str: String = row.get(1)?;
            Ok(Expense {
                id: row.get(0)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                category: row.get(2)?,
                description: row.get(3)?,
                vendor: row.get(4)?,
                amount: Decimal::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                reference: row.get(6)?,
                notes: row.get(7)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn search_expenses(&self, query: &str) -> Result<Vec<Expense>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, date, category, description, vendor, amount, reference, notes
             FROM expenses
             WHERE description LIKE ?1 OR vendor LIKE ?1 OR category LIKE ?1
             ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([&pattern], |row| {
            let date_str: String = row.get(1)?;
            Ok(Expense {
                id: row.get(0)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                category: row.get(2)?,
                description: row.get(3)?,
                vendor: row.get(4)?,
                amount: Decimal::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                reference: row.get(6)?,
                notes: row.get(7)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_expenses_by_category(&self) -> Result<Vec<(String, Decimal)>> {
        let mut stmt = self.conn.prepare(
            "SELECT category, SUM(CAST(amount AS REAL)) as total FROM expenses GROUP BY category ORDER BY total DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                Decimal::from_str(&row.get::<_, String>(1)?).unwrap_or_default(),
            ))
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_expenses_by_period(&self, start: &str, end: &str) -> Result<Vec<Expense>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, category, description, vendor, amount, reference, notes
             FROM expenses WHERE date >= ?1 AND date <= ?2
             ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map(rusqlite::params![start, end], |row| {
            let date_str: String = row.get(1)?;
            Ok(Expense {
                id: row.get(0)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                category: row.get(2)?,
                description: row.get(3)?,
                vendor: row.get(4)?,
                amount: Decimal::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                reference: row.get(6)?,
                notes: row.get(7)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }
}
