use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;
use serde::Serialize;

use super::{Database, DbError, Result};
use crate::models::{Client, Expense, Invoice, Item, Payment, Settings};

/// How many automatic/manual snapshots to keep before pruning the oldest.
pub const MAX_BACKUPS: usize = 12;

fn timestamp() -> String {
    Local::now().format("%Y%m%d-%H%M%S").to_string()
}

/// Write a consistent snapshot of the open database to `path`.
///
/// Uses SQLite's `VACUUM INTO`, which produces a compact, transactionally
/// consistent copy even while the source is in WAL mode.
pub fn snapshot(conn: &Connection, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        crate::utils::restrict_dir(parent);
    }
    // VACUUM INTO refuses to overwrite an existing file.
    if path.exists() {
        fs::remove_file(path)?;
    }
    let target = path.to_string_lossy().to_string();
    conn.execute("VACUUM INTO ?1", [target.as_str()])?;
    crate::utils::restrict_file(path);
    Ok(())
}

/// Create a timestamped snapshot in `dir` and prune older ones.
pub fn create_backup(conn: &Connection, dir: &Path, label: &str) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    crate::utils::restrict_dir(dir);
    let path = dir.join(format!("ledger-{}-{}.db", timestamp(), label));
    snapshot(conn, &path)?;
    prune(dir, MAX_BACKUPS)?;
    Ok(path)
}

/// Delete the oldest snapshots so at most `keep` remain.
pub fn prune(dir: &Path, keep: usize) -> Result<()> {
    let mut files = backups(dir)?;
    files.sort();
    let excess = files.len().saturating_sub(keep);
    for path in files.into_iter().take(excess) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

/// All snapshot files in `dir`, oldest first (filenames sort chronologically).
pub fn backups(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().map(|ext| ext == "db").unwrap_or(false))
        .collect();
    files.sort();
    Ok(files)
}

/// Most recent snapshot, if any.
pub fn latest_backup(dir: &Path) -> Option<PathBuf> {
    backups(dir).ok().and_then(|files| files.into_iter().last())
}

/// Create an automatic snapshot, at most once per `min_age_hours`.
pub fn automatic_backup(
    conn: &Connection,
    dir: &Path,
    min_age_hours: i64,
) -> Result<Option<PathBuf>> {
    if let Some(latest) = latest_backup(dir) {
        if let Ok(metadata) = fs::metadata(&latest) {
            if let Ok(modified) = metadata.modified() {
                if let Ok(age) = modified.elapsed() {
                    let threshold = min_age_hours.max(0) as u64 * 3600;
                    if age.as_secs() < threshold {
                        return Ok(None);
                    }
                }
            }
        }
    }
    create_backup(conn, dir, "auto").map(Some)
}

/// Result of re-encrypting a directory of snapshots.
#[derive(Debug, Default)]
pub struct RekeyReport {
    pub rewritten: usize,
    /// Snapshots that could not be rewritten, with the reason.
    pub failed: Vec<(PathBuf, String)>,
}

/// Re-encrypt every plaintext snapshot in `dir` with `key`, so enabling
/// encryption does not leave readable history behind.
pub fn encrypt_existing(dir: &Path, key: &str) -> Result<RekeyReport> {
    rekey_existing(dir, None, key)
}

/// Rewrite snapshots from `old_key` (or plaintext when `None`) to `new_key`.
/// Files that cannot be opened are left untouched so one bad snapshot does not
/// block the rest, but they are reported to the caller.
pub fn rekey_existing(dir: &Path, old_key: Option<&str>, new_key: &str) -> Result<RekeyReport> {
    let mut report = RekeyReport::default();
    for path in backups(dir)? {
        let encrypted = match Database::is_encrypted(&path) {
            Ok(encrypted) => encrypted,
            Err(error) => {
                report.failed.push((path, error.to_string()));
                continue;
            }
        };
        if encrypted && old_key.is_none() {
            continue;
        }
        let outcome = (|| -> Result<()> {
            let plain = if encrypted {
                Database::open_with_key(&path, old_key.unwrap_or_default())?
            } else {
                Database::open(&path)?
            };
            let temp = path.with_extension("db.enc");
            plain.export_encrypted(&temp, new_key)?;
            drop(plain);
            drop(Database::open_with_key(&temp, new_key)?);
            // On Unix `rename` replaces the destination atomically. Windows
            // refuses to overwrite, so fall back to remove + copy there.
            std::fs::rename(&temp, &path).or_else(|_| {
                std::fs::remove_file(&path)?;
                std::fs::copy(&temp, &path)?;
                std::fs::remove_file(&temp)
            })?;
            crate::utils::restrict_file(&path);
            for suffix in ["-wal", "-shm"] {
                let sidecar = PathBuf::from(format!("{}{}", path.display(), suffix));
                let _ = std::fs::remove_file(sidecar);
            }
            Ok(())
        })();
        match outcome {
            Ok(()) => report.rewritten += 1,
            Err(error) => report.failed.push((path, error.to_string())),
        }
    }
    Ok(report)
}

/// Verify that `path` is a healthy Ledger SQLite database. Pass the database
/// key when validating an encrypted snapshot.
pub fn validate_database(path: &Path, key: Option<&str>) -> Result<()> {
    use rusqlite::OpenFlags;
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if let Some(key) = key {
        Database::apply_key(&conn, key)?;
    }
    let status: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if status != "ok" {
        return Err(DbError::Parse(format!(
            "database integrity check failed: {status}"
        )));
    }
    let version: i32 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version > crate::db::SCHEMA_VERSION {
        return Err(DbError::Parse(format!(
            "database schema v{version} is newer than this release supports (v{})",
            crate::db::SCHEMA_VERSION
        )));
    }
    let tables: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE type = 'table' AND name IN ('clients', 'invoices', 'settings')",
        [],
        |row| row.get(0),
    )?;
    if tables < 3 {
        return Err(DbError::Parse(
            "the selected file is not a Ledger database".to_string(),
        ));
    }
    Ok(())
}

#[derive(Serialize)]
struct Export<'a> {
    format: &'static str,
    version: &'static str,
    exported_at: String,
    settings: &'a Settings,
    clients: &'a [Client],
    items: &'a [Item],
    expenses: &'a [Expense],
    invoices: &'a [Invoice],
    payments: &'a [Payment],
}

/// Write a complete, human-readable JSON export of all business data.
pub fn export_json(db: &Database, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        crate::utils::restrict_dir(parent);
    }
    let export = Export {
        format: "ledger-export",
        version: env!("CARGO_PKG_VERSION"),
        exported_at: Local::now().to_rfc3339(),
        settings: &db.get_settings()?,
        clients: &db.get_all_clients()?,
        items: &db.get_all_items()?,
        expenses: &db.get_all_expenses()?,
        invoices: &db.get_all_invoices()?,
        payments: &db.get_all_payments()?,
    };
    let json = serde_json::to_string_pretty(&export)?;
    crate::utils::write_private_file_atomic(path, json.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ledger-backup-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seeded_db() -> Database {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let mut client = Client::new();
        client.name = "Acme".to_string();
        db.insert_client(&client).unwrap();
        db
    }

    #[test]
    fn snapshot_is_valid_and_round_trips() {
        let db = seeded_db();
        let dir = temp_dir("snapshot");
        let path = create_backup(&db.conn, &dir, "manual").unwrap();
        assert!(path.exists());
        validate_database(&path, None).unwrap();

        let restored = Database::open(&path).unwrap();
        let clients = restored.get_all_clients().unwrap();
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].name, "Acme");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_rejects_newer_schema_versions() {
        let dir = temp_dir("newer-schema");
        let path = dir.join("newer.db");
        {
            let db = Database::open(&path).unwrap();
            db.conn
                .execute_batch(&format!(
                    "PRAGMA user_version = {};",
                    crate::db::SCHEMA_VERSION + 1
                ))
                .unwrap();
        }

        let error = validate_database(&path, None).unwrap_err().to_string();
        assert!(error.contains("newer"), "unexpected error: {error}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prune_keeps_newest_snapshots() {
        let dir = temp_dir("prune");
        for i in 0..5 {
            fs::write(dir.join(format!("ledger-2020010{i}-000000-auto.db")), b"x").unwrap();
        }
        prune(&dir, 2).unwrap();
        let remaining = backups(&dir).unwrap();
        assert_eq!(remaining.len(), 2);
        assert!(remaining[0].to_string_lossy().contains("20200103"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn encrypted_snapshot_stays_encrypted() {
        let dir = temp_dir("encrypted-snapshot");
        let plain = dir.join("live.db");
        let encrypted = dir.join("live-enc.db");
        {
            let db = Database::open(&plain).unwrap();
            let mut client = Client::new();
            client.name = "Encrypted Co".to_string();
            db.insert_client(&client).unwrap();
            db.export_encrypted(&encrypted, "correct horse battery staple")
                .unwrap();
        }

        let db = Database::open_with_key(&encrypted, "correct horse battery staple").unwrap();
        let snapshot = create_backup(&db.conn, &dir.join("backups"), "manual").unwrap();
        assert!(Database::is_encrypted(&snapshot).unwrap());
        validate_database(&snapshot, Some("correct horse battery staple")).unwrap();

        let restored = Database::open_with_key(&snapshot, "correct horse battery staple").unwrap();
        assert_eq!(restored.get_all_clients().unwrap().len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn encrypt_existing_rewrites_plaintext_snapshots() {
        let dir = temp_dir("reencrypt");
        let db = seeded_db();
        let first = create_backup(&db.conn, &dir, "one").unwrap();
        let second = create_backup(&db.conn, &dir, "two").unwrap();
        assert!(!Database::is_encrypted(&first).unwrap());
        assert!(!Database::is_encrypted(&second).unwrap());

        let report = encrypt_existing(&dir, "correct horse battery staple").unwrap();
        assert_eq!(report.rewritten, 2);
        assert!(report.failed.is_empty());
        for path in [first, second] {
            assert!(Database::is_encrypted(&path).unwrap());
            let restored = Database::open_with_key(&path, "correct horse battery staple").unwrap();
            assert_eq!(restored.get_all_clients().unwrap().len(), 1);
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rekey_existing_moves_snapshots_to_the_new_key() {
        let dir = temp_dir("rekey");
        let plain = dir.join("live.db");
        let encrypted = dir.join("live-enc.db");
        {
            let db = Database::open(&plain).unwrap();
            let mut client = Client::new();
            client.name = "Rekey Co".to_string();
            db.insert_client(&client).unwrap();
            db.export_encrypted(&encrypted, "old-passphrase").unwrap();
        }

        let db = Database::open_with_key(&encrypted, "old-passphrase").unwrap();
        let backups_dir = dir.join("backups");
        let snapshot = create_backup(&db.conn, &backups_dir, "one").unwrap();
        drop(db);

        assert_eq!(
            rekey_existing(&backups_dir, Some("old-passphrase"), "new-passphrase")
                .unwrap()
                .rewritten,
            1
        );
        assert!(Database::open_with_key(&snapshot, "old-passphrase").is_err());
        let restored = Database::open_with_key(&snapshot, "new-passphrase").unwrap();
        assert_eq!(restored.get_all_clients().unwrap().len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_non_ledger_database() {
        let dir = temp_dir("reject");
        let path = dir.join("other.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("CREATE TABLE unrelated (id INTEGER);")
                .unwrap();
        }
        assert!(validate_database(&path, None).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn json_export_contains_business_data() {
        let db = seeded_db();
        let mut invoice = Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        invoice.client_name = "Acme".to_string();
        invoice.compute_totals();
        db.insert_invoice(&invoice).unwrap();

        let dir = temp_dir("json");
        let path = dir.join("export.json");
        export_json(&db, &path).unwrap();
        let json = fs::read_to_string(&path).unwrap();
        assert!(json.contains("\"format\": \"ledger-export\""));
        assert!(json.contains("\"invoice_number\": \"INV-001\""));
        assert!(json.contains("\"name\": \"Acme\""));
        let _ = fs::remove_dir_all(&dir);
    }
}
