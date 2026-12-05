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
fn test_delete_client_with_invoices_is_blocked() {
    let db = test_db();
    let mut client = Client::new();
    client.name = "Linked".to_string();
    let client_id = db.insert_client(&client).unwrap();

    let mut inv = Invoice::new(
        "INV-LINK".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    inv.client_id = Some(client_id);
    inv.client_name = client.name.clone();
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(100),
    ));
    inv.compute_totals();
    db.insert_invoice(&inv).unwrap();

    assert!(db.delete_client(client_id).is_err());
    assert!(db.get_client(client_id).is_ok());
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
fn test_update_payment_recalculates_balance_and_status() {
    let db = test_db();
    let mut inv = Invoice::new(
        "INV-EDITPAY".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    inv.client_name = "Client".to_string();
    inv.status = InvoiceStatus::Sent;
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(100),
    ));
    inv.compute_totals();
    let inv_id = db.insert_invoice(&inv).unwrap();

    let mut payment = Payment::new(inv_id);
    payment.amount = Decimal::from(40);
    let pay_id = db.insert_payment(&payment).unwrap();

    // Increasing the payment keeps the invoice open until it is fully paid.
    let mut edited = db.get_payments_for_invoice(inv_id).unwrap().remove(0);
    edited.amount = Decimal::from(60);
    db.update_payment(&edited).unwrap();
    let fetched = db.get_invoice(inv_id).unwrap();
    assert_eq!(fetched.amount_paid, Decimal::from(60));
    assert_eq!(fetched.status, InvoiceStatus::Sent);

    // Paying the remainder marks it Paid.
    edited.amount = Decimal::from(100);
    db.update_payment(&edited).unwrap();
    let fetched = db.get_invoice(inv_id).unwrap();
    assert_eq!(fetched.amount_paid, Decimal::from(100));
    assert_eq!(fetched.status, InvoiceStatus::Paid);

    // Overpaying is rejected and leaves the row untouched.
    edited.amount = Decimal::from(120);
    assert!(db.update_payment(&edited).is_err());
    let fetched = db.get_invoice(inv_id).unwrap();
    assert_eq!(fetched.amount_paid, Decimal::from(100));

    // Reducing it below the total reopens the invoice.
    edited.amount = Decimal::from(40);
    db.update_payment(&edited).unwrap();
    let fetched = db.get_invoice(inv_id).unwrap();
    assert_eq!(fetched.amount_paid, Decimal::from(40));
    assert_eq!(fetched.status, InvoiceStatus::Sent);
    assert_eq!(pay_id, edited.id.unwrap());
}

#[test]
fn test_update_payment_checks_other_payments() {
    let db = test_db();
    let mut inv = Invoice::new(
        "INV-MULTIPAY".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    inv.client_name = "Client".to_string();
    inv.status = InvoiceStatus::Sent;
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(100),
    ));
    inv.compute_totals();
    let inv_id = db.insert_invoice(&inv).unwrap();

    let mut first = Payment::new(inv_id);
    first.amount = Decimal::from(30);
    db.insert_payment(&first).unwrap();

    let mut second = Payment::new(inv_id);
    second.amount = Decimal::from(40);
    let second_id = db.insert_payment(&second).unwrap();

    let mut edited = db
        .get_payments_for_invoice(inv_id)
        .unwrap()
        .into_iter()
        .find(|p| p.id == Some(second_id))
        .unwrap();
    // 30 already paid, so this edit would exceed the total.
    edited.amount = Decimal::from(80);
    assert!(db.update_payment(&edited).is_err());
    assert_eq!(
        db.get_invoice(inv_id).unwrap().amount_paid,
        Decimal::from(70)
    );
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
fn test_insert_rejects_unpaid_paid_invoice() {
    let db = test_db();
    let mut inv = Invoice::new(
        "INV-UNPAID".to_string(),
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
    inv.status = InvoiceStatus::Paid;
    inv.amount_paid = Decimal::from(40);

    assert!(db.insert_invoice(&inv).is_err());
}

#[test]
fn test_update_rejects_total_below_recorded_payments() {
    let db = test_db();
    let mut inv = Invoice::new(
        "INV-OVERPAY".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    inv.client_name = "Client".to_string();
    inv.status = InvoiceStatus::Sent;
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

    let mut edited = db.get_invoice(inv_id).unwrap();
    edited.lines[0].qty = Decimal::ONE;
    edited.lines[0].rate = Decimal::from(50);
    edited.lines[0].total = Decimal::from(50);
    edited.compute_totals();
    assert!(db.update_invoice(&edited).is_err());

    let fetched = db.get_invoice(inv_id).unwrap();
    assert_eq!(fetched.grand_total, Decimal::from(100));
    assert_eq!(fetched.amount_paid, Decimal::from(60));
}

#[test]
fn test_outstanding_includes_partially_paid_invoice() {
    let db = test_db();
    let mut inv = Invoice::new(
        "INV-PARTIAL".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    inv.client_name = "Client".to_string();
    inv.status = InvoiceStatus::Sent;
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(100),
    ));
    inv.compute_totals();
    let inv_id = db.insert_invoice(&inv).unwrap();

    let mut payment = Payment::new(inv_id);
    payment.amount = Decimal::from(40);
    db.insert_payment(&payment).unwrap();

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
    inv.status = InvoiceStatus::Sent;
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(500),
    ));
    inv.compute_totals();
    db.insert_invoice(&inv).unwrap();

    // A draft is not issued yet and must not count as income.
    let mut draft = Invoice::new(
        "INV-DRAFT".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    draft.client_name = "Client".to_string();
    draft.invoice_date = chrono::Local::now().date_naive();
    draft.lines.push(InvoiceLine::new(
        "Unsent".to_string(),
        Decimal::ONE,
        Decimal::from(999),
    ));
    draft.compute_totals();
    db.insert_invoice(&draft).unwrap();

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
    inv.status = InvoiceStatus::Sent;
    inv.lines.push(InvoiceLine::new(
        "Service".to_string(),
        Decimal::ONE,
        Decimal::from(100),
    ));
    inv.compute_totals();
    let inv_id = db.insert_invoice(&inv).unwrap();

    // Drafts are not owed yet, so they must not appear as outstanding.
    let mut draft = Invoice::new(
        "INV-DRAFT".to_string(),
        "$".to_string(),
        Decimal::ZERO,
        "Tax".to_string(),
    );
    draft.client_name = "Client".to_string();
    draft.lines.push(InvoiceLine::new(
        "Unsent".to_string(),
        Decimal::ONE,
        Decimal::from(50),
    ));
    draft.compute_totals();
    db.insert_invoice(&draft).unwrap();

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
    inv.status = InvoiceStatus::Sent;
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
    let dir = std::env::temp_dir().join(format!("ledger-encryption-test-{}", std::process::id()));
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

    assert!(Database::is_encrypted(&encrypted_path).unwrap());
    assert!(!Database::is_encrypted(&plain_path).unwrap());
    assert!(!Database::is_encrypted(&dir.join("missing.db")).unwrap());
    std::fs::write(dir.join("truncated.db"), b"short").unwrap();
    assert!(Database::is_encrypted(&dir.join("truncated.db")).is_err());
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
