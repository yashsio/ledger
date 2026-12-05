use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Navigation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Invoices,
    Clients,
    Items,
    Expenses,
    Payments,
    Reports,
    Settings,
}

impl Screen {
    pub fn all() -> [Screen; 8] {
        [
            Screen::Dashboard,
            Screen::Invoices,
            Screen::Clients,
            Screen::Items,
            Screen::Expenses,
            Screen::Payments,
            Screen::Reports,
            Screen::Settings,
        ]
    }

    pub fn title(&self) -> &'static str {
        match self {
            Screen::Dashboard => "Dashboard",
            Screen::Invoices => "Invoices",
            Screen::Clients => "Clients",
            Screen::Items => "Items & Services",
            Screen::Expenses => "Expenses",
            Screen::Payments => "Payments",
            Screen::Reports => "Reports",
            Screen::Settings => "Settings",
        }
    }
}

// ---------------------------------------------------------------------------
// Toasts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub kind: ToastKind,
    pub message: String,
}

// ---------------------------------------------------------------------------
// Form field selectors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub enum ClientField {
    Name,
    Email,
    Phone,
    Address,
    TaxId,
    Notes,
}

#[derive(Debug, Clone, Copy)]
pub enum ItemField {
    Name,
    Description,
    UnitPrice,
    TaxRate,
    Unit,
}

#[derive(Debug, Clone, Copy)]
pub enum ExpenseField {
    Date,
    Description,
    Vendor,
    Amount,
    Reference,
    Notes,
}

#[derive(Debug, Clone, Copy)]
pub enum InvoiceField {
    Number,
    Reference,
    ClientName,
    ClientAddress,
    ClientTaxId,
    InvoiceDate,
    DueDate,
    TaxName,
    TaxRate,
    DiscountRate,
    Notes,
}

#[derive(Debug, Clone, Copy)]
pub enum PaymentField {
    Date,
    Amount,
    Reference,
    Notes,
}

#[derive(Debug, Clone, Copy)]
pub enum SettingsField {
    CompanyName,
    CompanyAddress,
    CompanyPhone,
    CompanyEmail,
    CompanyTaxId,
    CompanyLogoPath,
    TaxName,
    TaxRate,
    BankName,
    BankAccountName,
    BankAccountNumber,
    BankIban,
    BankSwift,
    PaymentLink,
}

#[derive(Debug, Clone, Copy)]
pub enum LineField {
    Description,
    Qty,
    Rate,
}

// ---------------------------------------------------------------------------
// Modals
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum DeleteTarget {
    Client(i64),
    Item(i64),
    Expense(i64),
    Invoice(i64),
    Payment(i64),
}

#[derive(Debug, Clone)]
pub enum Modal {
    None,
    Client,
    Item,
    Expense,
    Invoice,
    Payments,
    Confirm {
        title: String,
        message: String,
        target: DeleteTarget,
    },
    ConfirmRestore {
        path: PathBuf,
    },
    RecoveryKey {
        key: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangePreset {
    ThisMonth,
    LastMonth,
    ThisQuarter,
    ThisYear,
    LastYear,
    AllTime,
    Custom,
}

impl RangePreset {
    pub fn label(&self) -> &'static str {
        match self {
            RangePreset::ThisMonth => "This Month",
            RangePreset::LastMonth => "Last Month",
            RangePreset::ThisQuarter => "This Quarter",
            RangePreset::ThisYear => "This Year",
            RangePreset::LastYear => "Last Year",
            RangePreset::AllTime => "All Time",
            RangePreset::Custom => "Custom",
        }
    }

    pub fn all() -> [RangePreset; 7] {
        [
            RangePreset::ThisMonth,
            RangePreset::LastMonth,
            RangePreset::ThisQuarter,
            RangePreset::ThisYear,
            RangePreset::LastYear,
            RangePreset::AllTime,
            RangePreset::Custom,
        ]
    }
}

/// A `(id, name)` pair used by `pick_list` widgets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameChoice(pub i64, pub String);

impl std::fmt::Display for NameChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.1)
    }
}
