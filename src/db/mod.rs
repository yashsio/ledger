pub mod audit;
pub mod backup;
pub mod clients;
pub mod expenses;
pub mod invoices;
pub mod items;
pub mod payments;
pub mod recovery;
pub mod reports;
pub mod settings;

use rusqlite::Connection;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("Crypto error: {0}")]
    Crypto(String),
    #[error("Not found")]
    NotFound,
}

pub type Result<T> = std::result::Result<T, DbError>;

/// Current schema version, tracked with SQLite's `PRAGMA user_version`.
pub const SCHEMA_VERSION: i32 = 3;

pub struct Database {
    pub conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if path != Path::new(":memory:") {
            crate::utils::create_private_file(path)?;
        }
        let conn = Connection::open(path)?;
        // Tighten permissions before the migration writes anything.
        crate::utils::restrict_file(path);
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;
             PRAGMA busy_timeout=5000;",
        )?;
        let mut db = Self { conn };
        db.migrate()?;
        db.restrict_storage_permissions(path);
        Ok(db)
    }

    /// Open a SQLCipher-encrypted database, verifying the passphrase.
    pub fn open_with_key(path: &Path, key: &str) -> Result<Self> {
        if path != Path::new(":memory:") {
            // Never create a file here: a wrong path or missing database must
            // not leave an empty file that looks like data loss.
            if !path.exists() {
                return Err(DbError::NotFound);
            }
            crate::utils::restrict_file(path);
        }
        let conn = Connection::open(path)?;
        Self::apply_key(&conn, key)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;
             PRAGMA busy_timeout=5000;",
        )?;
        let mut db = Self { conn };
        db.migrate()?;
        db.restrict_storage_permissions(path);
        Ok(db)
    }

    /// Apply and verify a SQLCipher passphrase on an open connection.
    pub(crate) fn apply_key(conn: &Connection, key: &str) -> Result<()> {
        let escaped = key.replace('\'', "''");
        conn.execute_batch(&format!("PRAGMA key = '{escaped}';"))?;
        // Any read forces SQLCipher to derive and validate the key.
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| {
            row.get::<_, i64>(0)
        })?;
        Ok(())
    }

    /// True when the file on disk is not a plaintext SQLite database.
    pub fn is_encrypted(path: &Path) -> bool {
        use std::io::Read;
        let mut header = [0u8; 16];
        match std::fs::File::open(path).and_then(|mut file| file.read_exact(&mut header)) {
            Ok(()) => header != *b"SQLite format 3\0",
            Err(_) => false,
        }
    }

    /// Write an encrypted copy of this database to `target`.
    pub fn export_encrypted(&self, target: &Path, key: &str) -> Result<()> {
        if target.exists() {
            std::fs::remove_file(target)?;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
            crate::utils::restrict_dir(parent);
        }
        let path = target.to_string_lossy().replace('\'', "''");
        let key = key.replace('\'', "''");
        self.conn.execute_batch(&format!(
            "ATTACH DATABASE '{path}' AS encrypted KEY '{key}';
             SELECT sqlcipher_export('encrypted');
             DETACH DATABASE encrypted;"
        ))?;
        crate::utils::restrict_file(target);
        Ok(())
    }

    /// Determine the schema version recorded in this database.
    pub fn schema_version(&self) -> Result<i32> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    /// Tighten permissions on the database and its WAL sidecar files.
    fn restrict_storage_permissions(&self, path: &Path) {
        if path == Path::new(":memory:") {
            return;
        }
        crate::utils::restrict_file(path);
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{}", path.display(), suffix));
            if sidecar.exists() {
                crate::utils::restrict_file(&sidecar);
            }
        }
    }

    fn migrate(&mut self) -> Result<()> {
        // Refuse to open a database written by a newer release: running old
        // code against a newer schema risks silent data loss.
        let current = self.schema_version()?;
        if current > SCHEMA_VERSION {
            return Err(DbError::Parse(format!(
                "database schema v{current} is newer than this release supports (v{SCHEMA_VERSION})"
            )));
        }

        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clients (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                name        TEXT NOT NULL,
                email       TEXT NOT NULL DEFAULT '',
                phone       TEXT NOT NULL DEFAULT '',
                address     TEXT NOT NULL DEFAULT '',
                tax_id      TEXT NOT NULL DEFAULT '',
                notes       TEXT NOT NULL DEFAULT '',
                created_at  TEXT NOT NULL DEFAULT (date('now'))
            );

            CREATE TABLE IF NOT EXISTS items (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                name        TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                unit_price  TEXT NOT NULL DEFAULT '0',
                tax_rate    TEXT NOT NULL DEFAULT '0',
                unit        TEXT NOT NULL DEFAULT 'unit',
                is_active   INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS invoices (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                client_id       INTEGER REFERENCES clients(id) ON DELETE SET NULL,
                client_name     TEXT NOT NULL DEFAULT '',
                client_address  TEXT NOT NULL DEFAULT '',
                client_tax_id   TEXT NOT NULL DEFAULT '',
                invoice_date    TEXT NOT NULL,
                due_date        TEXT NOT NULL DEFAULT '',
                invoice_number  TEXT NOT NULL UNIQUE,
                reference       TEXT NOT NULL DEFAULT '',
                notes           TEXT NOT NULL DEFAULT '',
                currency        TEXT NOT NULL DEFAULT '$',
                discount_rate   TEXT NOT NULL DEFAULT '0',
                discount_type   TEXT NOT NULL DEFAULT '',
                tax_rate        TEXT NOT NULL DEFAULT '0',
                tax_name        TEXT NOT NULL DEFAULT 'Tax',
                status          TEXT NOT NULL DEFAULT 'Draft',
                status_before_paid TEXT NOT NULL DEFAULT '',
                amount_paid     TEXT NOT NULL DEFAULT '0',
                sub_total       TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                tax_amount      TEXT NOT NULL DEFAULT '0',
                grand_total     TEXT NOT NULL DEFAULT '0'
            );

            CREATE TABLE IF NOT EXISTS invoice_lines (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                item_id     INTEGER REFERENCES items(id) ON DELETE SET NULL,
                description TEXT    NOT NULL,
                qty         TEXT    NOT NULL,
                rate        TEXT    NOT NULL,
                total       TEXT    NOT NULL
            );

            CREATE TABLE IF NOT EXISTS payments (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
                date        TEXT NOT NULL,
                amount      TEXT NOT NULL,
                method      TEXT NOT NULL DEFAULT 'Cash',
                reference   TEXT NOT NULL DEFAULT '',
                notes       TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS expenses (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                date        TEXT NOT NULL,
                category    TEXT NOT NULL DEFAULT 'General',
                description TEXT NOT NULL,
                vendor      TEXT NOT NULL DEFAULT '',
                amount      TEXT NOT NULL,
                reference   TEXT NOT NULL DEFAULT '',
                notes       TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS audit_log (
                id         INTEGER PRIMARY KEY AUTOINCREMENT,
                entity     TEXT NOT NULL,
                entity_id  INTEGER,
                action     TEXT NOT NULL,
                details    TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_audit_log_created
                ON audit_log(created_at DESC);

            CREATE TRIGGER IF NOT EXISTS audit_log_no_update
                BEFORE UPDATE ON audit_log
            BEGIN
                SELECT RAISE(ABORT, 'audit log is append-only');
            END;

            CREATE TRIGGER IF NOT EXISTS audit_log_no_delete
                BEFORE DELETE ON audit_log
            BEGIN
                SELECT RAISE(ABORT, 'audit log is append-only');
            END;",
        )?;

        // Migration: add amount_paid to existing invoices if missing
        let has_amount_paid: bool = self
            .conn
            .prepare("PRAGMA table_info(invoices)")
            .and_then(|mut stmt| {
                let rows = stmt.query_map([], |row| {
                    let name: String = row.get(1)?;
                    Ok(name)
                })?;
                for row in rows {
                    if row? == "amount_paid" {
                        return Ok(true);
                    }
                }
                Ok(false)
            })
            .unwrap_or(false);

        if !has_amount_paid {
            self.conn.execute_batch(
                "ALTER TABLE invoices ADD COLUMN amount_paid TEXT NOT NULL DEFAULT '0';
                 ALTER TABLE invoices ADD COLUMN client_id INTEGER REFERENCES clients(id) ON DELETE SET NULL;
                 ALTER TABLE invoices ADD COLUMN status TEXT NOT NULL DEFAULT 'Unpaid';"
            ).ok();
        }

        // Migration: richer contact, tax, and reference details on existing DBs.
        self.ensure_column("clients", "tax_id", "tax_id TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column(
            "invoices",
            "client_tax_id",
            "client_tax_id TEXT NOT NULL DEFAULT ''",
        )?;
        self.ensure_column(
            "invoices",
            "reference",
            "reference TEXT NOT NULL DEFAULT ''",
        )?;
        self.ensure_column(
            "invoices",
            "status_before_paid",
            "status_before_paid TEXT NOT NULL DEFAULT ''",
        )?;

        // Record the schema version once all migrations have been applied.
        self.conn
            .execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))?;

        Ok(())
    }

    fn ensure_column(&self, table: &str, column: &str, definition: &str) -> Result<()> {
        let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let names = stmt.query_map([], |row| row.get::<_, String>(1))?;
        let mut exists = false;
        for name in names {
            if name? == column {
                exists = true;
                break;
            }
        }
        if !exists {
            self.conn
                .execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {definition}"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;
    use rust_decimal::Decimal;
    use std::path::PathBuf;

    fn test_db() -> Database {
        let path = PathBuf::from(":memory:");
        Database::open(&path).expect("Failed to create in-memory test DB")
    }

    // ===== CLIENT TESTS =====

    #[test]
    fn test_insert_and_get_client() {
        let db = test_db();
        let mut client = Client::new();
        client.name = "Acme Corp".to_string();
        client.email = "acme@example.com".to_string();
        client.phone = "555-0100".to_string();

        let id = db.insert_client(&client).unwrap();
        assert!(id > 0);

        let fetched = db.get_client(id).unwrap();
        assert_eq!(fetched.name, "Acme Corp");
        assert_eq!(fetched.email, "acme@example.com");
        assert_eq!(fetched.phone, "555-0100");
    }

    #[test]
    fn test_update_client() {
        let db = test_db();
        let mut client = Client::new();
        client.name = "Old Name".to_string();
        let id = db.insert_client(&client).unwrap();

        client.id = Some(id);
        client.name = "New Name".to_string();
        client.email = "new@example.com".to_string();
        db.update_client(&client).unwrap();

        let fetched = db.get_client(id).unwrap();
        assert_eq!(fetched.name, "New Name");
        assert_eq!(fetched.email, "new@example.com");
    }

    #[test]
    fn test_delete_client() {
        let db = test_db();
        let mut client = Client::new();
        client.name = "To Delete".to_string();
        let id = db.insert_client(&client).unwrap();

        db.delete_client(id).unwrap();
        let result = db.get_client(id);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_all_clients() {
        let db = test_db();
        for i in 0..5 {
            let mut c = Client::new();
            c.name = format!("Client {}", i);
            db.insert_client(&c).unwrap();
        }
        let clients = db.get_all_clients().unwrap();
        assert_eq!(clients.len(), 5);
    }

    #[test]
    fn test_search_clients() {
        let db = test_db();
        let mut c1 = Client::new();
        c1.name = "Acme Corp".to_string();
        c1.email = "acme@test.com".to_string();
        db.insert_client(&c1).unwrap();

        let mut c2 = Client::new();
        c2.name = "Beta Inc".to_string();
        c2.phone = "555-beta".to_string();
        db.insert_client(&c2).unwrap();

        let results = db.search_clients("acme").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Acme Corp");

        let results = db.search_clients("555").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Beta Inc");
    }

    #[test]
    fn test_client_not_found() {
        let db = test_db();
        let result = db.get_client(999);
        assert!(result.is_err());
    }

    // ===== ITEM TESTS =====

    #[test]
    fn test_insert_and_get_item() {
        let db = test_db();
        let mut item = Item::new();
        item.name = "Widget".to_string();
        item.unit_price = Decimal::from(25);
        item.tax_rate = Decimal::from(10);

        let id = db.insert_item(&item).unwrap();
        assert!(id > 0);

        let items = db.get_all_items().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "Widget");
        assert_eq!(items[0].unit_price, Decimal::from(25));
    }

    #[test]
    fn test_update_item() {
        let db = test_db();
        let mut item = Item::new();
        item.name = "Widget".to_string();
        item.unit_price = Decimal::from(10);
        let id = db.insert_item(&item).unwrap();

        item.id = Some(id);
        item.name = "Super Widget".to_string();
        item.unit_price = Decimal::from(50);
        db.update_item(&item).unwrap();

        let items = db.get_all_items().unwrap();
        assert_eq!(items[0].name, "Super Widget");
        assert_eq!(items[0].unit_price, Decimal::from(50));
    }

    #[test]
    fn test_delete_item() {
        let db = test_db();
        let mut item = Item::new();
        item.name = "To Delete".to_string();
        let id = db.insert_item(&item).unwrap();

        db.delete_item(id).unwrap();
        let items = db.get_all_items().unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn test_get_active_items() {
        let db = test_db();
        let mut item1 = Item::new();
        item1.name = "Active".to_string();
        item1.is_active = true;
        db.insert_item(&item1).unwrap();

        let mut item2 = Item::new();
        item2.name = "Inactive".to_string();
        item2.is_active = false;
        db.insert_item(&item2).unwrap();

        let active = db.get_active_items().unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].name, "Active");
    }

    // ===== EXPENSE TESTS =====

    #[test]
    fn test_insert_and_get_expense() {
        let db = test_db();
        let mut expense = Expense::new();
        expense.description = "Office rent".to_string();
        expense.amount = Decimal::from(1500);
        expense.category = "Rent".to_string();

        let id = db.insert_expense(&expense).unwrap();
        assert!(id > 0);

        let expenses = db.get_all_expenses().unwrap();
        assert_eq!(expenses.len(), 1);
        assert_eq!(expenses[0].description, "Office rent");
        assert_eq!(expenses[0].amount, Decimal::from(1500));
    }

    #[test]
    fn test_update_expense() {
        let db = test_db();
        let mut expense = Expense::new();
        expense.description = "Old description".to_string();
        expense.amount = Decimal::from(100);
        let id = db.insert_expense(&expense).unwrap();

        expense.id = Some(id);
        expense.description = "Updated description".to_string();
        expense.amount = Decimal::from(200);
        db.update_expense(&expense).unwrap();

        let expenses = db.get_all_expenses().unwrap();
        assert_eq!(expenses[0].description, "Updated description");
        assert_eq!(expenses[0].amount, Decimal::from(200));
    }

    #[test]
    fn test_delete_expense() {
        let db = test_db();
        let mut expense = Expense::new();
        expense.description = "To delete".to_string();
        let id = db.insert_expense(&expense).unwrap();

        db.delete_expense(id).unwrap();
        let expenses = db.get_all_expenses().unwrap();
        assert!(expenses.is_empty());
    }

    #[test]
    fn test_search_expenses() {
        let db = test_db();
        let mut e1 = Expense::new();
        e1.description = "Cloud hosting".to_string();
        e1.vendor = "AWS".to_string();
        db.insert_expense(&e1).unwrap();

        let mut e2 = Expense::new();
        e2.description = "Office supplies".to_string();
        e2.vendor = "Staples".to_string();
        db.insert_expense(&e2).unwrap();

        let results = db.search_expenses("AWS").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].description, "Cloud hosting");
    }

    #[test]
    fn test_expenses_by_category_sums_decimal_amounts() {
        let db = test_db();
        for (category, amount) in [("Travel", "10.10"), ("Travel", "0.20"), ("Office", "5.05")] {
            let mut expense = Expense::new();
            expense.category = category.to_string();
            expense.description = "Expense".to_string();
            expense.amount = amount.parse().unwrap();
            db.insert_expense(&expense).unwrap();
        }

        let totals = db.get_expenses_by_category().unwrap();
        assert_eq!(totals[0].0, "Travel");
        assert_eq!(totals[0].1, "10.30".parse::<Decimal>().unwrap());
        assert_eq!(totals[1].0, "Office");
        assert_eq!(totals[1].1, "5.05".parse::<Decimal>().unwrap());
    }

    // ===== INVOICE TESTS =====

    #[test]
    fn test_insert_and_get_invoice() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::from(10),
            "Tax".to_string(),
        );
        inv.client_name = "Test Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::from(2),
            Decimal::from(100),
        ));
        inv.compute_totals();

        let id = db.insert_invoice(&inv).unwrap();
        let fetched = db.get_invoice(id).unwrap();

        assert_eq!(fetched.client_name, "Test Client");
        assert_eq!(fetched.lines.len(), 1);
        assert_eq!(fetched.lines[0].description, "Service");
        assert_eq!(fetched.grand_total, Decimal::from(220)); // 200 + 10% tax
    }

    #[test]
    fn test_update_invoice() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client A".to_string();
        inv.lines.push(InvoiceLine::new(
            "Item".to_string(),
            Decimal::ONE,
            Decimal::from(50),
        ));
        inv.compute_totals();
        let id = db.insert_invoice(&inv).unwrap();

        inv.id = Some(id);
        inv.client_name = "Client B".to_string();
        inv.lines[0].qty = Decimal::from(3);
        inv.lines[0].total = inv.lines[0].qty * inv.lines[0].rate;
        inv.compute_totals();
        db.update_invoice(&inv).unwrap();

        let fetched = db.get_invoice(id).unwrap();
        assert_eq!(fetched.client_name, "Client B");
        assert_eq!(fetched.lines[0].qty, Decimal::from(3));
        assert_eq!(fetched.grand_total, Decimal::from(150));
    }

    #[test]
    fn test_delete_invoice() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Item".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let id = db.insert_invoice(&inv).unwrap();

        db.delete_invoice(id).unwrap();
        let result = db.get_invoice(id);
        assert!(result.is_err());
    }

    #[test]
    fn test_next_invoice_number() {
        let db = test_db();
        let num = db.next_invoice_number().unwrap();
        assert_eq!(num, "INV-001");

        let mut inv = Invoice::new(num, "$".to_string(), Decimal::ZERO, "Tax".to_string());
        inv.client_name = "Test".to_string();
        inv.lines.push(InvoiceLine::new(
            "Item".to_string(),
            Decimal::ONE,
            Decimal::from(10),
        ));
        inv.compute_totals();
        db.insert_invoice(&inv).unwrap();

        let next_num = db.next_invoice_number().unwrap();
        assert_eq!(next_num, "INV-002");
    }

    #[test]
    fn test_next_invoice_number_uses_highest_suffix() {
        let db = test_db();
        for number in ["INV-002", "INV-010", "CUSTOM-999"] {
            let mut inv = Invoice::new(
                number.to_string(),
                "$".to_string(),
                Decimal::ZERO,
                "Tax".to_string(),
            );
            inv.client_name = "Client".to_string();
            inv.lines.push(InvoiceLine::new(
                "Item".to_string(),
                Decimal::ONE,
                Decimal::from(10),
            ));
            inv.compute_totals();
            db.insert_invoice(&inv).unwrap();
        }

        // A later row with a non-INV number must not hide INV-010.
        assert_eq!(db.next_invoice_number().unwrap(), "INV-011");
    }

    // ===== PAYMENT TESTS =====

    #[test]
    fn test_insert_payment_updates_amount_paid() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(60);
        db.insert_payment(&payment).unwrap();

        let fetched = db.get_invoice(inv_id).unwrap();
        assert_eq!(fetched.amount_paid, Decimal::from(60));
        assert_eq!(fetched.status, InvoiceStatus::Draft); // Not fully paid yet
    }

    #[test]
    fn test_payment_auto_marks_paid() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(100);
        db.insert_payment(&payment).unwrap();

        let fetched = db.get_invoice(inv_id).unwrap();
        assert_eq!(fetched.amount_paid, Decimal::from(100));
        assert_eq!(fetched.status, InvoiceStatus::Paid);
    }

    #[test]
    fn test_delete_payment_recalculates() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(100);
        let pay_id = db.insert_payment(&payment).unwrap();

        // Verify paid
        let fetched = db.get_invoice(inv_id).unwrap();
        assert_eq!(fetched.status, InvoiceStatus::Paid);

        // Delete payment
        db.delete_payment(pay_id).unwrap();

        let fetched = db.get_invoice(inv_id).unwrap();
        assert_eq!(fetched.amount_paid, Decimal::ZERO);
    }

    #[test]
    fn test_delete_payment_restores_previous_status() {
        let db = test_db();
        for (number, status) in [
            ("INV-SENT", InvoiceStatus::Sent),
            ("INV-OVERDUE", InvoiceStatus::Overdue),
        ] {
            let mut inv = Invoice::new(
                number.to_string(),
                "$".to_string(),
                Decimal::ZERO,
                "Tax".to_string(),
            );
            inv.client_name = "Client".to_string();
            inv.status = status;
            inv.lines.push(InvoiceLine::new(
                "Service".to_string(),
                Decimal::ONE,
                Decimal::from(100),
            ));
            inv.compute_totals();
            let inv_id = db.insert_invoice(&inv).unwrap();

            let mut payment = Payment::new(inv_id);
            payment.amount = Decimal::from(100);
            let pay_id = db.insert_payment(&payment).unwrap();
            assert_eq!(db.get_invoice(inv_id).unwrap().status, InvoiceStatus::Paid);

            db.delete_payment(pay_id).unwrap();
            assert_eq!(db.get_invoice(inv_id).unwrap().status, status);
        }
    }

    #[test]
    fn test_editing_paid_invoice_reopens_when_underpaid() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-EDIT".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.due_date = Some(chrono::Local::now().date_naive() + chrono::Duration::days(7));
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        inv.status = InvoiceStatus::Paid;
        inv.amount_paid = Decimal::from(100);
        let inv_id = db.insert_invoice(&inv).unwrap();

        // Increase the total while keeping the old payment, so it is no
        // longer fully paid.
        let mut edited = db.get_invoice(inv_id).unwrap();
        edited.lines[0].qty = Decimal::from(2);
        edited.lines[0].total = Decimal::from(200);
        edited.compute_totals();
        db.update_invoice(&edited).unwrap();

        assert_eq!(db.get_invoice(inv_id).unwrap().status, InvoiceStatus::Sent);
    }

    #[test]
    fn test_outstanding_includes_paid_invoice_with_balance() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-PARTIAL".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        // A manually marked paid invoice that still owes money must stay
        // visible in the outstanding report.
        inv.status = InvoiceStatus::Paid;
        inv.amount_paid = Decimal::from(40);
        db.insert_invoice(&inv).unwrap();

        let outstanding = db.get_outstanding_invoices().unwrap();
        assert_eq!(outstanding.len(), 1);
        assert_eq!(outstanding[0].balance_due, Decimal::from(60));
    }

    #[test]
    fn test_payment_cannot_exceed_balance_or_target_void() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-LIMIT".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut too_much = Payment::new(inv_id);
        too_much.amount = Decimal::from(101);
        assert!(db.insert_payment(&too_much).is_err());

        let mut inv = db.get_invoice(inv_id).unwrap();
        inv.status = InvoiceStatus::Void;
        db.update_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(10);
        assert!(db.insert_payment(&payment).is_err());
    }

    #[test]
    fn test_get_payments_for_invoice() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Item".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut p1 = Payment::new(inv_id);
        p1.amount = Decimal::from(50);
        db.insert_payment(&p1).unwrap();

        let mut p2 = Payment::new(inv_id);
        p2.amount = Decimal::from(30);
        db.insert_payment(&p2).unwrap();

        let payments = db.get_payments_for_invoice(inv_id).unwrap();
        assert_eq!(payments.len(), 2);
    }

    // ===== SETTINGS TESTS =====

    #[test]
    fn test_save_and_get_settings() {
        let db = test_db();
        let settings = Settings {
            company_name: "My Company".to_string(),
            default_currency: "EUR".to_string(),
            default_tax_rate: Decimal::from(20),
            ..Settings::default()
        };

        db.save_settings(&settings).unwrap();
        let fetched = db.get_settings().unwrap();

        assert_eq!(fetched.company_name, "My Company");
        assert_eq!(fetched.default_currency, "EUR");
        assert_eq!(fetched.default_tax_rate, Decimal::from(20));
    }

    #[test]
    fn test_settings_default_values() {
        let db = test_db();
        let settings = db.get_settings().unwrap();
        assert_eq!(settings.default_currency, "$");
        assert_eq!(settings.default_tax_rate, Decimal::ZERO);
        assert_eq!(settings.default_tax_name, "Tax");
    }

    // ===== REPORT TESTS =====

    #[test]
    fn test_profit_loss_report() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.invoice_date = chrono::Local::now().date_naive();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(500),
        ));
        inv.compute_totals();
        db.insert_invoice(&inv).unwrap();

        let mut expense = Expense::new();
        expense.description = "Rent".to_string();
        expense.amount = Decimal::from(200);
        expense.date = chrono::Local::now().date_naive();
        db.insert_expense(&expense).unwrap();

        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let year_ago = (chrono::Local::now() - chrono::Duration::days(365))
            .format("%Y-%m-%d")
            .to_string();

        let report = db.get_profit_loss(&year_ago, &today).unwrap();
        assert_eq!(report.total_income, Decimal::from(500));
        assert_eq!(report.total_expenses, Decimal::from(200));
        assert_eq!(report.net_profit, Decimal::from(300));
    }

    #[test]
    fn test_outstanding_invoices() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(30);
        db.insert_payment(&payment).unwrap();

        let outstanding = db.get_outstanding_invoices().unwrap();
        assert_eq!(outstanding.len(), 1);
        assert_eq!(outstanding[0].balance_due, Decimal::from(70));
    }

    // ===== CLIENT OUTSTANDING BALANCE =====

    #[test]
    fn test_client_outstanding_balance() {
        let db = test_db();
        let mut client = Client::new();
        client.name = "Client".to_string();
        let client_id = db.insert_client(&client).unwrap();

        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_id = Some(client_id);
        inv.client_name = "Client".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(200),
        ));
        inv.compute_totals();
        let inv_id = db.insert_invoice(&inv).unwrap();

        let mut payment = Payment::new(inv_id);
        payment.amount = Decimal::from(50);
        db.insert_payment(&payment).unwrap();

        let balance = db.get_client_outstanding_balance(client_id, "$").unwrap();
        assert_eq!(balance, Decimal::from(150));
    }

    // ===== EDGE CASE TESTS =====

    #[test]
    fn test_delete_nonexistent_client() {
        let db = test_db();
        let result = db.delete_client(999);
        assert!(result.is_err());
    }

    #[test]
    fn test_update_nonexistent_client() {
        let db = test_db();
        let mut client = Client::new();
        client.id = Some(999);
        client.name = "Ghost".to_string();
        let result = db.update_client(&client);
        assert!(result.is_err());
    }

    #[test]
    fn test_insert_invoice_without_lines() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.compute_totals();
        let id = db.insert_invoice(&inv).unwrap();

        let fetched = db.get_invoice(id).unwrap();
        assert!(fetched.lines.is_empty());
        assert_eq!(fetched.grand_total, Decimal::ZERO);
    }

    // ===== DATA INTEGRITY =====

    #[test]
    fn test_encrypted_database_round_trips() {
        let dir =
            std::env::temp_dir().join(format!("ledger-encryption-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let plain_path = dir.join("plain.db");
        let encrypted_path = dir.join("encrypted.db");

        {
            let db = Database::open(&plain_path).unwrap();
            let mut client = Client::new();
            client.name = "Secret Co".to_string();
            db.insert_client(&client).unwrap();
            db.export_encrypted(&encrypted_path, "correct horse battery staple")
                .unwrap();
        }

        assert!(Database::is_encrypted(&encrypted_path));
        assert!(!Database::is_encrypted(&plain_path));
        assert!(Database::open(&encrypted_path).is_err());
        assert!(Database::open_with_key(&encrypted_path, "wrong").is_err());

        let db = Database::open_with_key(&encrypted_path, "correct horse battery staple").unwrap();
        let clients = db.get_all_clients().unwrap();
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].name, "Secret Co");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_schema_version_is_recorded() {
        let db = test_db();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn test_audit_log_records_changes_and_is_append_only() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-AUDIT".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        inv.client_name = "Audit".to_string();
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        let id = db.insert_invoice(&inv).unwrap();

        let entries = db.recent_audit(10).unwrap();
        assert!(entries
            .iter()
            .any(|e| e.entity == "invoice" && e.entity_id == Some(id) && e.action == "created"));

        assert!(db.conn.execute("DELETE FROM audit_log", []).is_err());
        assert!(db
            .conn
            .execute("UPDATE audit_log SET action = 'tampered'", [])
            .is_err());
    }

    #[test]
    fn test_invoice_with_discount() {
        let db = test_db();
        let mut inv = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::from(10),
            "Tax".to_string(),
        );
        inv.client_name = "Client".to_string();
        inv.discount_rate = Decimal::from(10);
        inv.discount_type = DiscountType::Percent;
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(1000),
        ));
        inv.compute_totals();

        assert_eq!(inv.subtotal, Decimal::from(1000));
        assert_eq!(inv.discount_amount, Decimal::from(100)); // 10% of 1000
        assert_eq!(inv.tax_amount, Decimal::from(90)); // 10% of 900
        assert_eq!(inv.grand_total, Decimal::from(990)); // 900 + 90

        let id = db.insert_invoice(&inv).unwrap();
        let fetched = db.get_invoice(id).unwrap();
        assert_eq!(fetched.discount_amount, Decimal::from(100));
        assert_eq!(fetched.grand_total, Decimal::from(990));
    }
}
