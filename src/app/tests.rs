use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::models::Settings;

use super::helpers::csv_escape;
use super::*;

#[test]
fn parses_decimals_leniently() {
    assert_eq!(parse_dec("12.50"), Decimal::new(1250, 2));
    assert_eq!(parse_dec(""), Decimal::ZERO);
    assert_eq!(parse_dec("nope"), Decimal::ZERO);
}

#[test]
fn parses_dates_leniently() {
    assert_eq!(
        parse_date("2024-03-05"),
        NaiveDate::from_ymd_opt(2024, 3, 5).unwrap()
    );
    assert!(parse_date_opt("").is_none());
    assert!(parse_date_opt("2024-03-05").is_some());
}

#[test]
fn invoice_editor_roundtrips_and_computes_totals() {
    let settings = Settings::default();
    let mut editor = InvoiceEditor::new("INV-009".to_string(), &settings);
    editor.client_name = "Acme".to_string();
    editor.tax_rate = "10".to_string();
    editor.lines.push(LineEdit {
        description: "Consulting".to_string(),
        qty: "2".to_string(),
        rate: "100".to_string(),
        ..Default::default()
    });
    let invoice = editor.to_invoice();
    assert_eq!(invoice.subtotal, Decimal::from(200));
    assert_eq!(invoice.tax_amount, Decimal::from(20));
    assert_eq!(invoice.grand_total, Decimal::from(220));
}

#[test]
fn range_dates_are_ordered() {
    let (start, end) = range_dates(RangePreset::ThisYear);
    assert!(start <= end);
    let (s, e) = range_dates(RangePreset::AllTime);
    assert!(s <= e);
}

#[test]
fn same_path_detects_equivalent_names() {
    let dir = std::env::temp_dir().join(format!("ledger-same-path-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("ledger.db");
    std::fs::write(&file, b"x").unwrap();

    assert!(same_path(&file, &dir.join(".").join("ledger.db")));
    assert!(!same_path(&file, &dir.join("other.db")));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn csv_escape_handles_commas_and_quotes() {
    assert_eq!(csv_escape("a,b"), "\"a,b\"");
    assert_eq!(csv_escape("he said \"hi\""), "\"he said \"\"hi\"\"\"");
    assert_eq!(csv_escape("plain"), "plain");
}

#[test]
fn csv_escape_neutralises_formulas() {
    assert_eq!(csv_escape("=1+1"), "'=1+1");
    assert_eq!(csv_escape("+cmd"), "'+cmd");
    assert_eq!(csv_escape("-cmd"), "'-cmd");
    assert_eq!(csv_escape("@cmd"), "'@cmd");
    assert_eq!(csv_escape("=SUM(A1,A2)"), "\"'=SUM(A1,A2)\"");
    // Negative and positive numbers must keep working as numbers.
    assert_eq!(csv_escape("-123.45"), "-123.45");
    assert_eq!(csv_escape("+5"), "+5");
}

#[test]
fn strict_decimal_parsing_rejects_typos() {
    assert_eq!(
        parse_decimal_strict("12.50").unwrap(),
        Decimal::new(1250, 2)
    );
    assert!(parse_decimal_strict("").is_err());
    assert!(parse_decimal_strict("12x").is_err());
    assert_eq!(parse_decimal_optional("").unwrap(), Decimal::ZERO);
    assert!(parse_decimal_optional("12x").is_err());
}

#[test]
fn invoice_validation_rejects_bad_input() {
    let settings = Settings::default();
    let mut editor = InvoiceEditor::new("INV-009".to_string(), &settings);
    editor.client_name = "Acme".to_string();
    editor.invoice_date = "not-a-date".to_string();
    assert!(editor.validate().is_err());

    editor.invoice_date = today().to_string();
    assert!(editor.validate().is_err()); // no lines yet

    editor.lines.push(LineEdit {
        description: "Consulting".to_string(),
        qty: "2".to_string(),
        rate: "100".to_string(),
        ..Default::default()
    });
    assert!(editor.validate().is_ok());

    editor.lines[0].qty = "0".to_string();
    assert!(editor.validate().is_err());
}

#[test]
fn zoom_keybinds_are_recognized() {
    use iced::keyboard::key::{Code, Physical};
    use iced::keyboard::{Key, Modifiers};

    let ctrl = Modifiers::CTRL;
    let none = Modifiers::default();

    assert!(matches!(
        zoom_shortcut(
            Key::Character("+"),
            Key::Character("+"),
            Physical::Code(Code::Equal),
            ctrl
        ),
        Some(Message::ZoomIn)
    ));
    assert!(matches!(
        zoom_shortcut(
            Key::Character("="),
            Key::Character("+"),
            Physical::Code(Code::Equal),
            ctrl
        ),
        Some(Message::ZoomIn)
    ));
    assert!(matches!(
        zoom_shortcut(
            Key::Character("-"),
            Key::Character("-"),
            Physical::Code(Code::Minus),
            ctrl
        ),
        Some(Message::ZoomOut)
    ));
    assert!(matches!(
        zoom_shortcut(
            Key::Character("0"),
            Key::Character("0"),
            Physical::Code(Code::Digit0),
            ctrl
        ),
        Some(Message::ZoomReset)
    ));
    assert!(zoom_shortcut(
        Key::Character("+"),
        Key::Character("+"),
        Physical::Code(Code::Equal),
        none
    )
    .is_none());
}
