use std::path::{Path, PathBuf};
use std::str::FromStr;

use chrono::{Datelike, Local, NaiveDate};
use rust_decimal::Decimal;

use crate::db::recovery;
use crate::models::{CURRENCIES, EXPENSE_CATEGORIES};

use super::types::RangePreset;

// ---------------------------------------------------------------------------
// Free helpers
// ---------------------------------------------------------------------------

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or_default()
}

/// Parse a required decimal, rejecting empty or malformed input instead of
/// silently turning a typo into zero.
pub(super) fn parse_decimal_strict(value: &str) -> Result<Decimal, String> {
    let text = value.trim();
    if text.is_empty() {
        return Err("is required".to_string());
    }
    Decimal::from_str(text).map_err(|_| format!("'{text}' is not a valid number"))
}

/// Parse an optional decimal; empty input means zero, but malformed input is
/// still rejected.
pub(super) fn parse_decimal_optional(value: &str) -> Result<Decimal, String> {
    let text = value.trim();
    if text.is_empty() {
        Ok(Decimal::ZERO)
    } else {
        Decimal::from_str(text).map_err(|_| format!("'{text}' is not a valid number"))
    }
}

pub(super) fn parse_date_strict(value: &str, field: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| format!("{field} must be a valid date (YYYY-MM-DD)"))
}

/// True when two paths refer to the same file on disk.
pub(super) fn same_path(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Move a file, falling back to copy + remove across filesystems.
pub(super) fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to).or_else(|_| {
        std::fs::copy(from, to)?;
        std::fs::remove_file(from)
    })
}

/// Remove SQLite's write-ahead log and shared-memory sidecars for `path`.
pub(super) fn remove_sidecars(path: &Path) {
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{}", path.display(), suffix));
        let _ = std::fs::remove_file(sidecar);
    }
}

pub fn parse_date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").unwrap_or_else(|_| today())
}

pub fn parse_date_opt(s: &str) -> Option<NaiveDate> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()
    }
}

pub(super) fn last_day_of_month(year: i32, month: u32) -> NaiveDate {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1).unwrap() - chrono::Duration::days(1)
}

pub fn range_dates(preset: RangePreset) -> (String, String) {
    let today = today();
    let year = today.year();
    let month = today.month();
    match preset {
        RangePreset::ThisMonth => (
            NaiveDate::from_ymd_opt(year, month, 1).unwrap().to_string(),
            today.to_string(),
        ),
        RangePreset::LastMonth => {
            let (y, m) = if month == 1 {
                (year - 1, 12)
            } else {
                (year, month - 1)
            };
            (
                NaiveDate::from_ymd_opt(y, m, 1).unwrap().to_string(),
                last_day_of_month(y, m).to_string(),
            )
        }
        RangePreset::ThisQuarter => {
            let qstart = ((month - 1) / 3) * 3 + 1;
            (
                NaiveDate::from_ymd_opt(year, qstart, 1)
                    .unwrap()
                    .to_string(),
                today.to_string(),
            )
        }
        RangePreset::ThisYear => (
            NaiveDate::from_ymd_opt(year, 1, 1).unwrap().to_string(),
            today.to_string(),
        ),
        RangePreset::LastYear => (
            NaiveDate::from_ymd_opt(year - 1, 1, 1).unwrap().to_string(),
            NaiveDate::from_ymd_opt(year - 1, 12, 31)
                .unwrap()
                .to_string(),
        ),
        RangePreset::AllTime => ("1970-01-01".to_string(), today.to_string()),
        RangePreset::Custom => (
            NaiveDate::from_ymd_opt(year, 1, 1).unwrap().to_string(),
            today.to_string(),
        ),
    }
}

pub fn currency_symbol(code: &str) -> String {
    CURRENCIES
        .iter()
        .find(|(_, c)| *c == code)
        .map(|(s, _)| s.to_string())
        .unwrap_or_else(|| code.to_string())
}

pub fn expense_categories() -> Vec<String> {
    EXPENSE_CATEGORIES.iter().map(|s| s.to_string()).collect()
}

pub fn payment_methods() -> Vec<String> {
    crate::models::payment::PAYMENT_METHODS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

pub fn currency_choices() -> Vec<String> {
    CURRENCIES.iter().map(|(s, _)| s.to_string()).collect()
}

pub(super) fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub(super) fn data_directory() -> PathBuf {
    if let Some(dirs) = directories::ProjectDirs::from("com", "ledger", "Ledger") {
        let dir = dirs.data_dir().to_path_buf();
        let _ = std::fs::create_dir_all(&dir);
        crate::utils::restrict_dir(&dir);
        dir
    } else {
        PathBuf::from(".")
    }
}

pub(super) fn database_path() -> PathBuf {
    data_directory().join("ledger.db")
}

pub(super) fn backup_dir() -> PathBuf {
    data_directory().join("backups")
}

/// Atomically publish a prepared recovery file over the live one.
pub(super) fn commit_recovery(pending: &Path) -> crate::db::Result<()> {
    let target = recovery_path();
    if std::fs::rename(pending, &target).is_err() {
        // Windows cannot rename over an existing file. Removing the target
        // first keeps the new file intact; `publish_recovery` rewrites it if
        // the second rename also fails.
        let _ = std::fs::remove_file(&target);
        std::fs::rename(pending, &target)?;
    }
    crate::utils::restrict_file(&target);
    Ok(())
}

/// Publish a prepared recovery file, falling back to writing it directly if
/// the rename cannot be completed.
pub(super) fn publish_recovery(
    pending: &Path,
    passphrase: &str,
    recovery_key: &str,
) -> crate::db::Result<()> {
    if commit_recovery(pending).is_ok() {
        return Ok(());
    }
    recovery::wrap(&recovery_path(), passphrase, recovery_key)?;
    let _ = std::fs::remove_file(pending);
    Ok(())
}

pub(super) fn recovery_path() -> PathBuf {
    data_directory().join(recovery::RECOVERY_FILE)
}

pub(super) fn export_dir() -> PathBuf {
    data_directory().join("exports")
}

pub(super) fn write_csv(name: &str, rows: &[Vec<String>]) -> std::io::Result<PathBuf> {
    let dir = export_dir();
    std::fs::create_dir_all(&dir)?;
    crate::utils::restrict_dir(&dir);
    let path = dir.join(format!("{}_{}.csv", name, today()));
    let mut out = String::new();
    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| csv_escape(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    crate::utils::write_private_file_atomic(&path, out.as_bytes())?;
    Ok(path)
}

pub(super) fn csv_escape(value: &str) -> String {
    // Neutralise spreadsheet formula injection: a cell beginning with one of
    // these characters is treated as a formula by Excel/LibreOffice/Sheets.
    // Real numbers are left alone, otherwise a negative total would become
    // text and stop summing correctly after import.
    let mut text = value.to_string();
    let numeric = Decimal::from_str(text.trim()).is_ok();
    if !numeric
        && matches!(
            text.chars().next(),
            Some('=') | Some('+') | Some('-') | Some('@') | Some('\t') | Some('\r')
        )
    {
        text.insert(0, '\'');
    }
    if text.contains(',') || text.contains('"') || text.contains('\n') || text.contains('\r') {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}
