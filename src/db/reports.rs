use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::collections::HashMap;

use super::{Database, Result};

#[derive(Debug, Clone)]
pub struct ProfitLossReport {
    pub total_income: Decimal,
    pub total_expenses: Decimal,
    pub net_profit: Decimal,
    pub income_by_item: Vec<(String, Decimal)>,
    pub expenses_by_category: Vec<(String, Decimal)>,
    pub currency: String,
}

#[derive(Debug, Clone)]
pub struct OutstandingInvoice {
    pub id: i64,
    pub invoice_number: String,
    pub client_name: String,
    pub grand_total: Decimal,
    pub amount_paid: Decimal,
    pub balance_due: Decimal,
    pub due_date: Option<NaiveDate>,
    pub days_overdue: i64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct RevenueByPeriod {
    pub period: String,
    pub income: Decimal,
    pub expenses: Decimal,
    pub net: Decimal,
}

#[derive(Debug, Clone)]
pub struct ClientStatement {
    pub client_id: i64,
    pub client_name: String,
    pub total_invoiced: Decimal,
    pub total_paid: Decimal,
    pub outstanding: Decimal,
    pub invoice_count: i64,
}

/// Parse a money column stored as a decimal string.
fn money(value: &str, field: &str) -> Result<Decimal> {
    super::parse_decimal(value, field)
}

impl Database {
    pub fn get_profit_loss(&self, start: &str, end: &str) -> Result<ProfitLossReport> {
        // Aggregate in Decimal space: the columns are decimal strings, and
        // routing them through SQLite REAL loses exactness and forces an
        // arbitrary two-decimal rounding step.
        let total_income = {
            let mut stmt = self.conn.prepare(
                "SELECT grand_total FROM invoices
                 WHERE status != 'Void' AND invoice_date >= ?1 AND invoice_date <= ?2",
            )?;
            let rows =
                stmt.query_map(rusqlite::params![start, end], |row| row.get::<_, String>(0))?;
            let mut total = Decimal::ZERO;
            for row in rows {
                total += money(&row?, "invoice grand total")?;
            }
            total
        };

        let total_expenses = {
            let mut stmt = self
                .conn
                .prepare("SELECT amount FROM expenses WHERE date >= ?1 AND date <= ?2")?;
            let rows =
                stmt.query_map(rusqlite::params![start, end], |row| row.get::<_, String>(0))?;
            let mut total = Decimal::ZERO;
            for row in rows {
                total += money(&row?, "expense amount")?;
            }
            total
        };

        // Income by item (from invoice lines)
        let income_by_item = {
            let mut stmt = self.conn.prepare(
                "SELECT il.description, il.total
                 FROM invoice_lines il
                 JOIN invoices i ON il.invoice_id = i.id
                 WHERE i.status != 'Void' AND i.invoice_date >= ?1 AND i.invoice_date <= ?2",
            )?;
            let rows = stmt.query_map(rusqlite::params![start, end], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut totals: HashMap<String, Decimal> = HashMap::new();
            for row in rows {
                let (description, total) = row?;
                *totals.entry(description).or_insert(Decimal::ZERO) +=
                    money(&total, "invoice line total")?;
            }
            let mut totals: Vec<(String, Decimal)> = totals.into_iter().collect();
            totals.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            totals
        };

        // Expenses by category
        let expenses_by_category = {
            let mut stmt = self
                .conn
                .prepare("SELECT category, amount FROM expenses WHERE date >= ?1 AND date <= ?2")?;
            let rows = stmt.query_map(rusqlite::params![start, end], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut totals: HashMap<String, Decimal> = HashMap::new();
            for row in rows {
                let (category, amount) = row?;
                *totals.entry(category).or_insert(Decimal::ZERO) +=
                    money(&amount, "expense amount")?;
            }
            let mut totals: Vec<(String, Decimal)> = totals.into_iter().collect();
            totals.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            totals
        };

        Ok(ProfitLossReport {
            total_income,
            total_expenses,
            net_profit: total_income - total_expenses,
            income_by_item,
            expenses_by_category,
            currency: String::new(),
        })
    }

    pub fn get_outstanding_invoices(&self) -> Result<Vec<OutstandingInvoice>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, invoice_number, client_name, grand_total, amount_paid, due_date, status
             FROM invoices
             WHERE status != 'Void'
             ORDER BY due_date ASC",
        )?;
        let today = chrono::Local::now().date_naive();
        let rows = stmt.query_map([], |row| {
            let due_str: String = row.get(5)?;
            let due_date = NaiveDate::parse_from_str(&due_str, "%Y-%m-%d").ok();
            let grand_total = super::decimal_cell(row, 3, "invoice grand total")?;
            let amount_paid = super::decimal_cell(row, 4, "invoice amount paid")?;
            let balance_due = (grand_total - amount_paid).max(Decimal::ZERO);
            let status_str: String = row.get(6)?;
            let days_overdue = due_date
                .filter(|due| *due < today)
                .map(|due| today.signed_duration_since(due).num_days())
                .unwrap_or(0);
            Ok(OutstandingInvoice {
                id: row.get(0)?,
                invoice_number: row.get(1)?,
                client_name: row.get(2)?,
                grand_total,
                amount_paid,
                balance_due,
                due_date,
                days_overdue,
                status: status_str,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            let invoice = row?;
            // A fully paid invoice whose stored status has not caught up yet
            // is not outstanding.
            if invoice.balance_due > Decimal::ZERO {
                result.push(invoice);
            }
        }
        Ok(result)
    }

    pub fn get_revenue_by_month(&self, months: i64) -> Result<Vec<RevenueByPeriod>> {
        let end = chrono::Local::now().date_naive();
        let start = end - chrono::Duration::days(months * 30);

        let mut income: HashMap<String, Decimal> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT strftime('%Y-%m', invoice_date), grand_total, status
                 FROM invoices WHERE invoice_date >= ?1",
            )?;
            let rows = stmt.query_map([start.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            for row in rows {
                let (month, total, status) = row?;
                if status != "Void" {
                    *income.entry(month).or_insert(Decimal::ZERO) +=
                        money(&total, "invoice line total")?;
                }
            }
        }

        let mut expenses: HashMap<String, Decimal> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT strftime('%Y-%m', date), amount
                 FROM expenses WHERE date >= ?1",
            )?;
            let rows = stmt.query_map([start.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            for row in rows {
                let (month, total) = row?;
                *expenses.entry(month).or_insert(Decimal::ZERO) += money(&total, "expense amount")?;
            }
        }

        let mut all_months: Vec<String> = income.keys().chain(expenses.keys()).cloned().collect();
        all_months.sort();
        all_months.dedup();

        let mut result = Vec::new();
        for month in all_months {
            let income = income.get(&month).copied().unwrap_or_default();
            let expenses = expenses.get(&month).copied().unwrap_or_default();
            result.push(RevenueByPeriod {
                period: month,
                income,
                expenses,
                net: income - expenses,
            });
        }

        Ok(result)
    }

    pub fn get_client_statements(&self) -> Result<Vec<ClientStatement>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.name, i.grand_total, i.amount_paid
             FROM clients c
             LEFT JOIN invoices i
                ON c.id = i.client_id AND i.status != 'Void'
             ORDER BY c.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;

        let mut statements: Vec<ClientStatement> = Vec::new();
        let mut index: HashMap<i64, usize> = HashMap::new();
        for row in rows {
            let (client_id, client_name, grand_total, amount_paid) = row?;
            let idx = *index.entry(client_id).or_insert_with(|| {
                statements.push(ClientStatement {
                    client_id,
                    client_name: client_name.clone(),
                    total_invoiced: Decimal::ZERO,
                    total_paid: Decimal::ZERO,
                    outstanding: Decimal::ZERO,
                    invoice_count: 0,
                });
                statements.len() - 1
            });
            if let Some(grand_total) = grand_total {
                let grand_total = money(&grand_total, "invoice grand total")?;
                let amount_paid = amount_paid
                    .map(|value| money(&value, "invoice amount paid"))
                    .transpose()?
                    .unwrap_or_default();
                statements[idx].total_invoiced += grand_total;
                statements[idx].total_paid += amount_paid;
                statements[idx].invoice_count += 1;
            }
        }

        for statement in &mut statements {
            statement.outstanding =
                (statement.total_invoiced - statement.total_paid).max(Decimal::ZERO);
        }

        Ok(statements)
    }
}
