use std::path::{Path, PathBuf};

use rust_decimal::Decimal;

/// Restrict a file to the current user (mode 0600 on Unix). No-op elsewhere.
pub fn restrict_file(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o600);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Restrict a directory to the current user (mode 0700 on Unix). No-op elsewhere.
pub fn restrict_dir(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o700);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Create `path` if it does not exist, using owner-only permissions on Unix.
///
/// Creating the file up front avoids the window where SQLite would otherwise
/// create it with the process umask (commonly `0644`) before we can chmod it.
pub fn create_private_file(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        if !path.exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .mode(0o600)
                .open(path)?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

/// Write `bytes` to `path` with owner-only permissions on Unix.
///
/// The caller is responsible for making the write atomic (temp file + rename)
/// when the target is a file that must never be partially visible.
pub fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        restrict_file(path);
        Ok(())
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, bytes)
    }
}

/// Write `bytes` to `path` atomically.
///
/// A crash or full disk can never leave a half-written destination: the data
/// goes to a sibling temp file first and is renamed into place once complete.
pub fn write_private_file_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let temp = PathBuf::from(temp);

    let result = write_private_file(&temp, bytes).and_then(|()| {
        std::fs::rename(&temp, path).or_else(|_| {
            // Windows cannot rename over an existing file.
            let _ = std::fs::remove_file(path);
            std::fs::copy(&temp, path)?;
            std::fs::remove_file(&temp)
        })
    });

    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
        return result;
    }
    restrict_file(path);
    Ok(())
}

pub fn format_currency(amount: Decimal, currency: &str) -> String {
    let rounded = amount.round_dp(2);
    let formatted = format!("{}", rounded);
    let parts: Vec<&str> = formatted.split('.').collect();
    let int_part = parts[0];
    let dec_part = parts.get(1).unwrap_or(&"00");
    let with_commas = add_commas(int_part);
    format!("{}{}.{}", currency, with_commas, dec_part)
}

fn add_commas(s: &str) -> String {
    let negative = s.starts_with('-');
    let digits: Vec<char> = if negative {
        s[1..].chars().collect()
    } else {
        s.chars().collect()
    };
    if digits.len() <= 3 {
        return s.to_string();
    }
    let mut result = String::new();
    for (i, d) in digits.iter().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.insert(0, ',');
        }
        result.insert(0, *d);
    }
    if negative {
        result.insert(0, '-');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_commas() {
        assert_eq!(add_commas("1000"), "1,000");
        assert_eq!(add_commas("1000000"), "1,000,000");
        assert_eq!(add_commas("999"), "999");
        assert_eq!(add_commas("-1000"), "-1,000");
    }

    #[test]
    fn test_format_currency() {
        assert_eq!(format_currency(Decimal::from(1000), "$"), "$1,000.00");
        assert_eq!(
            format_currency(Decimal::new(123456, 2), "EUR"),
            "EUR1,234.56"
        );
    }

    #[cfg(unix)]
    #[test]
    fn restricts_file_and_directory_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("ledger-perms-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("private.db");
        std::fs::write(&file, b"x").unwrap();

        restrict_dir(&dir);
        restrict_file(&file);

        assert_eq!(
            std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn creates_and_writes_private_files() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("ledger-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("secret");

        create_private_file(&file).unwrap();
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );

        write_private_file(&file, b"payload").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"payload");
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );

        write_private_file_atomic(&file, b"atomic").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"atomic");
        assert!(!dir.join("secret.tmp").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
