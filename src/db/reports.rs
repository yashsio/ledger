use rust_decimal::Decimal;
use std::str::FromStr;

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
    pub due_date: Option<chrono::NaiveDate>,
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

impl Database {
    pub fn get_profit_loss(&self, start: &str, end: &str) -> Result<ProfitLossReport> {
        // Invoice income
        let total_income: Decimal = self.conn.query_row(
            "SELECT COALESCE(SUM(CAST(grand_total AS REAL)), 0) FROM invoices
             WHERE status != 'Void' AND invoice_date >= ?1 AND invoice_date <= ?2",
            rusqlite::params![start, end],
            |row| {
                let v: f64 = row.get(0)?;
                Ok(Decimal::from_str(&format!("{:.2}", v)).unwrap_or_default())
            },
        )?;

        // Expense total
        let total_expenses: Decimal = self.conn.query_row(
            "SELECT COALESCE(SUM(CAST(amount AS REAL)), 0) FROM expenses
             WHERE date >= ?1 AND date <= ?2",
            rusqlite::params![start, end],
            |row| {
                let v: f64 = row.get(0)?;
                Ok(Decimal::from_str(&format!("{:.2}", v)).unwrap_or_default())
            },
        )?;

        // Income by item (from invoice lines)
        let mut stmt = self.conn.prepare(
            "SELECT il.description, SUM(CAST(il.total AS REAL)) as item_total
             FROM invoice_lines il
             JOIN invoices i ON il.invoice_id = i.id
             WHERE i.status != 'Void' AND i.invoice_date >= ?1 AND i.invoice_date <= ?2
             GROUP BY il.description ORDER BY item_total DESC",
        )?;
        let income_by_item: Vec<(String, Decimal)> = stmt
            .query_map(rusqlite::params![start, end], |row| {
                Ok((
                    row.get(0)?,
                    Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(1)?)).unwrap_or_default(),
                ))
            })?
            .filter_map(|r| r.ok())
            .collect();

        // Expenses by category
        let mut stmt = self.conn.prepare(
            "SELECT category, SUM(CAST(amount AS REAL)) as cat_total
             FROM expenses WHERE date >= ?1 AND date <= ?2
             GROUP BY category ORDER BY cat_total DESC",
        )?;
        let expenses_by_category: Vec<(String, Decimal)> = stmt
            .query_map(rusqlite::params![start, end], |row| {
                Ok((
                    row.get(0)?,
                    Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(1)?)).unwrap_or_default(),
                ))
            })?
            .filter_map(|r| r.ok())
            .collect();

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
            "SELECT id, invoice_number, client_name, grand_total, amount_paid, due_date, status,
             CAST(grand_total AS REAL) - CAST(amount_paid AS REAL) as balance
             FROM invoices
             WHERE status NOT IN ('Paid', 'Void')
             ORDER BY due_date ASC",
        )?;
        let today = chrono::Local::now().date_naive();
        let rows = stmt.query_map([], |row| {
            let due_str: String = row.get(5)?;
            let due_date = NaiveDate::parse_from_str(&due_str, "%Y-%m-%d").ok();
            let grand_total: Decimal =
                Decimal::from_str(&row.get::<_, String>(3)?).unwrap_or_default();
            let amount_paid: Decimal =
                Decimal::from_str(&row.get::<_, String>(4)?).unwrap_or_default();
            let balance: Decimal =
                Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(7)?)).unwrap_or_default();
            let status_str: String = row.get(6)?;
            let days_overdue =
                if status_str == "Overdue" || (due_date.is_some() && due_date.unwrap() < today) {
                    today
                        .signed_duration_since(due_date.unwrap_or(today))
                        .num_days()
                } else {
                    0
                };
            Ok(OutstandingInvoice {
                id: row.get(0)?,
                invoice_number: row.get(1)?,
                client_name: row.get(2)?,
                grand_total,
                amount_paid,
                balance_due: balance,
                due_date,
                days_overdue,
                status: status_str,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_revenue_by_month(&self, months: i64) -> Result<Vec<RevenueByPeriod>> {
        let end = chrono::Local::now().date_naive();
        let start = end - chrono::Duration::days(months * 30);

        let mut stmt = self.conn.prepare(
            "SELECT strftime('%Y-%m', invoice_date) as month,
                    SUM(CASE WHEN status != 'Void' THEN CAST(grand_total AS REAL) ELSE 0 END) as income
             FROM invoices WHERE invoice_date >= ?1
             GROUP BY month ORDER BY month",
        )?;
        let invoice_data: std::collections::HashMap<String, Decimal> = stmt
            .query_map([start.to_string()], |row| {
                Ok((
                    row.get(0)?,
                    Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(1)?)).unwrap_or_default(),
                ))
            })?
            .filter_map(|r| r.ok())
            .collect();

        let mut stmt = self.conn.prepare(
            "SELECT strftime('%Y-%m', date) as month,
                    SUM(CAST(amount AS REAL)) as expenses
             FROM expenses WHERE date >= ?1
             GROUP BY month ORDER BY month",
        )?;
        let expense_data: std::collections::HashMap<String, Decimal> = stmt
            .query_map([start.to_string()], |row| {
                Ok((
                    row.get(0)?,
                    Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(1)?)).unwrap_or_default(),
                ))
            })?
            .filter_map(|r| r.ok())
            .collect();

        let mut all_months: Vec<String> = invoice_data
            .keys()
            .chain(expense_data.keys())
            .cloned()
            .collect();
        all_months.sort();
        all_months.dedup();

        let mut result = Vec::new();
        for month in all_months {
            let income = invoice_data.get(&month).copied().unwrap_or_default();
            let expenses = expense_data.get(&month).copied().unwrap_or_default();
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
            "SELECT c.id, c.name,
                    COALESCE(SUM(CAST(i.grand_total AS REAL)), 0) as total_invoiced,
                    COALESCE(SUM(CAST(i.amount_paid AS REAL)), 0) as total_paid,
                    COUNT(i.id) as invoice_count
             FROM clients c
             LEFT JOIN invoices i ON c.id = i.client_id AND i.status != 'Void'
             GROUP BY c.id
             ORDER BY total_invoiced DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let total_invoiced: Decimal =
                Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(2)?)).unwrap_or_default();
            let total_paid: Decimal =
                Decimal::from_str(&format!("{:.2}", row.get::<_, f64>(3)?)).unwrap_or_default();
            Ok(ClientStatement {
                client_id: row.get(0)?,
                client_name: row.get(1)?,
                total_invoiced,
                total_paid,
                outstanding: total_invoiced - total_paid,
                invoice_count: row.get(4)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }
}

use chrono::NaiveDate;
