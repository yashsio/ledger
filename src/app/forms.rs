use rust_decimal::Decimal;

use crate::models::{
    Client, DiscountType, Expense, Invoice, InvoiceLine, InvoiceStatus, Item, Settings,
};

use super::helpers::{
    parse_date, parse_date_opt, parse_date_strict, parse_dec, parse_decimal_optional,
    parse_decimal_strict, today,
};

// ---------------------------------------------------------------------------
// Forms
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct ClientForm {
    pub id: Option<i64>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub tax_id: String,
    pub notes: String,
}

impl ClientForm {
    pub(super) fn from_client(c: &Client) -> Self {
        Self {
            id: c.id,
            name: c.name.clone(),
            email: c.email.clone(),
            phone: c.phone.clone(),
            address: c.address.clone(),
            tax_id: c.tax_id.clone(),
            notes: c.notes.clone(),
        }
    }

    pub(super) fn to_client(&self) -> Client {
        Client {
            id: self.id,
            name: self.name.trim().to_string(),
            email: self.email.trim().to_string(),
            phone: self.phone.trim().to_string(),
            address: self.address.clone(),
            tax_id: self.tax_id.trim().to_string(),
            notes: self.notes.clone(),
            created_at: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ItemForm {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub unit_price: String,
    pub tax_rate: String,
    pub unit: String,
    pub is_active: bool,
}

impl ItemForm {
    pub(super) fn from_item(i: &Item) -> Self {
        Self {
            id: i.id,
            name: i.name.clone(),
            description: i.description.clone(),
            unit_price: i.unit_price.to_string(),
            tax_rate: i.tax_rate.to_string(),
            unit: i.unit.clone(),
            is_active: i.is_active,
        }
    }

    pub(super) fn to_item(&self) -> Item {
        Item {
            id: self.id,
            name: self.name.trim().to_string(),
            description: self.description.clone(),
            unit_price: parse_dec(&self.unit_price),
            tax_rate: parse_dec(&self.tax_rate),
            unit: if self.unit.trim().is_empty() {
                "unit".to_string()
            } else {
                self.unit.trim().to_string()
            },
            is_active: self.is_active,
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Item name is required".to_string());
        }
        let price = parse_decimal_optional(&self.unit_price)
            .map_err(|error| format!("Unit price {error}"))?;
        if price < Decimal::ZERO {
            return Err("Unit price cannot be negative".to_string());
        }
        let tax =
            parse_decimal_optional(&self.tax_rate).map_err(|error| format!("Tax rate {error}"))?;
        if tax < Decimal::ZERO || tax > Decimal::from(100) {
            return Err("Tax rate must be between 0 and 100".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExpenseForm {
    pub id: Option<i64>,
    pub date: String,
    pub category: String,
    pub description: String,
    pub vendor: String,
    pub amount: String,
    pub reference: String,
    pub notes: String,
}

impl ExpenseForm {
    pub(super) fn from_expense(e: &Expense) -> Self {
        Self {
            id: e.id,
            date: e.date.to_string(),
            category: e.category.clone(),
            description: e.description.clone(),
            vendor: e.vendor.clone(),
            amount: e.amount.to_string(),
            reference: e.reference.clone(),
            notes: e.notes.clone(),
        }
    }

    pub(super) fn new_default() -> Self {
        Self {
            date: today().to_string(),
            category: "General".to_string(),
            ..Default::default()
        }
    }

    pub(super) fn to_expense(&self) -> Expense {
        Expense {
            id: self.id,
            date: parse_date(&self.date),
            category: if self.category.trim().is_empty() {
                "General".to_string()
            } else {
                self.category.clone()
            },
            description: self.description.trim().to_string(),
            vendor: self.vendor.trim().to_string(),
            amount: parse_dec(&self.amount),
            reference: self.reference.trim().to_string(),
            notes: self.notes.clone(),
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        if self.description.trim().is_empty() {
            return Err("Description is required".to_string());
        }
        parse_date_strict(&self.date, "Expense date")?;
        let amount =
            parse_decimal_strict(&self.amount).map_err(|error| format!("Amount {error}"))?;
        if amount <= Decimal::ZERO {
            return Err("Expense amount must be greater than zero".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct PaymentForm {
    pub date: String,
    pub amount: String,
    pub method: String,
    pub reference: String,
    pub notes: String,
}

impl PaymentForm {
    pub(super) fn new_default(amount: Decimal) -> Self {
        Self {
            date: today().to_string(),
            amount: amount.to_string(),
            method: "Cash".to_string(),
            reference: String::new(),
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LineEdit {
    pub item_id: Option<i64>,
    pub description: String,
    pub qty: String,
    pub rate: String,
}

impl LineEdit {
    pub(super) fn to_line(&self) -> InvoiceLine {
        let qty = parse_dec(&self.qty);
        let rate = parse_dec(&self.rate);
        let mut line = InvoiceLine::new(self.description.clone(), qty, rate);
        line.item_id = self.item_id;
        line
    }
}

#[derive(Debug, Clone)]
pub struct InvoiceEditor {
    pub id: Option<i64>,
    pub number: String,
    pub client_id: Option<i64>,
    pub client_name: String,
    pub client_address: String,
    pub client_tax_id: String,
    pub reference: String,
    pub invoice_date: String,
    pub due_date: String,
    pub currency: String,
    pub discount_type: DiscountType,
    pub discount_rate: String,
    pub tax_name: String,
    pub tax_rate: String,
    pub status: InvoiceStatus,
    pub amount_paid: Decimal,
    pub notes: String,
    pub lines: Vec<LineEdit>,
    pub new_line: LineEdit,
}

impl InvoiceEditor {
    pub(super) fn new(number: String, settings: &Settings) -> Self {
        Self {
            id: None,
            number,
            client_id: None,
            client_name: String::new(),
            client_address: String::new(),
            client_tax_id: String::new(),
            reference: String::new(),
            invoice_date: today().to_string(),
            due_date: String::new(),
            currency: settings.default_currency.clone(),
            discount_type: DiscountType::None,
            discount_rate: "0".to_string(),
            tax_name: settings.default_tax_name.clone(),
            tax_rate: settings.default_tax_rate.to_string(),
            status: InvoiceStatus::Draft,
            amount_paid: Decimal::ZERO,
            notes: String::new(),
            lines: Vec::new(),
            new_line: LineEdit::default(),
        }
    }

    pub(super) fn from_invoice(inv: &Invoice) -> Self {
        Self {
            id: inv.id,
            number: inv.invoice_number.clone(),
            client_id: inv.client_id,
            client_name: inv.client_name.clone(),
            client_address: inv.client_address.clone(),
            client_tax_id: inv.client_tax_id.clone(),
            reference: inv.reference.clone(),
            invoice_date: inv.invoice_date.to_string(),
            due_date: inv.due_date.map(|d| d.to_string()).unwrap_or_default(),
            currency: inv.currency.clone(),
            discount_type: inv.discount_type,
            discount_rate: inv.discount_rate.to_string(),
            tax_name: inv.tax_name.clone(),
            tax_rate: inv.tax_rate.to_string(),
            status: inv.status,
            amount_paid: inv.amount_paid,
            notes: inv.notes.clone(),
            lines: inv
                .lines
                .iter()
                .map(|l| LineEdit {
                    item_id: l.item_id,
                    description: l.description.clone(),
                    qty: l.qty.to_string(),
                    rate: l.rate.to_string(),
                })
                .collect(),
            new_line: LineEdit::default(),
        }
    }

    pub fn to_invoice(&self) -> Invoice {
        let mut inv = Invoice::new(
            self.number.trim().to_string(),
            self.currency.clone(),
            parse_dec(&self.tax_rate),
            if self.tax_name.trim().is_empty() {
                "Tax".to_string()
            } else {
                self.tax_name.trim().to_string()
            },
        );
        inv.id = self.id;
        inv.client_id = self.client_id;
        inv.client_name = self.client_name.trim().to_string();
        inv.client_address = self.client_address.clone();
        inv.client_tax_id = self.client_tax_id.trim().to_string();
        inv.reference = self.reference.trim().to_string();
        inv.invoice_date = parse_date(&self.invoice_date);
        inv.due_date = parse_date_opt(&self.due_date);
        inv.notes = self.notes.clone();
        inv.discount_type = self.discount_type;
        inv.discount_rate = parse_dec(&self.discount_rate);
        inv.status = self.status;
        inv.amount_paid = self.amount_paid;
        inv.lines = self.lines.iter().map(|l| l.to_line()).collect();
        inv.compute_totals();
        inv
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        if self.number.trim().is_empty() {
            return Err("Invoice number is required".to_string());
        }
        if self.client_name.trim().is_empty() {
            return Err("Client name is required".to_string());
        }
        parse_date_strict(&self.invoice_date, "Invoice date")?;
        if !self.due_date.trim().is_empty() {
            parse_date_strict(&self.due_date, "Due date")?;
        }

        let tax =
            parse_decimal_optional(&self.tax_rate).map_err(|error| format!("Tax rate {error}"))?;
        if tax < Decimal::ZERO || tax > Decimal::from(100) {
            return Err("Tax rate must be between 0 and 100".to_string());
        }

        let discount = parse_decimal_optional(&self.discount_rate)
            .map_err(|error| format!("Discount {error}"))?;
        if discount < Decimal::ZERO {
            return Err("Discount cannot be negative".to_string());
        }
        if self.discount_type == DiscountType::Percent && discount > Decimal::from(100) {
            return Err("Percentage discount must be between 0 and 100".to_string());
        }

        if self.lines.is_empty() {
            return Err("Add at least one invoice line".to_string());
        }

        let mut subtotal = Decimal::ZERO;
        for (index, line) in self.lines.iter().enumerate() {
            let number = index + 1;
            if line.description.trim().is_empty() {
                return Err(format!("Line {number} needs a description"));
            }
            let qty = parse_decimal_strict(&line.qty)
                .map_err(|error| format!("Line {number} quantity {error}"))?;
            let rate = parse_decimal_strict(&line.rate)
                .map_err(|error| format!("Line {number} rate {error}"))?;
            if qty <= Decimal::ZERO {
                return Err(format!("Line {number} quantity must be greater than zero"));
            }
            if rate < Decimal::ZERO {
                return Err(format!("Line {number} rate cannot be negative"));
            }
            subtotal += qty * rate;
        }

        if self.discount_type == DiscountType::Flat && discount > subtotal {
            return Err("Flat discount cannot exceed the subtotal".to_string());
        }

        // A brand-new invoice has no payment rows yet, so it cannot honestly
        // be marked Paid. Existing invoices are reopened automatically by the
        // database when their total grows past the recorded payments.
        if self.id.is_none() && self.status == InvoiceStatus::Void {
            return Err(
                "A new invoice cannot be created as Void. Save it first, then void it.".to_string(),
            );
        }
        if self.id.is_none()
            && self.status == InvoiceStatus::Paid
            && !self.to_invoice().is_fully_paid()
        {
            return Err(
                "Record a payment before marking a new invoice Paid, or choose Sent.".to_string(),
            );
        }

        Ok(())
    }
}
