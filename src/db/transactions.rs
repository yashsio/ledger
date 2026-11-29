use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, DbError, Result};
use crate::models::{Category, DashboardStats, Transaction};

impl Database {
    pub fn insert_transaction(&self, t: &Transaction) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO transactions (date, description, category, amount) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                t.date.to_string(),
                t.description,
                t.category.as_str(),
                t.amount.to_string(),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_transaction(&self, t: &Transaction) -> Result<()> {
        let rows = self.conn.execute(
            "UPDATE transactions SET date = ?1, description = ?2, category = ?3, amount = ?4 WHERE id = ?5",
            rusqlite::params![
                t.date.to_string(),
                t.description,
                t.category.as_str(),
                t.amount.to_string(),
                t.id,
            ],
        )?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn delete_transaction(&self, id: i64) -> Result<()> {
        let rows = self
            .conn
            .execute("DELETE FROM transactions WHERE id = ?1", [id])?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn get_all_transactions(&self) -> Result<Vec<Transaction>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, description, category, amount FROM transactions ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let date_str: String = row.get(1)?;
            let amount_str: String = row.get(4)?;
            let cat_str: String = row.get(3)?;
            Ok(Transaction {
                id: row.get(0)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                description: row.get(2)?,
                category: Category::from_str(&cat_str).unwrap_or(Category::Income),
                amount: Decimal::from_str(&amount_str).unwrap_or_default(),
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn search_transactions(&self, query: &str) -> Result<Vec<Transaction>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, date, description, category, amount FROM transactions
             WHERE description LIKE ?1 OR category LIKE ?1
             ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([&pattern], |row| {
            let date_str: String = row.get(1)?;
            let amount_str: String = row.get(4)?;
            let cat_str: String = row.get(3)?;
            Ok(Transaction {
                id: row.get(0)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                description: row.get(2)?,
                category: Category::from_str(&cat_str).unwrap_or(Category::Income),
                amount: Decimal::from_str(&amount_str).unwrap_or_default(),
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_dashboard_stats(&self, currency: &str) -> Result<DashboardStats> {
        let mut stmt = self
            .conn
            .prepare("SELECT category, amount FROM transactions")?;
        let mut total_income = Decimal::ZERO;
        let mut total_expense = Decimal::ZERO;
        let rows = stmt.query_map([], |row| {
            let cat_str: String = row.get(0)?;
            let amount_str: String = row.get(1)?;
            Ok((cat_str, amount_str))
        })?;
        for row in rows {
            let (cat_str, amount_str) = row?;
            let amount = Decimal::from_str(&amount_str).unwrap_or_default();
            match Category::from_str(&cat_str) {
                Some(Category::Income) => total_income += amount,
                Some(Category::Expense) => total_expense += amount,
                None => {}
            }
        }
        Ok(DashboardStats {
            total_income,
            total_expense,
            net_balance: total_income - total_expense,
            currency: currency.to_string(),
        })
    }
}
