use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, DbError, Result};
use crate::models::{InvoiceStatus, Payment};

/// Sum an invoice's payments in `Decimal` space so status and balance checks
/// never depend on SQLite `REAL` arithmetic.
pub(super) fn paid_total(tx: &rusqlite::Transaction<'_>, invoice_id: i64) -> Result<Decimal> {
    let mut stmt = tx.prepare("SELECT amount FROM payments WHERE invoice_id = ?1")?;
    let rows = stmt.query_map([invoice_id], |row| row.get::<_, String>(0))?;
    let mut total = Decimal::ZERO;
    for row in rows {
        total += super::parse_decimal(&row?, "payment amount")?;
    }
    Ok(total)
}

impl Database {
    pub fn insert_payment(&self, p: &Payment) -> Result<i64> {
        if p.amount <= Decimal::ZERO {
            return Err(DbError::Parse(
                "payment amount must be greater than zero".to_string(),
            ));
        }

        let tx = self.conn.unchecked_transaction()?;
        let (grand_total, status): (String, String) = tx
            .query_row(
                "SELECT grand_total, status FROM invoices WHERE id = ?1",
                [p.invoice_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|_| DbError::NotFound)?;

        if status == InvoiceStatus::Void.as_str() {
            return Err(DbError::Parse(
                "cannot record a payment against a void invoice".to_string(),
            ));
        }

        let grand_total = Decimal::from_str(&grand_total)
            .map_err(|_| DbError::Parse("the invoice total is not a valid number".to_string()))?;
        // Derive the paid total from the payment rows rather than trusting the
        // cached column, so a stale `amount_paid` cannot let a payment exceed
        // the real balance.
        let amount_paid = paid_total(&tx, p.invoice_id)?;
        let remaining = (grand_total - amount_paid).max(Decimal::ZERO);
        if p.amount > remaining {
            return Err(DbError::Parse(format!(
                "payment exceeds the remaining balance of {remaining}"
            )));
        }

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

        // Recompute from the stored payments so the invoice total can never
        // drift away from the payment rows.
        let paid = paid_total(&tx, p.invoice_id)?;
        tx.execute(
            "UPDATE invoices SET amount_paid = ?1 WHERE id = ?2",
            rusqlite::params![paid.to_string(), p.invoice_id],
        )?;

        if paid >= grand_total {
            // Remember the workflow state we are leaving so deleting this
            // payment later restores it instead of forcing the invoice to Draft.
            let remember =
                super::invoice_status::status_before_paid(InvoiceStatus::from_str(&status))
                    .is_some();
            tx.execute(
                "UPDATE invoices
                 SET status_before_paid = CASE WHEN ?2 THEN status ELSE status_before_paid END,
                     status = 'Paid'
                 WHERE id = ?1 AND status != 'Void'",
                rusqlite::params![p.invoice_id, remember],
            )?;
        }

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

    pub fn update_payment(&self, p: &Payment) -> Result<()> {
        let id = p.id.ok_or(DbError::NotFound)?;
        if p.amount <= Decimal::ZERO {
            return Err(DbError::Parse(
                "payment amount must be greater than zero".to_string(),
            ));
        }

        let tx = self.conn.unchecked_transaction()?;
        let invoice_id: i64 = tx
            .query_row(
                "SELECT invoice_id FROM payments WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .map_err(|_| DbError::NotFound)?;
        let (grand_total, status, previous, due_date): (String, String, String, String) = tx
            .query_row(
                "SELECT grand_total, status, status_before_paid, due_date
                 FROM invoices WHERE id = ?1",
                [invoice_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(|_| DbError::NotFound)?;
        if status == InvoiceStatus::Void.as_str() {
            return Err(DbError::Parse(
                "cannot edit a payment on a void invoice".to_string(),
            ));
        }
        let grand_total = super::parse_decimal(&grand_total, "invoice grand total")?;

        // Sum every other payment so the edited amount is checked against the
        // real remaining balance rather than the cached column.
        let mut other_total = Decimal::ZERO;
        {
            let mut stmt =
                tx.prepare("SELECT amount FROM payments WHERE invoice_id = ?1 AND id != ?2")?;
            let rows = stmt.query_map(rusqlite::params![invoice_id, id], |row| {
                row.get::<_, String>(0)
            })?;
            for row in rows {
                other_total += super::parse_decimal(&row?, "payment amount")?;
            }
        }
        if other_total + p.amount > grand_total {
            let remaining = (grand_total - other_total).max(Decimal::ZERO);
            return Err(DbError::Parse(format!(
                "payment exceeds the remaining balance of {remaining}"
            )));
        }

        tx.execute(
            "UPDATE payments
             SET date = ?1, amount = ?2, method = ?3, reference = ?4, notes = ?5
             WHERE id = ?6",
            rusqlite::params![
                p.date.to_string(),
                p.amount.to_string(),
                p.method,
                p.reference,
                p.notes,
                id,
            ],
        )?;

        let paid = paid_total(&tx, invoice_id)?;
        tx.execute(
            "UPDATE invoices SET amount_paid = ?1 WHERE id = ?2",
            rusqlite::params![paid.to_string(), invoice_id],
        )?;

        if grand_total > Decimal::ZERO && paid >= grand_total {
            let remember =
                super::invoice_status::status_before_paid(InvoiceStatus::from_str(&status))
                    .is_some();
            tx.execute(
                "UPDATE invoices
                 SET status_before_paid = CASE WHEN ?2 THEN status ELSE status_before_paid END,
                     status = 'Paid'
                 WHERE id = ?1 AND status != 'Void'",
                rusqlite::params![invoice_id, remember],
            )?;
        } else if let Some(restored) = super::invoice_status::status_after_payment_removed(
            InvoiceStatus::from_str(&status),
            &previous,
            paid,
            grand_total,
            NaiveDate::parse_from_str(&due_date, "%Y-%m-%d").ok(),
            chrono::Local::now().date_naive(),
        ) {
            tx.execute(
                "UPDATE invoices SET status = ?1, status_before_paid = '' WHERE id = ?2",
                rusqlite::params![restored.as_str(), invoice_id],
            )?;
        }

        super::audit::log_tx(
            &tx,
            "payment",
            Some(id),
            "updated",
            &format!("invoice {} amount {}", invoice_id, p.amount),
        )?;

        tx.commit()?;
        Ok(())
    }

    pub fn delete_payment(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let invoice_id: i64 = tx
            .query_row(
                "SELECT invoice_id FROM payments WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .map_err(|_| DbError::NotFound)?;

        tx.execute("DELETE FROM payments WHERE id = ?1", [id])?;

        let paid = paid_total(&tx, invoice_id)?;
        tx.execute(
            "UPDATE invoices SET amount_paid = ?1 WHERE id = ?2",
            rusqlite::params![paid.to_string(), invoice_id],
        )?;

        let (grand_total, status, previous, due_date): (String, String, String, String) = tx
            .query_row(
                "SELECT grand_total, status, status_before_paid, due_date
                 FROM invoices WHERE id = ?1",
                [invoice_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(|_| DbError::NotFound)?;
        let grand_total = super::parse_decimal(&grand_total, "invoice grand total")?;
        let due_date = NaiveDate::parse_from_str(&due_date, "%Y-%m-%d").ok();
        if let Some(restored) = super::invoice_status::status_after_payment_removed(
            InvoiceStatus::from_str(&status),
            &previous,
            paid,
            grand_total,
            due_date,
            chrono::Local::now().date_naive(),
        ) {
            tx.execute(
                "UPDATE invoices SET status = ?1, status_before_paid = '' WHERE id = ?2",
                rusqlite::params![restored.as_str(), invoice_id],
            )?;
        }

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
            Ok(Payment {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                date: super::date_cell(row, 2, "payment date")?,
                amount: super::decimal_cell(row, 3, "payment amount")?,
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
            Ok(Payment {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                date: super::date_cell(row, 2, "payment date")?,
                amount: super::decimal_cell(row, 3, "payment amount")?,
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
