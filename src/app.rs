use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use chrono::{Datelike, Local, NaiveDate};
use iced::{Element, Size, Subscription, Task, Theme};
use rust_decimal::Decimal;

use crate::db::audit::AuditEntry;
use crate::db::backup;
use crate::db::recovery;
use crate::db::reports::{ClientStatement, OutstandingInvoice, ProfitLossReport, RevenueByPeriod};
use crate::db::Database;
use crate::models::{
    Client, DiscountType, Expense, Invoice, InvoiceLine, InvoiceStatus, Item, Payment, Settings,
    CURRENCIES, EXPENSE_CATEGORIES,
};
use crate::pdf::{PdfExporter, PrintPdfExporter};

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
    fn from_client(c: &Client) -> Self {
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

    fn to_client(&self) -> Client {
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
    fn from_item(i: &Item) -> Self {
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

    fn to_item(&self) -> Item {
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
    fn from_expense(e: &Expense) -> Self {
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

    fn new_default() -> Self {
        Self {
            date: today().to_string(),
            category: "General".to_string(),
            ..Default::default()
        }
    }

    fn to_expense(&self) -> Expense {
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
    fn new_default(amount: Decimal) -> Self {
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
    fn to_line(&self) -> InvoiceLine {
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
    fn new(number: String, settings: &Settings) -> Self {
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

    fn from_invoice(inv: &Invoice) -> Self {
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

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    ToggleTheme,
    ToastTick,
    DismissToast,

    // search + selection
    ClientSearch(String),
    SelectClient(i64),
    ItemSearch(String),
    SelectItem(i64),
    ExpenseSearch(String),
    ExpenseCategory(String),
    SelectExpense(i64),
    InvoiceSearch(String),
    InvoiceStatusFilter(String),
    SelectInvoice(i64),
    PaymentSearch(String),

    // open / create
    NewClient,
    EditClient(i64),
    AskDeleteClient(i64),
    NewItem,
    EditItem(i64),
    AskDeleteItem(i64),
    NewExpense,
    EditExpense(i64),
    AskDeleteExpense(i64),
    NewInvoice,
    EditInvoice(i64),
    AskDeleteInvoice(i64),
    ExportInvoicePdf(i64),
    OpenPayments(i64),
    AskDeletePayment(i64),

    // modal lifecycle
    CloseModal,
    SaveClient,
    SaveItem,
    SaveExpense,
    SaveInvoice,
    SavePayment,
    ConfirmDelete,

    // field edits
    ClientField(ClientField, String),
    ItemField(ItemField, String),
    ItemActive(bool),
    ExpenseField(ExpenseField, String),
    InvoiceField(InvoiceField, String),
    PaymentField(PaymentField, String),
    SettingsField(SettingsField, String),
    SetInvoiceClient(Option<i64>),
    SetInvoiceCurrency(String),
    SetInvoiceStatus(InvoiceStatus),
    SetInvoiceDiscountType(DiscountType),
    SetExpenseCategory(String),
    SetPaymentMethod(String),
    SetDefaultCurrency(String),
    PickLogo,
    ClearLogo,

    // line editor
    AddLine,
    RemoveLine(usize),
    LineField(usize, LineField, String),
    NewLineField(LineField, String),
    AddCatalogLine(i64),

    // reports
    SetRange(RangePreset),
    SetReportStart(String),
    SetReportEnd(String),
    ExportProfitLossCsv,
    ExportOutstandingCsv,
    ExportClientStatementsCsv,

    // settings
    SaveSettings,

    // data safety
    BackupNow,
    PickRestore,
    ConfirmRestore,
    ExportJson,

    // encryption
    UnlockInput(String),
    UnlockSubmit,
    LockNow,
    EncryptPassphrase(String),
    EncryptConfirm(String),
    EnableEncryption,
    ToggleRecoveryMode,
    RecoveryInput(String),
    RecoverySubmit,
    CopyRecoveryKey,
    ChangePassphrase(String),
    ChangePassphraseConfirm(String),
    SaveNewPassphrase,
    RegenerateRecoveryKey,
}

// ---------------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------------

pub struct App {
    pub db: Database,

    pub screen: Screen,
    pub dark_mode: bool,
    pub modal: Modal,
    pub toast: Option<Toast>,
    toast_ttl: u8,

    // cached data
    pub clients: Vec<Client>,
    pub items: Vec<Item>,
    pub expenses: Vec<Expense>,
    pub invoices: Vec<Invoice>,
    pub payments: Vec<Payment>,
    pub settings: Settings,
    pub client_balances: HashMap<i64, Decimal>,

    // analytics
    pub revenue: Vec<RevenueByPeriod>,
    pub outstanding: Vec<OutstandingInvoice>,
    pub statements: Vec<ClientStatement>,
    pub profit_loss: Option<ProfitLossReport>,

    // search / filters
    pub client_search: String,
    pub item_search: String,
    pub expense_search: String,
    pub expense_category: String,
    pub invoice_search: String,
    pub invoice_status_filter: String,
    pub payment_search: String,

    // selection
    pub selected_client: Option<i64>,
    pub selected_item: Option<i64>,
    pub selected_expense: Option<i64>,
    pub selected_invoice: Option<i64>,

    // forms
    pub client_form: ClientForm,
    pub item_form: ItemForm,
    pub expense_form: ExpenseForm,
    pub editor: InvoiceEditor,
    pub payment_form: PaymentForm,
    pub payment_invoice: Option<i64>,
    pub modal_payments: Vec<Payment>,

    // data safety
    pub backups: Vec<PathBuf>,
    pub audit: Vec<AuditEntry>,

    // encryption
    pub locked: bool,
    pub db_key: Option<String>,
    pub unlock_passphrase: String,
    pub unlock_error: Option<String>,
    pub encrypt_passphrase: String,
    pub encrypt_confirm: String,
    pub recovery_mode: bool,
    pub recovery_input: String,
    pub new_passphrase: String,
    pub new_passphrase_confirm: String,

    // reports range
    pub range: RangePreset,
    pub range_start: String,
    pub range_end: String,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        let path = database_path();
        let encrypted = Database::is_encrypted(&path);
        if !encrypted && path.exists() {
            // Clear a marker left behind by an interrupted or manual restore.
            let _ = std::fs::remove_file(encryption_marker());
        }
        // While locked we hold an empty in-memory database so the UI never
        // touches the encrypted file without a key.
        let db = if encrypted {
            Database::open(Path::new(":memory:")).expect("failed to open temporary database")
        } else {
            Database::open(&path).expect("failed to open ledger database")
        };
        let (range_start, range_end) = range_dates(RangePreset::ThisYear);
        let mut app = Self {
            db,
            screen: Screen::Dashboard,
            dark_mode: false,
            modal: Modal::None,
            toast: None,
            toast_ttl: 0,
            clients: Vec::new(),
            items: Vec::new(),
            expenses: Vec::new(),
            invoices: Vec::new(),
            payments: Vec::new(),
            settings: Settings::default(),
            client_balances: HashMap::new(),
            revenue: Vec::new(),
            outstanding: Vec::new(),
            statements: Vec::new(),
            profit_loss: None,
            client_search: String::new(),
            item_search: String::new(),
            expense_search: String::new(),
            expense_category: String::new(),
            invoice_search: String::new(),
            invoice_status_filter: "All".to_string(),
            payment_search: String::new(),
            selected_client: None,
            selected_item: None,
            selected_expense: None,
            selected_invoice: None,
            client_form: ClientForm::default(),
            item_form: ItemForm::default(),
            expense_form: ExpenseForm::new_default(),
            editor: InvoiceEditor::new("INV-001".to_string(), &Settings::default()),
            payment_form: PaymentForm::default(),
            payment_invoice: None,
            modal_payments: Vec::new(),
            backups: Vec::new(),
            audit: Vec::new(),
            locked: encrypted,
            db_key: None,
            unlock_passphrase: String::new(),
            unlock_error: None,
            encrypt_passphrase: String::new(),
            encrypt_confirm: String::new(),
            recovery_mode: false,
            recovery_input: String::new(),
            new_passphrase: String::new(),
            new_passphrase_confirm: String::new(),
            range: RangePreset::ThisYear,
            range_start,
            range_end,
        };
        // Keep a rolling daily snapshot so a bad edit or failed upgrade is
        // always recoverable. Failures are non-fatal.
        if !encrypted {
            let _ = backup::automatic_backup(&app.db.conn, &backup_dir(), 24);
            app.refresh();
        }
        app
    }

    // -- lifecycle --------------------------------------------------------

    pub fn boot() -> (Self, Task<Message>) {
        (Self::new(), Task::none())
    }

    pub fn run() -> iced::Result {
        iced::application(App::boot, App::update, App::view)
            .title(App::window_title)
            .theme(App::theme)
            .subscription(App::subscription)
            .window_size(Size::new(1360.0, 860.0))
            .resizable(true)
            .run()
    }

    pub fn window_title(&self) -> String {
        let name = if self.settings.company_name.trim().is_empty() {
            "Ledger".to_string()
        } else {
            self.settings.company_name.clone()
        };
        format!("{} — {}", name, self.screen.title())
    }

    pub fn theme(&self) -> Theme {
        crate::ui::theme::app_theme(self.dark_mode)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if self.toast.is_some() {
            iced::time::every(Duration::from_secs(1)).map(|_| Message::ToastTick)
        } else {
            Subscription::none()
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::ui::view(self)
    }

    // -- data refresh -----------------------------------------------------

    pub fn refresh(&mut self) {
        self.clients = self.db.get_all_clients().unwrap_or_default();
        self.items = self.db.get_all_items().unwrap_or_default();
        self.expenses = self.db.get_all_expenses().unwrap_or_default();
        self.invoices = self.db.get_all_invoices().unwrap_or_default();
        self.payments = self.db.get_all_payments().unwrap_or_default();
        self.settings = self.db.get_settings().unwrap_or_default();
        self.backups = backup::backups(&backup_dir()).unwrap_or_default();
        self.audit = self.db.recent_audit(8).unwrap_or_default();

        let mut balances: HashMap<i64, Decimal> = HashMap::new();
        for inv in &self.invoices {
            if inv.status == InvoiceStatus::Void {
                continue;
            }
            if let Some(cid) = inv.client_id {
                *balances.entry(cid).or_insert(Decimal::ZERO) += inv.balance_due();
            }
        }
        self.client_balances = balances;

        self.refresh_analytics();
    }

    pub fn refresh_analytics(&mut self) {
        self.revenue = self.db.get_revenue_by_month(12).unwrap_or_default();
        self.outstanding = self.db.get_outstanding_invoices().unwrap_or_default();
        self.statements = self.db.get_client_statements().unwrap_or_default();
        self.profit_loss = self
            .db
            .get_profit_loss(&self.range_start, &self.range_end)
            .ok();
    }

    // -- feedback ---------------------------------------------------------

    fn toast_ok(&mut self, msg: impl Into<String>) {
        self.toast = Some(Toast {
            kind: ToastKind::Success,
            message: msg.into(),
        });
        self.toast_ttl = 3;
    }

    fn toast_err(&mut self, msg: impl Into<String>) {
        self.toast = Some(Toast {
            kind: ToastKind::Error,
            message: msg.into(),
        });
        self.toast_ttl = 4;
    }

    // -- helpers ----------------------------------------------------------

    pub fn data_dir() -> PathBuf {
        data_directory()
    }

    pub fn invoice_number_for(&self, id: i64) -> String {
        self.invoices
            .iter()
            .find(|i| i.id == Some(id))
            .map(|i| i.invoice_number.clone())
            .unwrap_or_else(|| format!("#{}", id))
    }

    pub fn item_name_for(&self, id: i64) -> String {
        self.items
            .iter()
            .find(|i| i.id == Some(id))
            .map(|i| i.name.clone())
            .unwrap_or_default()
    }

    pub fn filtered_clients(&self) -> Vec<&Client> {
        let q = self.client_search.to_lowercase();
        self.clients
            .iter()
            .filter(|c| {
                q.is_empty()
                    || c.name.to_lowercase().contains(&q)
                    || c.email.to_lowercase().contains(&q)
                    || c.phone.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn filtered_items(&self) -> Vec<&Item> {
        let q = self.item_search.to_lowercase();
        self.items
            .iter()
            .filter(|i| {
                q.is_empty()
                    || i.name.to_lowercase().contains(&q)
                    || i.description.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn filtered_expenses(&self) -> Vec<&Expense> {
        let q = self.expense_search.to_lowercase();
        self.expenses
            .iter()
            .filter(|e| {
                let text_ok = q.is_empty()
                    || e.description.to_lowercase().contains(&q)
                    || e.vendor.to_lowercase().contains(&q)
                    || e.category.to_lowercase().contains(&q);
                let cat_ok = self.expense_category.is_empty()
                    || self.expense_category == "All"
                    || e.category == self.expense_category;
                text_ok && cat_ok
            })
            .collect()
    }

    pub fn filtered_invoices(&self) -> Vec<&Invoice> {
        let q = self.invoice_search.to_lowercase();
        self.invoices
            .iter()
            .filter(|i| {
                let text_ok = q.is_empty()
                    || i.invoice_number.to_lowercase().contains(&q)
                    || i.client_name.to_lowercase().contains(&q);
                let status_ok = self.invoice_status_filter == "All"
                    || i.status.as_str() == self.invoice_status_filter;
                text_ok && status_ok
            })
            .collect()
    }

    pub fn filtered_payments(&self) -> Vec<&Payment> {
        let q = self.payment_search.to_lowercase();
        self.payments
            .iter()
            .filter(|p| {
                q.is_empty()
                    || p.method.to_lowercase().contains(&q)
                    || p.reference.to_lowercase().contains(&q)
                    || self
                        .invoice_number_for(p.invoice_id)
                        .to_lowercase()
                        .contains(&q)
            })
            .collect()
    }

    pub fn active_items(&self) -> Vec<Item> {
        self.items.iter().filter(|i| i.is_active).cloned().collect()
    }

    pub fn selected_client(&self) -> Option<&Client> {
        let id = self.selected_client?;
        self.clients.iter().find(|c| c.id == Some(id))
    }

    pub fn selected_invoice(&self) -> Option<&Invoice> {
        let id = self.selected_invoice?;
        self.invoices.iter().find(|i| i.id == Some(id))
    }
}

// ---------------------------------------------------------------------------
// Update
// ---------------------------------------------------------------------------

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        if self.locked {
            match message {
                Message::UnlockInput(value) => self.unlock_passphrase = value,
                Message::UnlockSubmit => self.try_unlock(),
                Message::ToggleRecoveryMode => {
                    self.recovery_mode = !self.recovery_mode;
                    self.unlock_error = None;
                }
                Message::RecoveryInput(value) => self.recovery_input = value,
                Message::RecoverySubmit => self.try_recovery_unlock(),
                _ => {}
            }
            return Task::none();
        }
        match message {
            Message::Navigate(screen) => {
                self.screen = screen;
                if screen == Screen::Reports {
                    self.refresh_analytics();
                }
            }
            Message::ToggleTheme => self.dark_mode = !self.dark_mode,
            Message::DismissToast => {
                self.toast = None;
                self.toast_ttl = 0;
            }
            Message::ToastTick => {
                if self.toast.is_some() {
                    self.toast_ttl = self.toast_ttl.saturating_sub(1);
                    if self.toast_ttl == 0 {
                        self.toast = None;
                    }
                }
            }

            // search / selection -------------------------------------------------
            Message::ClientSearch(v) => self.client_search = v,
            Message::SelectClient(id) => self.selected_client = Some(id),
            Message::ItemSearch(v) => self.item_search = v,
            Message::SelectItem(id) => self.selected_item = Some(id),
            Message::ExpenseSearch(v) => self.expense_search = v,
            Message::ExpenseCategory(v) => self.expense_category = v,
            Message::SelectExpense(id) => self.selected_expense = Some(id),
            Message::InvoiceSearch(v) => self.invoice_search = v,
            Message::InvoiceStatusFilter(v) => self.invoice_status_filter = v,
            Message::SelectInvoice(id) => self.selected_invoice = Some(id),
            Message::PaymentSearch(v) => self.payment_search = v,

            // clients ------------------------------------------------------------
            Message::NewClient => {
                self.client_form = ClientForm::default();
                self.modal = Modal::Client;
            }
            Message::EditClient(id) => {
                if let Some(c) = self.clients.iter().find(|c| c.id == Some(id)) {
                    self.client_form = ClientForm::from_client(c);
                    self.modal = Modal::Client;
                }
            }
            Message::AskDeleteClient(id) => {
                let name = self
                    .clients
                    .iter()
                    .find(|c| c.id == Some(id))
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                self.modal = Modal::Confirm {
                    title: "Delete client".to_string(),
                    message: format!("Delete \"{}\"? This cannot be undone.", name),
                    target: DeleteTarget::Client(id),
                };
            }
            Message::ClientField(field, v) => match field {
                ClientField::Name => self.client_form.name = v,
                ClientField::Email => self.client_form.email = v,
                ClientField::Phone => self.client_form.phone = v,
                ClientField::Address => self.client_form.address = v,
                ClientField::TaxId => self.client_form.tax_id = v,
                ClientField::Notes => self.client_form.notes = v,
            },
            Message::SaveClient => {
                let client = self.client_form.to_client();
                if client.name.is_empty() {
                    self.toast_err("Client name is required");
                } else {
                    let result = match client.id {
                        Some(_) => self.db.update_client(&client),
                        None => self.db.insert_client(&client).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Client saved");
                            self.refresh();
                        }
                        Err(e) => self.toast_err(format!("Could not save client: {}", e)),
                    }
                }
            }

            // items --------------------------------------------------------------
            Message::NewItem => {
                self.item_form = ItemForm {
                    unit: "unit".to_string(),
                    is_active: true,
                    ..Default::default()
                };
                self.modal = Modal::Item;
            }
            Message::EditItem(id) => {
                if let Some(i) = self.items.iter().find(|i| i.id == Some(id)) {
                    self.item_form = ItemForm::from_item(i);
                    self.modal = Modal::Item;
                }
            }
            Message::AskDeleteItem(id) => {
                let name = self
                    .items
                    .iter()
                    .find(|i| i.id == Some(id))
                    .map(|i| i.name.clone())
                    .unwrap_or_default();
                self.modal = Modal::Confirm {
                    title: "Delete item".to_string(),
                    message: format!("Delete \"{}\"? This cannot be undone.", name),
                    target: DeleteTarget::Item(id),
                };
            }
            Message::ItemField(field, v) => match field {
                ItemField::Name => self.item_form.name = v,
                ItemField::Description => self.item_form.description = v,
                ItemField::UnitPrice => self.item_form.unit_price = v,
                ItemField::TaxRate => self.item_form.tax_rate = v,
                ItemField::Unit => self.item_form.unit = v,
            },
            Message::ItemActive(v) => self.item_form.is_active = v,
            Message::SaveItem => {
                let item = self.item_form.to_item();
                if item.name.is_empty() {
                    self.toast_err("Item name is required");
                } else {
                    let result = match item.id {
                        Some(_) => self.db.update_item(&item),
                        None => self.db.insert_item(&item).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Item saved");
                            self.refresh();
                        }
                        Err(e) => self.toast_err(format!("Could not save item: {}", e)),
                    }
                }
            }

            // expenses -----------------------------------------------------------
            Message::NewExpense => {
                self.expense_form = ExpenseForm::new_default();
                self.modal = Modal::Expense;
            }
            Message::EditExpense(id) => {
                if let Some(e) = self.expenses.iter().find(|e| e.id == Some(id)) {
                    self.expense_form = ExpenseForm::from_expense(e);
                    self.modal = Modal::Expense;
                }
            }
            Message::AskDeleteExpense(id) => {
                let desc = self
                    .expenses
                    .iter()
                    .find(|e| e.id == Some(id))
                    .map(|e| e.description.clone())
                    .unwrap_or_default();
                self.modal = Modal::Confirm {
                    title: "Delete expense".to_string(),
                    message: format!("Delete \"{}\"? This cannot be undone.", desc),
                    target: DeleteTarget::Expense(id),
                };
            }
            Message::ExpenseField(field, v) => match field {
                ExpenseField::Date => self.expense_form.date = v,
                ExpenseField::Description => self.expense_form.description = v,
                ExpenseField::Vendor => self.expense_form.vendor = v,
                ExpenseField::Amount => self.expense_form.amount = v,
                ExpenseField::Reference => self.expense_form.reference = v,
                ExpenseField::Notes => self.expense_form.notes = v,
            },
            Message::SetExpenseCategory(v) => self.expense_form.category = v,
            Message::SaveExpense => {
                let expense = self.expense_form.to_expense();
                if expense.description.is_empty() {
                    self.toast_err("Description is required");
                } else {
                    let result = match expense.id {
                        Some(_) => self.db.update_expense(&expense),
                        None => self.db.insert_expense(&expense).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Expense saved");
                            self.refresh();
                        }
                        Err(e) => self.toast_err(format!("Could not save expense: {}", e)),
                    }
                }
            }

            // invoices -----------------------------------------------------------
            Message::NewInvoice => {
                let number = self
                    .db
                    .next_invoice_number()
                    .unwrap_or_else(|_| "INV-001".to_string());
                self.editor = InvoiceEditor::new(number, &self.settings);
                self.modal = Modal::Invoice;
            }
            Message::EditInvoice(id) => {
                if let Some(inv) = self.invoices.iter().find(|i| i.id == Some(id)) {
                    self.editor = InvoiceEditor::from_invoice(inv);
                    self.modal = Modal::Invoice;
                }
            }
            Message::AskDeleteInvoice(id) => {
                let number = self.invoice_number_for(id);
                self.modal = Modal::Confirm {
                    title: "Delete invoice".to_string(),
                    message: format!("Delete invoice {}? This cannot be undone.", number),
                    target: DeleteTarget::Invoice(id),
                };
            }
            Message::ExportInvoicePdf(id) => {
                let settings = self.settings.clone();
                match self.db.get_invoice(id) {
                    Ok(invoice) => {
                        let dir = data_directory().join("invoices");
                        let _ = std::fs::create_dir_all(&dir);
                        crate::utils::restrict_dir(&dir);
                        let safe = sanitize_filename(&invoice.invoice_number);
                        let path = dir.join(format!("{}.pdf", safe));
                        let exporter = PrintPdfExporter;
                        match exporter.export_invoice(&invoice, &settings, &path) {
                            Ok(()) => {
                                crate::utils::restrict_file(&path);
                                self.toast_ok(format!("Exported {}", path.display()));
                            }
                            Err(e) => self.toast_err(format!("PDF export failed: {}", e)),
                        }
                    }
                    Err(e) => self.toast_err(format!("Invoice not found: {}", e)),
                }
            }
            Message::InvoiceField(field, v) => match field {
                InvoiceField::Number => self.editor.number = v,
                InvoiceField::Reference => self.editor.reference = v,
                InvoiceField::ClientName => self.editor.client_name = v,
                InvoiceField::ClientAddress => self.editor.client_address = v,
                InvoiceField::ClientTaxId => self.editor.client_tax_id = v,
                InvoiceField::InvoiceDate => self.editor.invoice_date = v,
                InvoiceField::DueDate => self.editor.due_date = v,
                InvoiceField::TaxName => self.editor.tax_name = v,
                InvoiceField::TaxRate => self.editor.tax_rate = v,
                InvoiceField::DiscountRate => self.editor.discount_rate = v,
                InvoiceField::Notes => self.editor.notes = v,
            },
            Message::SetInvoiceClient(id) => {
                self.editor.client_id = id;
                if let Some(cid) = id {
                    if let Some(c) = self.clients.iter().find(|c| c.id == Some(cid)) {
                        self.editor.client_name = c.name.clone();
                        self.editor.client_address = c.address.clone();
                        self.editor.client_tax_id = c.tax_id.clone();
                    }
                }
            }
            Message::SetInvoiceCurrency(v) => self.editor.currency = v,
            Message::SetInvoiceStatus(v) => self.editor.status = v,
            Message::SetInvoiceDiscountType(v) => self.editor.discount_type = v,
            Message::AddLine => {
                let line = self.editor.new_line.to_line();
                if !line.description.trim().is_empty() || line.total != Decimal::ZERO {
                    self.editor.lines.push(self.editor.new_line.clone());
                    self.editor.new_line = LineEdit::default();
                }
            }
            Message::RemoveLine(idx) => {
                if idx < self.editor.lines.len() {
                    self.editor.lines.remove(idx);
                }
            }
            Message::LineField(idx, field, v) => {
                if let Some(line) = self.editor.lines.get_mut(idx) {
                    match field {
                        LineField::Description => line.description = v,
                        LineField::Qty => line.qty = v,
                        LineField::Rate => line.rate = v,
                    }
                }
            }
            Message::NewLineField(field, v) => match field {
                LineField::Description => self.editor.new_line.description = v,
                LineField::Qty => self.editor.new_line.qty = v,
                LineField::Rate => self.editor.new_line.rate = v,
            },
            Message::AddCatalogLine(id) => {
                if let Some(item) = self
                    .active_items()
                    .iter()
                    .find(|i| i.id == Some(id))
                    .cloned()
                {
                    self.editor.lines.push(LineEdit {
                        item_id: item.id,
                        description: item.name.clone(),
                        qty: "1".to_string(),
                        rate: item.unit_price.to_string(),
                    });
                }
            }
            Message::SaveInvoice => {
                let invoice = self.editor.to_invoice();
                if invoice.invoice_number.is_empty() {
                    self.toast_err("Invoice number is required");
                } else if invoice.client_name.is_empty() {
                    self.toast_err("Client name is required");
                } else {
                    let result = match invoice.id {
                        Some(_) => self.db.update_invoice(&invoice),
                        None => self.db.insert_invoice(&invoice).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Invoice saved");
                            self.refresh();
                        }
                        Err(e) => self.toast_err(format!("Could not save invoice: {}", e)),
                    }
                }
            }

            // payments -----------------------------------------------------------
            Message::OpenPayments(id) => {
                let invoice = self.db.get_invoice(id).ok();
                let due = invoice
                    .as_ref()
                    .map(|i| i.balance_due())
                    .unwrap_or(Decimal::ZERO);
                self.payment_invoice = Some(id);
                self.payment_form = PaymentForm::new_default(due);
                self.modal_payments = self.db.get_payments_for_invoice(id).unwrap_or_default();
                self.modal = Modal::Payments;
            }
            Message::PaymentField(field, v) => match field {
                PaymentField::Date => self.payment_form.date = v,
                PaymentField::Amount => self.payment_form.amount = v,
                PaymentField::Reference => self.payment_form.reference = v,
                PaymentField::Notes => self.payment_form.notes = v,
            },
            Message::SetPaymentMethod(v) => self.payment_form.method = v,
            Message::SavePayment => {
                let Some(invoice_id) = self.payment_invoice else {
                    self.toast_err("No invoice selected");
                    return Task::none();
                };
                let payment = Payment {
                    id: None,
                    invoice_id,
                    date: parse_date(&self.payment_form.date),
                    amount: parse_dec(&self.payment_form.amount),
                    method: self.payment_form.method.clone(),
                    reference: self.payment_form.reference.trim().to_string(),
                    notes: self.payment_form.notes.clone(),
                };
                if payment.amount <= Decimal::ZERO {
                    self.toast_err("Payment amount must be greater than zero");
                } else {
                    match self.db.insert_payment(&payment) {
                        Ok(_) => {
                            self.toast_ok("Payment recorded");
                            self.refresh();
                            self.modal_payments = self
                                .db
                                .get_payments_for_invoice(invoice_id)
                                .unwrap_or_default();
                            let due = self
                                .invoices
                                .iter()
                                .find(|i| i.id == Some(invoice_id))
                                .map(|i| i.balance_due())
                                .unwrap_or(Decimal::ZERO);
                            self.payment_form = PaymentForm::new_default(due);
                        }
                        Err(e) => self.toast_err(format!("Could not record payment: {}", e)),
                    }
                }
            }
            Message::AskDeletePayment(id) => {
                self.modal = Modal::Confirm {
                    title: "Delete payment".to_string(),
                    message: "Delete this payment? The invoice balance will be recalculated."
                        .to_string(),
                    target: DeleteTarget::Payment(id),
                };
            }

            // modal / delete -----------------------------------------------------
            Message::CloseModal => {
                self.modal = Modal::None;
                self.payment_invoice = None;
            }
            Message::ConfirmDelete => {
                let target = match &self.modal {
                    Modal::Confirm { target, .. } => target.clone(),
                    _ => {
                        self.modal = Modal::None;
                        return Task::none();
                    }
                };
                let result = match target {
                    DeleteTarget::Client(id) => self.db.delete_client(id),
                    DeleteTarget::Item(id) => self.db.delete_item(id),
                    DeleteTarget::Expense(id) => self.db.delete_expense(id),
                    DeleteTarget::Invoice(id) => self.db.delete_invoice(id),
                    DeleteTarget::Payment(id) => self.db.delete_payment(id),
                };
                match result {
                    Ok(()) => {
                        self.toast_ok("Deleted");
                        // keep the payments modal open if we deleted a payment from it
                        let keep_payments = self.payment_invoice;
                        self.refresh();
                        if let Some(inv_id) = keep_payments {
                            self.modal_payments =
                                self.db.get_payments_for_invoice(inv_id).unwrap_or_default();
                            if let Some(inv) = self.invoices.iter().find(|i| i.id == Some(inv_id)) {
                                self.payment_form.amount = inv.balance_due().to_string();
                            }
                            self.modal = Modal::Payments;
                        } else {
                            self.modal = Modal::None;
                        }
                    }
                    Err(e) => {
                        self.toast_err(format!("Delete failed: {}", e));
                        self.modal = Modal::None;
                    }
                }
            }

            // reports ------------------------------------------------------------
            Message::SetRange(preset) => {
                self.range = preset;
                if preset != RangePreset::Custom {
                    let (start, end) = range_dates(preset);
                    self.range_start = start;
                    self.range_end = end;
                }
                self.refresh_analytics();
            }
            Message::SetReportStart(v) => {
                self.range_start = v;
                self.range = RangePreset::Custom;
                self.refresh_analytics();
            }
            Message::SetReportEnd(v) => {
                self.range_end = v;
                self.range = RangePreset::Custom;
                self.refresh_analytics();
            }
            Message::ExportProfitLossCsv => {
                let mut rows = Vec::new();
                rows.push(vec!["Metric".to_string(), "Amount".to_string()]);
                if let Some(pl) = &self.profit_loss {
                    rows.push(vec![
                        "Total Income".to_string(),
                        pl.total_income.to_string(),
                    ]);
                    rows.push(vec![
                        "Total Expenses".to_string(),
                        pl.total_expenses.to_string(),
                    ]);
                    rows.push(vec!["Net Profit".to_string(), pl.net_profit.to_string()]);
                }
                match write_csv("profit_loss", &rows) {
                    Ok(path) => self.toast_ok(format!("Exported {}", path.display())),
                    Err(e) => self.toast_err(format!("Export failed: {}", e)),
                }
            }
            Message::ExportOutstandingCsv => {
                let mut rows = vec![vec![
                    "Invoice".to_string(),
                    "Client".to_string(),
                    "Grand Total".to_string(),
                    "Paid".to_string(),
                    "Balance".to_string(),
                    "Due".to_string(),
                    "Status".to_string(),
                ]];
                for o in &self.outstanding {
                    rows.push(vec![
                        o.invoice_number.clone(),
                        o.client_name.clone(),
                        o.grand_total.to_string(),
                        o.amount_paid.to_string(),
                        o.balance_due.to_string(),
                        o.due_date.map(|d| d.to_string()).unwrap_or_default(),
                        o.status.clone(),
                    ]);
                }
                match write_csv("outstanding", &rows) {
                    Ok(path) => self.toast_ok(format!("Exported {}", path.display())),
                    Err(e) => self.toast_err(format!("Export failed: {}", e)),
                }
            }
            Message::ExportClientStatementsCsv => {
                let mut rows = vec![vec![
                    "Client".to_string(),
                    "Invoices".to_string(),
                    "Invoiced".to_string(),
                    "Paid".to_string(),
                    "Outstanding".to_string(),
                ]];
                for s in &self.statements {
                    rows.push(vec![
                        s.client_name.clone(),
                        s.invoice_count.to_string(),
                        s.total_invoiced.to_string(),
                        s.total_paid.to_string(),
                        s.outstanding.to_string(),
                    ]);
                }
                match write_csv("client_statements", &rows) {
                    Ok(path) => self.toast_ok(format!("Exported {}", path.display())),
                    Err(e) => self.toast_err(format!("Export failed: {}", e)),
                }
            }

            // settings -----------------------------------------------------------
            Message::SettingsField(field, v) => {
                let mut s = self.settings.clone();
                match field {
                    SettingsField::CompanyName => s.company_name = v,
                    SettingsField::CompanyAddress => s.company_address = v,
                    SettingsField::CompanyPhone => s.company_phone = v,
                    SettingsField::CompanyEmail => s.company_email = v,
                    SettingsField::CompanyTaxId => s.company_tax_id = v,
                    SettingsField::CompanyLogoPath => s.company_logo_path = v,
                    SettingsField::TaxName => s.default_tax_name = v,
                    SettingsField::TaxRate => s.default_tax_rate = parse_dec(&v),
                    SettingsField::BankName => s.bank_name = v,
                    SettingsField::BankAccountName => s.bank_account_name = v,
                    SettingsField::BankAccountNumber => s.bank_account_number = v,
                    SettingsField::BankIban => s.bank_iban = v,
                    SettingsField::BankSwift => s.bank_swift = v,
                    SettingsField::PaymentLink => s.payment_link = v,
                }
                self.settings = s;
                if let Err(e) = self.db.save_settings(&self.settings) {
                    self.toast_err(format!("Could not save settings: {}", e));
                }
            }
            Message::SetDefaultCurrency(v) => {
                self.settings.default_currency = v;
                if let Err(e) = self.db.save_settings(&self.settings) {
                    self.toast_err(format!("Could not save settings: {}", e));
                }
            }
            Message::PickLogo => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    self.settings.company_logo_path = path.display().to_string();
                    if let Err(e) = self.db.save_settings(&self.settings) {
                        self.toast_err(format!("Could not save settings: {}", e));
                    }
                }
            }
            Message::ClearLogo => {
                self.settings.company_logo_path.clear();
                if let Err(e) = self.db.save_settings(&self.settings) {
                    self.toast_err(format!("Could not save settings: {}", e));
                }
            }
            Message::SaveSettings => match self.db.save_settings(&self.settings) {
                Ok(()) => self.toast_ok("Settings saved"),
                Err(e) => self.toast_err(format!("Could not save settings: {}", e)),
            },

            // data safety --------------------------------------------------------
            Message::BackupNow => {
                match backup::create_backup(&self.db.conn, &backup_dir(), "manual") {
                    Ok(path) => {
                        self.toast_ok(format!("Backup created: {}", path.display()));
                        self.refresh();
                    }
                    Err(e) => self.toast_err(format!("Backup failed: {}", e)),
                }
            }
            Message::PickRestore => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Ledger database", &["db"])
                    .pick_file()
                {
                    match backup::validate_database(&path, self.db_key.as_deref()) {
                        Ok(()) => self.modal = Modal::ConfirmRestore { path },
                        Err(e) => self.toast_err(format!("Cannot restore that file: {}", e)),
                    }
                }
            }
            Message::ConfirmRestore => {
                let path = match std::mem::replace(&mut self.modal, Modal::None) {
                    Modal::ConfirmRestore { path } => path,
                    other => {
                        self.modal = other;
                        return Task::none();
                    }
                };
                match self.restore_database(&path) {
                    Ok(()) => {
                        self.refresh();
                        self.toast_ok("Database restored");
                    }
                    Err(e) => self.toast_err(format!("Restore failed: {}", e)),
                }
            }
            Message::ExportJson => {
                let path = export_dir().join(format!("ledger-export-{}.json", today()));
                match backup::export_json(&self.db, &path) {
                    Ok(()) => self.toast_ok(format!("Exported {}", path.display())),
                    Err(e) => self.toast_err(format!("Export failed: {}", e)),
                }
            }

            // encryption --------------------------------------------------------
            Message::UnlockInput(v) => self.unlock_passphrase = v,
            Message::UnlockSubmit => {}
            Message::ToggleRecoveryMode => {}
            Message::RecoveryInput(v) => self.recovery_input = v,
            Message::RecoverySubmit => {}
            Message::CopyRecoveryKey => {
                if let Modal::RecoveryKey { key } = &self.modal {
                    return iced::clipboard::write(key.clone());
                }
            }
            Message::LockNow => {
                self.lock_now();
                self.toast_ok("Database locked");
            }
            Message::EncryptPassphrase(v) => self.encrypt_passphrase = v,
            Message::EncryptConfirm(v) => self.encrypt_confirm = v,
            Message::EnableEncryption => {
                if self.encrypt_passphrase.len() < 8 {
                    self.toast_err("Use a passphrase of at least 8 characters");
                } else if self.encrypt_passphrase != self.encrypt_confirm {
                    self.toast_err("Passphrases do not match");
                } else {
                    match self.enable_encryption() {
                        Ok(()) => {
                            self.encrypt_passphrase.clear();
                            self.encrypt_confirm.clear();
                            self.toast_ok("Database encrypted");
                        }
                        Err(e) => self.toast_err(format!("Encryption failed: {}", e)),
                    }
                }
            }
            Message::ChangePassphrase(v) => self.new_passphrase = v,
            Message::ChangePassphraseConfirm(v) => self.new_passphrase_confirm = v,
            Message::SaveNewPassphrase => {
                if self.new_passphrase.len() < 8 {
                    self.toast_err("Use a passphrase of at least 8 characters");
                } else if self.new_passphrase != self.new_passphrase_confirm {
                    self.toast_err("Passphrases do not match");
                } else {
                    match self.change_passphrase() {
                        Ok(()) => {
                            self.new_passphrase.clear();
                            self.new_passphrase_confirm.clear();
                            self.toast_ok("Passphrase changed");
                        }
                        Err(e) => self.toast_err(format!("Could not change passphrase: {}", e)),
                    }
                }
            }
            Message::RegenerateRecoveryKey => match self.regenerate_recovery_key() {
                Ok(()) => self.toast_ok("New recovery key generated"),
                Err(e) => self.toast_err(format!("Could not create recovery key: {}", e)),
            },
        }

        Task::none()
    }

    /// Replace the live database with a validated backup, keeping a snapshot
    /// of the current data first so a restore can itself be undone.
    fn restore_database(&mut self, source: &Path) -> crate::db::Result<()> {
        let _ = backup::create_backup(&self.db.conn, &backup_dir(), "pre-restore");

        let db_path = database_path();
        // Swap in a throwaway connection so the live file handle is released
        // before it is overwritten (required on Windows).
        let placeholder = Database::open(Path::new(":memory:"))?;
        let old = std::mem::replace(&mut self.db, placeholder);
        drop(old);

        // Stale WAL/SHM frames would otherwise be replayed over the restored
        // database.
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{}", db_path.display(), suffix));
            let _ = std::fs::remove_file(sidecar);
        }

        std::fs::copy(source, &db_path)?;
        crate::utils::restrict_file(&db_path);
        self.db = match self.db_key.as_deref() {
            Some(key) => Database::open_with_key(&db_path, key)?,
            None => Database::open(&db_path)?,
        };
        Ok(())
    }

    /// Unlock the encrypted database with the entered passphrase.
    fn try_unlock(&mut self) {
        let path = database_path();
        match Database::open_with_key(&path, &self.unlock_passphrase) {
            Ok(db) => {
                self.db = db;
                self.locked = false;
                self.unlock_error = None;
                self.recovery_mode = false;
                self.db_key = Some(std::mem::take(&mut self.unlock_passphrase));
                let _ = backup::automatic_backup(&self.db.conn, &backup_dir(), 24);
                self.refresh();
                self.toast_ok("Database unlocked");
            }
            Err(_) => {
                self.unlock_passphrase.clear();
                self.unlock_error = Some("Incorrect passphrase".to_string());
            }
        }
    }

    /// Unlock with a recovery key by unwrapping the stored passphrase.
    fn try_recovery_unlock(&mut self) {
        match recovery::unwrap(&recovery_path(), &self.recovery_input) {
            Ok(passphrase) => match Database::open_with_key(&database_path(), &passphrase) {
                Ok(db) => {
                    self.db = db;
                    self.locked = false;
                    self.unlock_error = None;
                    self.db_key = Some(passphrase);
                    self.recovery_input.clear();
                    self.recovery_mode = false;
                    self.screen = Screen::Settings;
                    let _ = backup::automatic_backup(&self.db.conn, &backup_dir(), 24);
                    self.refresh();
                    self.toast_ok("Unlocked with recovery key. Set a new passphrase.");
                }
                Err(_) => {
                    self.recovery_input.clear();
                    self.unlock_error =
                        Some("Recovery key does not match this database".to_string());
                }
            },
            Err(_) => {
                self.recovery_input.clear();
                self.unlock_error =
                    Some("Invalid recovery key or missing recovery file".to_string());
            }
        }
    }

    /// Replace the live database with an encrypted copy and reopen it.
    fn install_encrypted(&mut self, source: &Path, key: &str) -> crate::db::Result<()> {
        let db_path = database_path();
        // Release the live file handle before overwriting it (required on
        // Windows).
        let placeholder = Database::open(Path::new(":memory:"))?;
        let old = std::mem::replace(&mut self.db, placeholder);
        drop(old);
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{}", db_path.display(), suffix));
            let _ = std::fs::remove_file(sidecar);
        }
        std::fs::rename(source, &db_path).or_else(|_| {
            // Windows cannot rename over an existing file.
            std::fs::copy(source, &db_path)?;
            std::fs::remove_file(source)
        })?;
        crate::utils::restrict_file(&db_path);
        self.db = Database::open_with_key(&db_path, key)?;
        Ok(())
    }

    /// Drop the open connection and clear cached data from memory.
    fn lock_now(&mut self) {
        let placeholder = Database::open(Path::new(":memory:")).expect("temporary database");
        self.db = placeholder;
        self.db_key = None;
        self.locked = true;
        self.unlock_passphrase.clear();
        self.unlock_error = None;
        self.modal = Modal::None;
        self.refresh();
    }

    /// Convert the plaintext database to a SQLCipher-encrypted one in place.
    fn enable_encryption(&mut self) -> crate::db::Result<()> {
        if self.db_key.is_some() {
            return Ok(());
        }
        let key = self.encrypt_passphrase.clone();
        let db_path = database_path();
        let encrypted_path = db_path.with_extension("db.enc");

        // Keep a plaintext snapshot of the pre-encryption state, then verify
        // the encrypted copy opens before replacing the live database.
        let _ = backup::create_backup(&self.db.conn, &backup_dir(), "pre-encrypt");
        self.db.export_encrypted(&encrypted_path, &key)?;
        drop(Database::open_with_key(&encrypted_path, &key)?);

        // Prepare the recovery key before the swap so a failure here leaves
        // the plaintext database usable.
        let recovery_key = recovery::generate();
        recovery::wrap(&recovery_path(), &key, &recovery_key)?;

        self.install_encrypted(&encrypted_path, &key)?;
        self.db_key = Some(key.clone());

        let marker = encryption_marker();
        let _ = std::fs::write(&marker, b"encrypted");
        crate::utils::restrict_file(&marker);

        // Historical snapshots were plaintext; re-encrypt them so the
        // passphrase protects all data at rest. Best-effort: the live
        // database is already encrypted at this point.
        let _ = backup::encrypt_existing(&backup_dir(), &key);
        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok(())
    }

    /// Re-encrypt the database with a new passphrase and rotate the recovery
    /// key, because the old recovery file wrapped the old passphrase.
    fn change_passphrase(&mut self) -> crate::db::Result<()> {
        let old_key = self
            .db_key
            .clone()
            .ok_or_else(|| crate::db::DbError::Crypto("database is not encrypted".to_string()))?;
        let new_key = self.new_passphrase.clone();
        let db_path = database_path();
        let temp = db_path.with_extension("db.rekey");

        self.db.export_encrypted(&temp, &new_key)?;
        drop(Database::open_with_key(&temp, &new_key)?);
        self.install_encrypted(&temp, &new_key)?;
        self.db_key = Some(new_key.clone());

        // Older encrypted snapshots still use the previous passphrase.
        let _ = backup::rekey_existing(&backup_dir(), Some(&old_key), &new_key);

        let recovery_key = recovery::generate();
        recovery::wrap(&recovery_path(), &new_key, &recovery_key)?;
        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok(())
    }

    /// Rotate the recovery key without changing the database passphrase.
    fn regenerate_recovery_key(&mut self) -> crate::db::Result<()> {
        let passphrase = self
            .db_key
            .clone()
            .ok_or_else(|| crate::db::DbError::Crypto("database is not encrypted".to_string()))?;
        let recovery_key = recovery::generate();
        recovery::wrap(&recovery_path(), &passphrase, &recovery_key)?;
        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Free helpers
// ---------------------------------------------------------------------------

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or_default()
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

fn last_day_of_month(year: i32, month: u32) -> NaiveDate {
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

fn sanitize_filename(name: &str) -> String {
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

fn data_directory() -> PathBuf {
    if let Some(dirs) = directories::ProjectDirs::from("com", "ledger", "Ledger") {
        let dir = dirs.data_dir().to_path_buf();
        let _ = std::fs::create_dir_all(&dir);
        crate::utils::restrict_dir(&dir);
        dir
    } else {
        PathBuf::from(".")
    }
}

fn database_path() -> PathBuf {
    data_directory().join("ledger.db")
}

fn backup_dir() -> PathBuf {
    data_directory().join("backups")
}

fn encryption_marker() -> PathBuf {
    data_directory().join("encrypted.marker")
}

fn recovery_path() -> PathBuf {
    data_directory().join(recovery::RECOVERY_FILE)
}

fn export_dir() -> PathBuf {
    data_directory().join("exports")
}

fn write_csv(name: &str, rows: &[Vec<String>]) -> std::io::Result<PathBuf> {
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
    std::fs::write(&path, out)?;
    crate::utils::restrict_file(&path);
    Ok(path)
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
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
    fn csv_escape_handles_commas_and_quotes() {
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("he said \"hi\""), "\"he said \"\"hi\"\"\"");
        assert_eq!(csv_escape("plain"), "plain");
    }
}
