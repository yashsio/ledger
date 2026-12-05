use std::path::Path;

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
}
