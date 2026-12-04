//! End-to-end checks against the public database API.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ledger::db::Database;
use ledger::models::{Client, Invoice, InvoiceLine, InvoiceStatus, Payment};
use rust_decimal::Decimal;

fn temp_db_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "ledger-it-{label}-{}-{nanos}.db",
        std::process::id()
    ))
}

fn cleanup(path: &PathBuf) {
    let _ = std::fs::remove_file(path);
    for suffix in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

#[test]
fn payment_lifecycle_persists_across_reopen() {
    let path = temp_db_path("payment");
    let mut client = Client::new();
    client.name = "Acme".to_string();

    let (invoice_id, payment_id) = {
        let db = Database::open(&path).unwrap();
        let client_id = db.insert_client(&client).unwrap();

        let mut invoice = Invoice::new(
            "INV-100".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        invoice.client_id = Some(client_id);
        invoice.client_name = client.name.clone();
        invoice.status = InvoiceStatus::Sent;
        invoice.lines.push(InvoiceLine::new(
            "Work".to_string(),
            Decimal::ONE,
            Decimal::from(250),
        ));
        invoice.compute_totals();
        let invoice_id = db.insert_invoice(&invoice).unwrap();

        let mut payment = Payment::new(invoice_id);
        payment.amount = Decimal::from(100);
        let payment_id = db.insert_payment(&payment).unwrap();

        (invoice_id, payment_id)
    };

    // Reopen the database and verify the payment survived.
    let db = Database::open(&path).unwrap();
    let invoice = db.get_invoice(invoice_id).unwrap();
    assert_eq!(invoice.amount_paid, Decimal::from(100));
    assert_eq!(invoice.status, InvoiceStatus::Sent);

    let outstanding = db.get_outstanding_invoices().unwrap();
    assert_eq!(outstanding.len(), 1);
    assert_eq!(outstanding[0].balance_due, Decimal::from(150));

    // Removing the payment recomputes the balance and status.
    db.delete_payment(payment_id).unwrap();
    let invoice = db.get_invoice(invoice_id).unwrap();
    assert_eq!(invoice.amount_paid, Decimal::ZERO);
    assert_eq!(invoice.status, InvoiceStatus::Sent);
    assert_eq!(invoice.balance_due(), Decimal::from(250));

    drop(db);
    cleanup(&path);
}
