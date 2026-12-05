pub mod audit;
pub mod backup;
pub mod clients;
pub mod expenses;
pub mod invoice_status;
pub mod invoices;
pub mod items;
pub mod payments;
pub mod recovery;
pub mod reports;
pub mod schema;
pub mod settings;

pub use schema::SCHEMA_VERSION;

use chrono::NaiveDate;
use rusqlite::Connection;
use rust_decimal::Decimal;
use std::path::{Path, PathBuf};
use std::str::FromStr;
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

/// Parse a decimal stored in a text column, naming the field on failure so a
/// corrupt row is reported instead of silently becoming zero.
pub(crate) fn parse_decimal(value: &str, field: &str) -> Result<Decimal> {
    Decimal::from_str(value.trim())
        .map_err(|_| DbError::Parse(format!("{field} is not a valid number: {value:?}")))
}

/// Read and parse a decimal text column inside a `query_map` closure.
pub(crate) fn decimal_cell(
    row: &rusqlite::Row<'_>,
    index: usize,
    field: &str,
) -> rusqlite::Result<Decimal> {
    let value: String = row.get(index)?;
    Decimal::from_str(value.trim()).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{field} is not a valid number: {value:?}"),
            )),
        )
    })
}

/// Read and parse an ISO date text column inside a `query_map` closure.
pub(crate) fn date_cell(
    row: &rusqlite::Row<'_>,
    index: usize,
    field: &str,
) -> rusqlite::Result<NaiveDate> {
    let value: String = row.get(index)?;
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{field} is not a valid date: {value:?}"),
            )),
        )
    })
}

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
        let db = Self { conn };
        schema::migrate(&db.conn)?;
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
        let db = Self { conn };
        schema::migrate(&db.conn)?;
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
    ///
    /// Returns `false` for a missing or empty file (which SQLite will create
    /// as a new plaintext database), and an error for a non-empty file that is
    /// too short to contain a SQLite header, so a truncated encrypted database
    /// is never silently opened as plaintext.
    pub fn is_encrypted(path: &Path) -> Result<bool> {
        use std::io::Read;
        let mut file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        };
        let mut header = [0u8; 16];
        let mut read = 0;
        while read < header.len() {
            match file.read(&mut header[read..]) {
                Ok(0) => break,
                Ok(count) => read += count,
                Err(error) => return Err(error.into()),
            }
        }
        if read == 0 {
            return Ok(false);
        }
        if read < header.len() {
            return Err(DbError::Parse(
                "the database header is truncated; restore a backup".to_string(),
            ));
        }
        Ok(header != *b"SQLite format 3\0")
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
}

#[cfg(test)]
mod tests;
