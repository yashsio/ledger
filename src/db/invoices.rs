use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::str::FromStr;

use super::{Database, DbError, Result};
use crate::models::{DiscountType, Invoice, InvoiceLine, InvoiceStatus};

impl Database {
    pub fn insert_invoice(&self, inv: &Invoice) -> Result<i64> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO invoices (client_id, client_name, client_address, client_tax_id, invoice_date, due_date,
             invoice_number, reference, notes, currency, discount_rate, discount_type, tax_rate,
             tax_name, status, amount_paid, sub_total, discount_amount, tax_amount, grand_total)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
            rusqlite::params![
                inv.client_id,
                inv.client_name,
                inv.client_address,
                inv.client_tax_id,
                inv.invoice_date.to_string(),
                inv.due_date.map(|d| d.to_string()).unwrap_or_default(),
                inv.invoice_number,
                inv.reference,
                inv.notes,
                inv.currency,
                inv.discount_rate.to_string(),
                inv.discount_type.as_str(),
                inv.tax_rate.to_string(),
                inv.tax_name,
                inv.status.as_str(),
                inv.amount_paid.to_string(),
                inv.subtotal.to_string(),
                inv.discount_amount.to_string(),
                inv.tax_amount.to_string(),
                inv.grand_total.to_string(),
            ],
        )?;
        let invoice_id = tx.last_insert_rowid();
        for line in &inv.lines {
            tx.execute(
                "INSERT INTO invoice_lines (invoice_id, item_id, description, qty, rate, total)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                rusqlite::params![
                    invoice_id,
                    line.item_id,
                    line.description,
                    line.qty.to_string(),
                    line.rate.to_string(),
                    line.total.to_string(),
                ],
            )?;
        }
        super::audit::log_tx(
            &tx,
            "invoice",
            Some(invoice_id),
            "created",
            &format!("{} total {}", inv.invoice_number, inv.grand_total),
        )?;
        tx.commit()?;
        Ok(invoice_id)
    }

    pub fn update_invoice(&self, inv: &Invoice) -> Result<()> {
        let invoice_id = inv.id.ok_or(DbError::NotFound)?;
        // If a paid invoice is edited so its total now exceeds the recorded
        // payments, it is no longer fully paid. Reopen it instead of leaving a
        // "Paid" invoice with a balance that outstanding reports would hide.
        let mut status = inv.status;
        if status == InvoiceStatus::Paid && inv.amount_paid < inv.grand_total {
            let today = chrono::Local::now().date_naive();
            status = match inv.due_date {
                Some(due) if due < today => InvoiceStatus::Overdue,
                _ => InvoiceStatus::Sent,
            };
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE invoices SET client_id=?1, client_name=?2, client_address=?3, client_tax_id=?4,
             invoice_date=?5, due_date=?6, reference=?7, notes=?8, currency=?9,
             discount_rate=?10, discount_type=?11, tax_rate=?12, tax_name=?13, status=?14,
             amount_paid=?15, sub_total=?16, discount_amount=?17, tax_amount=?18,
             grand_total=?19 WHERE id=?20",
            rusqlite::params![
                inv.client_id,
                inv.client_name,
                inv.client_address,
                inv.client_tax_id,
                inv.invoice_date.to_string(),
                inv.due_date.map(|d| d.to_string()).unwrap_or_default(),
                inv.reference,
                inv.notes,
                inv.currency,
                inv.discount_rate.to_string(),
                inv.discount_type.as_str(),
                inv.tax_rate.to_string(),
                inv.tax_name,
                status.as_str(),
                inv.amount_paid.to_string(),
                inv.subtotal.to_string(),
                inv.discount_amount.to_string(),
                inv.tax_amount.to_string(),
                inv.grand_total.to_string(),
                invoice_id,
            ],
        )?;
        tx.execute(
            "DELETE FROM invoice_lines WHERE invoice_id = ?1",
            [invoice_id],
        )?;
        for line in &inv.lines {
            tx.execute(
                "INSERT INTO invoice_lines (invoice_id, item_id, description, qty, rate, total)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                rusqlite::params![
                    invoice_id,
                    line.item_id,
                    line.description,
                    line.qty.to_string(),
                    line.rate.to_string(),
                    line.total.to_string(),
                ],
            )?;
        }
        // A manual status change supersedes any remembered pre-payment state.
        if status != InvoiceStatus::Paid {
            tx.execute(
                "UPDATE invoices SET status_before_paid = '' WHERE id = ?1",
                [invoice_id],
            )?;
        }
        super::audit::log_tx(
            &tx,
            "invoice",
            Some(invoice_id),
            "updated",
            &format!("{} total {}", inv.invoice_number, inv.grand_total),
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_invoice(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let (number, total): (String, String) = tx
            .query_row(
                "SELECT invoice_number, grand_total FROM invoices WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|_| DbError::NotFound)?;
        tx.execute("DELETE FROM invoices WHERE id = ?1", [id])?;
        super::audit::log_tx(
            &tx,
            "invoice",
            Some(id),
            "deleted",
            &format!("{} total {}", number, total),
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn get_all_invoices(&self) -> Result<Vec<Invoice>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, client_id, client_name, client_address, client_tax_id, invoice_date, due_date,
             invoice_number, reference, notes, currency, discount_rate, discount_type,
             tax_rate, tax_name, status, amount_paid, sub_total, discount_amount,
             tax_amount, grand_total
             FROM invoices ORDER BY invoice_date DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| self.row_to_invoice(row))?;
        let mut result = Vec::new();
        for row in rows {
            let mut inv = row?;
            inv.lines = self.get_invoice_lines(inv.id.unwrap_or(0))?;
            result.push(inv);
        }
        Ok(result)
    }

    pub fn get_invoice(&self, id: i64) -> Result<Invoice> {
        let mut stmt = self.conn.prepare(
            "SELECT id, client_id, client_name, client_address, client_tax_id, invoice_date, due_date,
             invoice_number, reference, notes, currency, discount_rate, discount_type,
             tax_rate, tax_name, status, amount_paid, sub_total, discount_amount,
             tax_amount, grand_total
             FROM invoices WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map([id], |row| self.row_to_invoice(row))?;
        let mut inv = rows.next().ok_or(DbError::NotFound)??;
        inv.lines = self.get_invoice_lines(id)?;
        Ok(inv)
    }

    fn row_to_invoice(&self, row: &rusqlite::Row) -> rusqlite::Result<Invoice> {
        let date_str: String = row.get(5)?;
        let due_str: String = row.get(6)?;
        let inv = Invoice {
            id: row.get(0)?,
            client_id: row.get(1)?,
            client_name: row.get(2)?,
            client_address: row.get(3)?,
            client_tax_id: row.get(4)?,
            invoice_date: NaiveDate::parse_from_str(&date_str, "%Y-%m-%d").unwrap_or_default(),
            due_date: if due_str.is_empty() {
                None
            } else {
                NaiveDate::parse_from_str(&due_str, "%Y-%m-%d").ok()
            },
            invoice_number: row.get(7)?,
            reference: row.get(8)?,
            notes: row.get(9)?,
            currency: row.get(10)?,
            discount_rate: Decimal::from_str(&row.get::<_, String>(11)?).unwrap_or_default(),
            discount_type: DiscountType::from_str(&row.get::<_, String>(12)?),
            tax_rate: Decimal::from_str(&row.get::<_, String>(13)?).unwrap_or_default(),
            tax_name: row.get(14)?,
            status: InvoiceStatus::from_str(&row.get::<_, String>(15)?),
            amount_paid: Decimal::from_str(&row.get::<_, String>(16)?).unwrap_or_default(),
            lines: Vec::new(),
            subtotal: Decimal::from_str(&row.get::<_, String>(17)?).unwrap_or_default(),
            discount_amount: Decimal::from_str(&row.get::<_, String>(18)?).unwrap_or_default(),
            tax_amount: Decimal::from_str(&row.get::<_, String>(19)?).unwrap_or_default(),
            grand_total: Decimal::from_str(&row.get::<_, String>(20)?).unwrap_or_default(),
        };
        Ok(inv)
    }

    fn get_invoice_lines(&self, invoice_id: i64) -> Result<Vec<InvoiceLine>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, item_id, description, qty, rate, total FROM invoice_lines WHERE invoice_id = ?1",
        )?;
        let rows = stmt.query_map([invoice_id], |row| {
            Ok(InvoiceLine {
                id: row.get(0)?,
                item_id: row.get(1)?,
                description: row.get(2)?,
                qty: Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                rate: Decimal::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                total: Decimal::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn next_invoice_number(&self) -> Result<String> {
        // Look at every invoice, not just the most recent row: a custom or
        // non-`INV-` number must not hide the highest existing `INV-N` suffix.
        let mut stmt = self.conn.prepare("SELECT invoice_number FROM invoices")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut max = 0i64;
        for row in rows {
            let number = row?;
            if let Some(suffix) = number.strip_prefix("INV-") {
                if let Ok(n) = suffix.parse::<i64>() {
                    max = max.max(n);
                }
            }
        }
        Ok(format!("INV-{:03}", max.saturating_add(1)))
    }

    /// Mark issued invoices whose due date has passed as overdue.
    pub fn mark_overdue(&self, today: &str) -> Result<usize> {
        Ok(self.conn.execute(
            "UPDATE invoices SET status = 'Overdue'
             WHERE status = 'Sent' AND due_date != '' AND due_date < ?1",
            [today],
        )?)
    }
}
