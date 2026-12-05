//! Database schema definition and forward-only migrations.

use rusqlite::Connection;

use super::{DbError, Result};

/// Current schema version, tracked with SQLite's `PRAGMA user_version`.
pub const SCHEMA_VERSION: i32 = 3;

/// Create or upgrade the schema to [`SCHEMA_VERSION`].
pub(crate) fn migrate(conn: &Connection) -> Result<()> {
    // Refuse to open a database written by a newer release: running old
    // code against a newer schema risks silent data loss.
    let current: i32 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if current > SCHEMA_VERSION {
        return Err(DbError::Parse(format!(
            "database schema v{current} is newer than this release supports (v{SCHEMA_VERSION})"
        )));
    }

    conn.execute_batch(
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

    // Migration: add columns that older releases may be missing. Running
    // `ensure_column` for each one (rather than a single conditional batch)
    // keeps partially migrated databases recoverable and surfaces failures.
    ensure_column(
        conn,
        "invoices",
        "amount_paid",
        "amount_paid TEXT NOT NULL DEFAULT '0'",
    )?;
    ensure_column(
        conn,
        "invoices",
        "client_id",
        "client_id INTEGER REFERENCES clients(id) ON DELETE SET NULL",
    )?;
    ensure_column(
        conn,
        "invoices",
        "status",
        "status TEXT NOT NULL DEFAULT 'Draft'",
    )?;

    // Older migrations wrote an invalid 'Unpaid' status. Normalise it (and any
    // other unknown value) to Draft so reports and editors see a real state.
    conn.execute(
        "UPDATE invoices SET status = 'Draft'
         WHERE status NOT IN ('Draft', 'Sent', 'Paid', 'Overdue', 'Void')",
        [],
    )?;

    // Migration: richer contact, tax, and reference details on existing DBs.
    ensure_column(conn, "clients", "tax_id", "tax_id TEXT NOT NULL DEFAULT ''")?;
    ensure_column(
        conn,
        "invoices",
        "client_tax_id",
        "client_tax_id TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column(
        conn,
        "invoices",
        "reference",
        "reference TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column(
        conn,
        "invoices",
        "status_before_paid",
        "status_before_paid TEXT NOT NULL DEFAULT ''",
    )?;

    // Record the schema version once all migrations have been applied.
    conn.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))?;

    Ok(())
}

fn ensure_column(conn: &Connection, table: &str, column: &str, definition: &str) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let names = stmt.query_map([], |row| row.get::<_, String>(1))?;
    let mut exists = false;
    for name in names {
        if name? == column {
            exists = true;
            break;
        }
    }
    if !exists {
        conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {definition}"))?;
    }
    Ok(())
}
