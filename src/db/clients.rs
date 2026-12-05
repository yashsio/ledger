use super::{Database, DbError, Result};
use crate::models::Client;

impl Database {
    pub fn insert_client(&self, c: &Client) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO clients (name, email, phone, address, tax_id, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![c.name, c.email, c.phone, c.address, c.tax_id, c.notes],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_client(&self, c: &Client) -> Result<()> {
        let id = c.id.ok_or(DbError::NotFound)?;
        let rows = self.conn.execute(
            "UPDATE clients SET name=?1, email=?2, phone=?3, address=?4, tax_id=?5, notes=?6 WHERE id=?7",
            rusqlite::params![c.name, c.email, c.phone, c.address, c.tax_id, c.notes, id],
        )?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn delete_client(&self, id: i64) -> Result<()> {
        let linked: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM invoices WHERE client_id = ?1",
            [id],
            |row| row.get(0),
        )?;
        if linked > 0 {
            return Err(DbError::Parse(format!(
                "this client still has {linked} linked invoice(s); reassign or delete them first"
            )));
        }
        let rows = self
            .conn
            .execute("DELETE FROM clients WHERE id = ?1", [id])?;
        if rows == 0 {
            return Err(DbError::NotFound);
        }
        Ok(())
    }

    pub fn get_all_clients(&self) -> Result<Vec<Client>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, email, phone, address, tax_id, notes, created_at FROM clients ORDER BY name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Client {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                phone: row.get(3)?,
                address: row.get(4)?,
                tax_id: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_client(&self, id: i64) -> Result<Client> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, email, phone, address, tax_id, notes, created_at FROM clients WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map([id], |row| {
            Ok(Client {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                phone: row.get(3)?,
                address: row.get(4)?,
                tax_id: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        rows.next().ok_or(DbError::NotFound)?.map_err(|e| e.into())
    }

    pub fn search_clients(&self, query: &str) -> Result<Vec<Client>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, name, email, phone, address, tax_id, notes, created_at FROM clients
             WHERE name LIKE ?1 OR email LIKE ?1 OR phone LIKE ?1
             ORDER BY name",
        )?;
        let rows = stmt.query_map([&pattern], |row| {
            Ok(Client {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                phone: row.get(3)?,
                address: row.get(4)?,
                tax_id: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_client_outstanding_balance(
        &self,
        client_id: i64,
        _currency: &str,
    ) -> Result<rust_decimal::Decimal> {
        let mut stmt = self.conn.prepare(
            "SELECT grand_total, amount_paid FROM invoices
             WHERE client_id = ?1 AND status NOT IN ('Draft', 'Void')",
        )?;
        let mut total_owed = rust_decimal::Decimal::ZERO;
        let rows = stmt.query_map([client_id], |row| {
            let grand_total: String = row.get(0)?;
            let amount_paid: String = row.get(1)?;
            Ok((grand_total, amount_paid))
        })?;
        for row in rows {
            let (gt, ap) = row?;
            let gt = super::parse_decimal(&gt, "invoice grand total")?;
            let ap = super::parse_decimal(&ap, "invoice amount paid")?;
            total_owed += (gt - ap).max(rust_decimal::Decimal::ZERO);
        }
        Ok(total_owed)
    }
}
