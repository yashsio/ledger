use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DiscountType {
    None,
    Percent,
    Flat,
}

impl DiscountType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiscountType::None => "",
            DiscountType::Percent => "percent",
            DiscountType::Flat => "flat",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s {
            "percent" => DiscountType::Percent,
            "flat" => DiscountType::Flat,
            _ => DiscountType::None,
        }
    }

    pub fn all() -> &'static [DiscountType] {
        &[
            DiscountType::None,
            DiscountType::Percent,
            DiscountType::Flat,
        ]
    }
}

impl std::fmt::Display for DiscountType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiscountType::None => write!(f, "None"),
            DiscountType::Percent => write!(f, "Percent"),
            DiscountType::Flat => write!(f, "Flat"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum InvoiceStatus {
    Draft,
    Sent,
    Paid,
    Overdue,
    Void,
}

impl InvoiceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            InvoiceStatus::Draft => "Draft",
            InvoiceStatus::Sent => "Sent",
            InvoiceStatus::Paid => "Paid",
            InvoiceStatus::Overdue => "Overdue",
            InvoiceStatus::Void => "Void",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s {
            "Draft" => InvoiceStatus::Draft,
            "Sent" => InvoiceStatus::Sent,
            "Paid" => InvoiceStatus::Paid,
            "Overdue" => InvoiceStatus::Overdue,
            "Void" => InvoiceStatus::Void,
            _ => InvoiceStatus::Draft,
        }
    }

    pub fn all() -> &'static [InvoiceStatus] {
        &[
            InvoiceStatus::Draft,
            InvoiceStatus::Sent,
            InvoiceStatus::Paid,
            InvoiceStatus::Overdue,
            InvoiceStatus::Void,
        ]
    }
}

impl std::fmt::Display for InvoiceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InvoiceLine {
    pub id: Option<i64>,
    pub item_id: Option<i64>,
    pub description: String,
    pub qty: Decimal,
    pub rate: Decimal,
    pub total: Decimal,
}

impl InvoiceLine {
    pub fn new(description: String, qty: Decimal, rate: Decimal) -> Self {
        let total = qty * rate;
        Self {
            id: None,
            item_id: None,
            description,
            qty,
            rate,
            total,
        }
    }

    pub fn from_item(item_id: i64, description: String, qty: Decimal, rate: Decimal) -> Self {
        let total = qty * rate;
        Self {
            id: None,
            item_id: Some(item_id),
            description,
            qty,
            rate,
            total,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Invoice {
    pub id: Option<i64>,
    pub client_id: Option<i64>,
    pub client_name: String,
    pub client_address: String,
    pub client_tax_id: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub invoice_number: String,
    pub reference: String,
    pub notes: String,
    pub currency: String,
    pub discount_rate: Decimal,
    pub discount_type: DiscountType,
    pub tax_rate: Decimal,
    pub tax_name: String,
    pub status: InvoiceStatus,
    pub amount_paid: Decimal,
    pub lines: Vec<InvoiceLine>,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub tax_amount: Decimal,
    pub grand_total: Decimal,
}

impl Invoice {
    pub fn new(
        invoice_number: String,
        currency: String,
        tax_rate: Decimal,
        tax_name: String,
    ) -> Self {
        Self {
            id: None,
            client_id: None,
            client_name: String::new(),
            client_address: String::new(),
            client_tax_id: String::new(),
            invoice_date: chrono::Local::now().date_naive(),
            due_date: None,
            invoice_number,
            reference: String::new(),
            notes: String::new(),
            currency,
            discount_rate: Decimal::ZERO,
            discount_type: DiscountType::None,
            tax_rate,
            tax_name,
            status: InvoiceStatus::Draft,
            amount_paid: Decimal::ZERO,
            lines: Vec::new(),
            subtotal: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            tax_amount: Decimal::ZERO,
            grand_total: Decimal::ZERO,
        }
    }

    pub fn compute_totals(&mut self) {
        self.subtotal = self.lines.iter().map(|l| l.total).sum();

        self.discount_amount = match self.discount_type {
            DiscountType::Percent => self.subtotal * self.discount_rate / Decimal::from(100),
            DiscountType::Flat => self.discount_rate,
            DiscountType::None => Decimal::ZERO,
        };

        let taxable = self.subtotal - self.discount_amount;
        self.tax_amount = taxable * self.tax_rate / Decimal::from(100);
        self.grand_total = taxable + self.tax_amount;
    }

    pub fn balance_due(&self) -> Decimal {
        (self.grand_total - self.amount_paid).max(Decimal::ZERO)
    }

    pub fn is_fully_paid(&self) -> bool {
        self.grand_total > Decimal::ZERO && self.amount_paid >= self.grand_total
    }
}

pub const CURRENCIES: &[(&str, &str)] = &[
    ("$", "USD"),
    ("EUR", "EUR"),
    ("GBP", "GBP"),
    ("JPY", "JPY"),
    ("₹", "INR"),
    ("A$", "AUD"),
    ("C$", "CAD"),
];

pub const TAX_NAMES: &[&str] = &["Tax", "VAT", "GST", "Sales Tax", "Service Tax"];

#[cfg(test)]
mod tests {
    use super::*;

    fn make_invoice(tax_rate: Decimal, tax_name: &str) -> Invoice {
        Invoice::new(
            "INV-001".to_string(),
            "$".to_string(),
            tax_rate,
            tax_name.to_string(),
        )
    }

    #[test]
    fn test_compute_totals_no_discount_no_tax() {
        let mut inv = make_invoice(Decimal::ZERO, "Tax");
        inv.lines.push(InvoiceLine::new(
            "A".to_string(),
            Decimal::from(2),
            Decimal::from(100),
        ));
        inv.lines.push(InvoiceLine::new(
            "B".to_string(),
            Decimal::from(1),
            Decimal::from(50),
        ));
        inv.compute_totals();

        assert_eq!(inv.subtotal, Decimal::from(250));
        assert_eq!(inv.discount_amount, Decimal::ZERO);
        assert_eq!(inv.tax_amount, Decimal::ZERO);
        assert_eq!(inv.grand_total, Decimal::from(250));
    }

    #[test]
    fn test_compute_totals_with_tax() {
        let mut inv = make_invoice(Decimal::from(10), "Tax");
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();

        assert_eq!(inv.subtotal, Decimal::from(100));
        assert_eq!(inv.tax_amount, Decimal::from(10));
        assert_eq!(inv.grand_total, Decimal::from(110));
    }

    #[test]
    fn test_compute_totals_percent_discount() {
        let mut inv = make_invoice(Decimal::from(10), "Tax");
        inv.discount_rate = Decimal::from(20);
        inv.discount_type = DiscountType::Percent;
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(500),
        ));
        inv.compute_totals();

        assert_eq!(inv.subtotal, Decimal::from(500));
        assert_eq!(inv.discount_amount, Decimal::from(100)); // 20% of 500
                                                             // taxable = 400, tax = 10% of 400 = 40
        assert_eq!(inv.tax_amount, Decimal::from(40));
        assert_eq!(inv.grand_total, Decimal::from(440));
    }

    #[test]
    fn test_compute_totals_flat_discount() {
        let mut inv = make_invoice(Decimal::from(10), "Tax");
        inv.discount_rate = Decimal::from(50);
        inv.discount_type = DiscountType::Flat;
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(200),
        ));
        inv.compute_totals();

        assert_eq!(inv.subtotal, Decimal::from(200));
        assert_eq!(inv.discount_amount, Decimal::from(50));
        // taxable = 150, tax = 10% of 150 = 15
        assert_eq!(inv.tax_amount, Decimal::from(15));
        assert_eq!(inv.grand_total, Decimal::from(165));
    }

    #[test]
    fn test_balance_due() {
        let mut inv = make_invoice(Decimal::ZERO, "Tax");
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        inv.amount_paid = Decimal::from(30);

        assert_eq!(inv.balance_due(), Decimal::from(70));
    }

    #[test]
    fn test_balance_due_overpaid() {
        let mut inv = make_invoice(Decimal::ZERO, "Tax");
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();
        inv.amount_paid = Decimal::from(150);

        // balance_due should not go negative
        assert_eq!(inv.balance_due(), Decimal::ZERO);
    }

    #[test]
    fn test_is_fully_paid() {
        let mut inv = make_invoice(Decimal::ZERO, "Tax");
        inv.lines.push(InvoiceLine::new(
            "Service".to_string(),
            Decimal::ONE,
            Decimal::from(100),
        ));
        inv.compute_totals();

        inv.amount_paid = Decimal::from(50);
        assert!(!inv.is_fully_paid());

        inv.amount_paid = Decimal::from(100);
        assert!(inv.is_fully_paid());

        inv.amount_paid = Decimal::from(150);
        assert!(inv.is_fully_paid());
    }

    #[test]
    fn test_zero_total_invoice_is_not_fully_paid() {
        let inv = make_invoice(Decimal::ZERO, "Tax");
        assert_eq!(inv.grand_total, Decimal::ZERO);
        assert!(!inv.is_fully_paid());
    }

    #[test]
    fn test_invoice_line_new() {
        let line = InvoiceLine::new("Widget".to_string(), Decimal::from(5), Decimal::from(20));
        assert_eq!(line.total, Decimal::from(100));
        assert!(line.item_id.is_none());
        assert!(line.id.is_none());
    }

    #[test]
    fn test_invoice_line_from_item() {
        let line = InvoiceLine::from_item(
            42,
            "Widget".to_string(),
            Decimal::from(3),
            Decimal::from(25),
        );
        assert_eq!(line.item_id, Some(42));
        assert_eq!(line.total, Decimal::from(75));
    }

    #[test]
    fn test_discount_type_from_str() {
        assert_eq!(DiscountType::from_str("percent"), DiscountType::Percent);
        assert_eq!(DiscountType::from_str("flat"), DiscountType::Flat);
        assert_eq!(DiscountType::from_str(""), DiscountType::None);
        assert_eq!(DiscountType::from_str("invalid"), DiscountType::None);
    }

    #[test]
    fn test_invoice_status_from_str() {
        assert_eq!(InvoiceStatus::from_str("Draft"), InvoiceStatus::Draft);
        assert_eq!(InvoiceStatus::from_str("Paid"), InvoiceStatus::Paid);
        assert_eq!(InvoiceStatus::from_str("Overdue"), InvoiceStatus::Overdue);
        assert_eq!(InvoiceStatus::from_str("unknown"), InvoiceStatus::Draft);
    }

    #[test]
    fn test_invoice_new_defaults() {
        let inv = Invoice::new(
            "INV-001".to_string(),
            "EUR".to_string(),
            Decimal::from(15),
            "VAT".to_string(),
        );
        assert_eq!(inv.invoice_number, "INV-001");
        assert_eq!(inv.currency, "EUR");
        assert_eq!(inv.tax_rate, Decimal::from(15));
        assert_eq!(inv.tax_name, "VAT");
        assert_eq!(inv.status, InvoiceStatus::Draft);
        assert_eq!(inv.amount_paid, Decimal::ZERO);
        assert!(inv.lines.is_empty());
    }
}
