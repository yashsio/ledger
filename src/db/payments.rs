use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, Result};
use crate::models::Payment;

impl Database {
    pub fn insert_payment(&self, p: &Payment) -> Result<i64> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO payments (invoice_id, date, amount, method, reference, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                p.invoice_id,
                p.date.to_string(),
                p.amount.to_string(),
                p.method,
                p.reference,
                p.notes,
            ],
        )?;
        let payment_id = tx.last_insert_rowid();

        // Update amount_paid on the invoice
        tx.execute(
            "UPDATE invoices SET amount_paid = (
                SELECT COALESCE(SUM(CAST(amount AS REAL)), 0) FROM payments WHERE invoice_id = ?1
            ) WHERE id = ?1",
            [p.invoice_id],
        )?;

        // Auto-update status if fully paid
        tx.execute(
            "UPDATE invoices SET status = 'Paid' WHERE id = ?1 AND CAST(amount_paid AS REAL) >= CAST(grand_total AS REAL) AND status != 'Void'",
            [p.invoice_id],
        )?;

        super::audit::log_tx(
            &tx,
            "payment",
            Some(payment_id),
            "recorded",
            &format!("invoice {} amount {}", p.invoice_id, p.amount),
        )?;

        tx.commit()?;
        Ok(payment_id)
    }

    pub fn delete_payment(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        // Get invoice_id before deleting
        let invoice_id: i64 = tx.query_row(
            "SELECT invoice_id FROM payments WHERE id = ?1",
            [id],
            |row| row.get(0),
        )?;

        tx.execute("DELETE FROM payments WHERE id = ?1", [id])?;

        // Recalculate amount_paid
        tx.execute(
            "UPDATE invoices SET amount_paid = (
                SELECT COALESCE(SUM(CAST(amount AS REAL)), 0) FROM payments WHERE invoice_id = ?1
            ) WHERE id = ?1",
            [invoice_id],
        )?;

        // Reset status if no longer fully paid
        tx.execute(
            "UPDATE invoices SET status = 'Draft' WHERE id = ?1 AND CAST(amount_paid AS REAL) < CAST(grand_total AS REAL) AND status = 'Paid'",
            [invoice_id],
        )?;

        super::audit::log_tx(
            &tx,
            "payment",
            Some(id),
            "deleted",
            &format!("invoice {}", invoice_id),
        )?;

        tx.commit()?;
        Ok(())
    }

    pub fn get_payments_for_invoice(&self, invoice_id: i64) -> Result<Vec<Payment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, invoice_id, date, amount, method, reference, notes
             FROM payments WHERE invoice_id = ?1 ORDER BY date DESC",
        )?;
        let rows = stmt.query_map([invoice_id], |row| {
            let date_str: String = row.get(2)?;
            Ok(Payment {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                amount: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                method: row.get(4)?,
                reference: row.get(5)?,
                notes: row.get(6)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_all_payments(&self) -> Result<Vec<Payment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, invoice_id, date, amount, method, reference, notes
             FROM payments ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let date_str: String = row.get(2)?;
            Ok(Payment {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
                amount: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                method: row.get(4)?,
                reference: row.get(5)?,
                notes: row.get(6)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }
}
