//! Display formatting helpers.

use rust_decimal::Decimal;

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
}
