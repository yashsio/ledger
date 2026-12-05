use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::{Element, Size, Subscription, Task, Theme};
use rust_decimal::Decimal;
use zeroize::Zeroizing;

use crate::db::audit::AuditEntry;
use crate::db::backup;
use crate::db::recovery;
use crate::db::reports::{ClientStatement, OutstandingInvoice, ProfitLossReport, RevenueByPeriod};
use crate::db::{Database, DbError};
use crate::models::{Client, Expense, Invoice, InvoiceStatus, Item, Payment, Settings};
use crate::pdf::{PdfExporter, PrintPdfExporter};
use crate::utils::format_currency;

mod forms;
mod helpers;
mod message;
mod types;

pub use forms::*;
use helpers::{
    backup_dir, data_directory, database_path, export_dir, move_file, parse_date_strict,
    parse_decimal_optional, parse_decimal_strict, publish_recovery, recovery_path, remove_sidecars,
    same_path, sanitize_filename, write_csv,
};
pub use helpers::{
    currency_choices, currency_symbol, expense_categories, parse_date, parse_date_opt, parse_dec,
    payment_methods, range_dates, today,
};
pub use message::*;
pub use types::*;

// ---------------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------------

pub struct App {
    pub db: Database,
    /// Set when the on-disk database could not be opened at startup.
    pub startup_error: Option<String>,

    pub screen: Screen,
    pub zoom: u16,
    zoom_dirty: bool,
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

    // forms
    pub client_form: ClientForm,
    pub item_form: ItemForm,
    pub expense_form: ExpenseForm,
    pub editor: InvoiceEditor,
    pub payment_form: PaymentForm,
    pub payment_invoice: Option<i64>,
    pub editing_payment: Option<i64>,
    pub modal_payments: Vec<Payment>,

    // data safety
    pub backups: Vec<PathBuf>,
    pub audit: Vec<AuditEntry>,

    // encryption
    pub locked: bool,
    pub db_key: Option<Zeroizing<String>>,
    pub unlock_passphrase: Zeroizing<String>,
    pub unlock_error: Option<String>,
    pub encrypt_passphrase: Zeroizing<String>,
    pub encrypt_confirm: Zeroizing<String>,
    pub recovery_mode: bool,
    pub recovery_input: Zeroizing<String>,
    pub new_passphrase: Zeroizing<String>,
    pub new_passphrase_confirm: Zeroizing<String>,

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
        let mut startup_error = None;
        let encrypted = match Database::is_encrypted(&path) {
            Ok(encrypted) => encrypted,
            Err(error) => {
                startup_error = Some(format!(
                    "Ledger could not read the database at {}.\n\n{error}\n\n\
                     Your data file was not modified. Restore a backup from the data \
                     folder or fix the file, then restart Ledger.",
                    path.display()
                ));
                false
            }
        };
        // While locked we hold an empty in-memory database so the UI never
        // touches the encrypted file without a key.
        let db = if encrypted || startup_error.is_some() {
            Database::open(Path::new(":memory:")).expect("failed to open temporary database")
        } else {
            match Database::open(&path) {
                Ok(db) => db,
                Err(error) => {
                    startup_error = Some(format!(
                        "Ledger could not open the database at {}.\n\n{error}\n\n\
                         Your data file was not modified. Restore a backup from the data \
                         folder or fix the file, then restart Ledger.",
                        path.display()
                    ));
                    Database::open(Path::new(":memory:"))
                        .expect("failed to open temporary database")
                }
            }
        };
        let _ = crate::ui::theme::reload_theme_from_disk(crate::ui::theme::theme_path());
        let zoom = crate::ui::theme::current_theme_config().zoom;
        let (range_start, range_end) = range_dates(RangePreset::ThisYear);
        let mut app = Self {
            db,
            startup_error,
            screen: Screen::Dashboard,
            zoom,
            zoom_dirty: false,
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
            client_form: ClientForm::default(),
            item_form: ItemForm::default(),
            expense_form: ExpenseForm::new_default(),
            editor: InvoiceEditor::new("INV-001".to_string(), &Settings::default()),
            payment_form: PaymentForm::default(),
            payment_invoice: None,
            editing_payment: None,
            modal_payments: Vec::new(),
            backups: Vec::new(),
            audit: Vec::new(),
            locked: encrypted,
            db_key: None,
            unlock_passphrase: Zeroizing::new(String::new()),
            unlock_error: None,
            encrypt_passphrase: Zeroizing::new(String::new()),
            encrypt_confirm: Zeroizing::new(String::new()),
            recovery_mode: false,
            recovery_input: Zeroizing::new(String::new()),
            new_passphrase: Zeroizing::new(String::new()),
            new_passphrase_confirm: Zeroizing::new(String::new()),
            range: RangePreset::ThisYear,
            range_start,
            range_end,
        };
        // Keep a rolling daily snapshot so a bad edit or failed upgrade is
        // always recoverable. Failures are non-fatal.
        if !encrypted && app.startup_error.is_none() {
            let _ = backup::automatic_backup(&app.db.conn, &backup_dir(), 24);
            if let Err(error) = app.refresh() {
                app.toast_err(format!("Could not load data: {error}"));
            }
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
            .default_font(iced::Font::MONOSPACE)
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
        crate::ui::theme::app_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let keyboard = iced::event::listen_with(|event, _status, _window| {
            if let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key,
                modified_key,
                physical_key,
                modifiers,
                ..
            }) = event
            {
                return zoom_shortcut(key.as_ref(), modified_key.as_ref(), physical_key, modifiers);
            }
            None
        });

        let mut subscriptions = vec![keyboard];
        if self.toast.is_some() {
            subscriptions
                .push(iced::time::every(Duration::from_secs(1)).map(|_| Message::ToastTick));
        }
        // Persist zoom after the user stops pressing the shortcut instead of
        // reading and rewriting prefs.toml on every key repeat.
        if self.zoom_dirty {
            subscriptions
                .push(iced::time::every(Duration::from_millis(350)).map(|_| Message::PersistZoom));
        }
        Subscription::batch(subscriptions)
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::ui::view(self)
    }

    // -- data refresh -----------------------------------------------------

    pub fn refresh(&mut self) -> crate::db::Result<()> {
        // Keep stored statuses in sync with the calendar before loading.
        self.db.mark_overdue(&today().to_string())?;
        self.clients = self.db.get_all_clients()?;
        self.items = self.db.get_all_items()?;
        self.expenses = self.db.get_all_expenses()?;
        self.invoices = self.db.get_all_invoices()?;
        self.payments = self.db.get_all_payments()?;
        self.settings = self.db.get_settings()?;
        self.backups = backup::backups(&backup_dir())?;
        self.audit = self.db.recent_audit(8)?;

        let mut balances: HashMap<i64, Decimal> = HashMap::new();
        for inv in &self.invoices {
            if inv.status == InvoiceStatus::Void || inv.status == InvoiceStatus::Draft {
                continue;
            }
            if let Some(cid) = inv.client_id {
                *balances.entry(cid).or_insert(Decimal::ZERO) += inv.balance_due();
            }
        }
        self.client_balances = balances;

        self.refresh_analytics()
    }

    pub fn refresh_analytics(&mut self) -> crate::db::Result<()> {
        self.revenue = self.db.get_revenue_by_month(12)?;
        self.outstanding = self.db.get_outstanding_invoices()?;
        self.statements = self.db.get_client_statements()?;
        self.profit_loss = Some(
            self.db
                .get_profit_loss(&self.range_start, &self.range_end)?,
        );
        Ok(())
    }

    fn refresh_ui(&mut self) {
        if let Err(error) = self.refresh() {
            self.toast_err(format!("Could not load data: {error}"));
        }
    }

    fn refresh_analytics_ui(&mut self) {
        if let Err(error) = self.refresh_analytics() {
            self.toast_err(format!("Could not load reports: {error}"));
        }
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

    fn set_zoom(&mut self, zoom: u16) {
        let zoom = zoom.clamp(80, 300);
        if zoom == self.zoom {
            return;
        }
        self.zoom = zoom;
        crate::ui::theme::set_zoom(zoom);
        // Saving is debounced through the subscription so key repeats do not
        // block the UI thread on disk I/O.
        self.zoom_dirty = true;
    }

    fn persist_zoom(&mut self) {
        if !self.zoom_dirty {
            return;
        }
        self.zoom_dirty = false;
        if let Err(error) = crate::ui::theme::save_zoom(self.zoom, crate::ui::theme::theme_path()) {
            self.toast_err(format!("Could not save zoom: {error}"));
        }
    }

    // -- helpers ----------------------------------------------------------

    pub fn data_dir() -> PathBuf {
        data_directory()
    }

    pub fn theme_path() -> PathBuf {
        data_directory().join("prefs.toml")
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
}

fn zoom_shortcut(
    key: iced::keyboard::Key<&str>,
    modified_key: iced::keyboard::Key<&str>,
    physical_key: iced::keyboard::key::Physical,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Message> {
    if !modifiers.command() {
        return None;
    }

    use iced::keyboard::key::{Code, Physical};

    let physical_in = matches!(
        physical_key,
        Physical::Code(Code::Equal | Code::NumpadAdd | Code::NumpadEqual)
    );
    let physical_out = matches!(
        physical_key,
        Physical::Code(Code::Minus | Code::NumpadSubtract)
    );
    let physical_reset = matches!(physical_key, Physical::Code(Code::Digit0 | Code::Numpad0));

    let zoom_in = physical_in
        || matches!(
            key,
            iced::keyboard::Key::Character("+") | iced::keyboard::Key::Character("=")
        )
        || matches!(
            modified_key,
            iced::keyboard::Key::Character("+") | iced::keyboard::Key::Character("=")
        );

    let zoom_out = physical_out
        || matches!(
            key,
            iced::keyboard::Key::Character("-") | iced::keyboard::Key::Character("_")
        )
        || matches!(
            modified_key,
            iced::keyboard::Key::Character("-") | iced::keyboard::Key::Character("_")
        );

    let reset = physical_reset
        || matches!(key, iced::keyboard::Key::Character("0"))
        || matches!(modified_key, iced::keyboard::Key::Character("0"));

    if zoom_in {
        Some(Message::ZoomIn)
    } else if zoom_out {
        Some(Message::ZoomOut)
    } else if reset {
        Some(Message::ZoomReset)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Update
// ---------------------------------------------------------------------------

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        if self.locked {
            match message {
                Message::UnlockInput(value) => self.unlock_passphrase = Zeroizing::new(value),
                Message::UnlockSubmit => self.try_unlock(),
                Message::ToggleRecoveryMode => {
                    self.recovery_mode = !self.recovery_mode;
                    self.unlock_error = None;
                }
                Message::RecoveryInput(value) => self.recovery_input = Zeroizing::new(value),
                Message::RecoverySubmit => self.try_recovery_unlock(),
                Message::PersistZoom => self.persist_zoom(),
                _ => {}
            }
            return Task::none();
        }
        match message {
            Message::Navigate(screen) => {
                self.screen = screen;
                if screen == Screen::Reports {
                    self.refresh_analytics_ui();
                }
            }
            Message::ZoomIn => self.set_zoom(self.zoom.saturating_add(5)),
            Message::ZoomOut => self.set_zoom(self.zoom.saturating_sub(5)),
            Message::ZoomReset => self.set_zoom(115),
            Message::Quit => {
                self.persist_zoom();
                return iced::exit();
            }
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
            Message::PersistZoom => self.persist_zoom(),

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
                let linked = self
                    .invoices
                    .iter()
                    .filter(|invoice| invoice.client_id == Some(id))
                    .count();
                if linked > 0 {
                    self.toast_err(format!(
                        "Cannot delete \"{name}\": {linked} invoice(s) still use this client. Reassign or delete them first."
                    ));
                    return Task::none();
                }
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
                            self.refresh_ui();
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
                if let Err(message) = self.item_form.validate() {
                    self.toast_err(message);
                } else {
                    let item = self.item_form.to_item();
                    let result = match item.id {
                        Some(_) => self.db.update_item(&item),
                        None => self.db.insert_item(&item).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Item saved");
                            self.refresh_ui();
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
                if let Err(message) = self.expense_form.validate() {
                    self.toast_err(message);
                } else {
                    let expense = self.expense_form.to_expense();
                    let result = match expense.id {
                        Some(_) => self.db.update_expense(&expense),
                        None => self.db.insert_expense(&expense).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Expense saved");
                            self.refresh_ui();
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
                let payments = self
                    .payments
                    .iter()
                    .filter(|payment| payment.invoice_id == id)
                    .count();
                let message = if payments > 0 {
                    format!(
                        "Delete invoice {}? This also deletes {} payment(s). This cannot be undone.",
                        number, payments
                    )
                } else {
                    format!("Delete invoice {}? This cannot be undone.", number)
                };
                self.modal = Modal::Confirm {
                    title: "Delete invoice".to_string(),
                    message,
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
                if let Err(message) = self.editor.validate() {
                    self.toast_err(message);
                } else {
                    let invoice = self.editor.to_invoice();
                    let result = match invoice.id {
                        Some(_) => self.db.update_invoice(&invoice),
                        None => self.db.insert_invoice(&invoice).map(|_| ()),
                    };
                    match result {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.toast_ok("Invoice saved");
                            self.refresh_ui();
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
                self.editing_payment = None;
                self.payment_form = PaymentForm::new_default(due);
                self.modal_payments = self.db.get_payments_for_invoice(id).unwrap_or_default();
                self.modal = Modal::Payments;
            }
            Message::EditPayment(id) => {
                let Some(payment) = self.payments.iter().find(|p| p.id == Some(id)).cloned() else {
                    self.toast_err("That payment no longer exists");
                    return Task::none();
                };
                self.payment_invoice = Some(payment.invoice_id);
                self.editing_payment = Some(id);
                self.payment_form = PaymentForm {
                    date: payment.date.to_string(),
                    amount: payment.amount.to_string(),
                    method: payment.method.clone(),
                    reference: payment.reference.clone(),
                    notes: payment.notes.clone(),
                };
                self.modal_payments = self
                    .db
                    .get_payments_for_invoice(payment.invoice_id)
                    .unwrap_or_default();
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
                let payment = (|| -> Result<Payment, String> {
                    let amount = parse_decimal_strict(&self.payment_form.amount)
                        .map_err(|error| format!("Amount {error}"))?;
                    if amount <= Decimal::ZERO {
                        return Err("Payment amount must be greater than zero".to_string());
                    }
                    let date = parse_date_strict(&self.payment_form.date, "Payment date")?;
                    if let Some(invoice) = self.invoices.iter().find(|i| i.id == Some(invoice_id)) {
                        // When editing, the invoice balance already excludes the
                        // payment being changed, so add it back to the ceiling.
                        let existing = self
                            .editing_payment
                            .and_then(|id| self.payments.iter().find(|p| p.id == Some(id)))
                            .map(|p| p.amount)
                            .unwrap_or(Decimal::ZERO);
                        let due = invoice.balance_due() + existing;
                        if amount > due {
                            return Err(format!(
                                "Payment exceeds the remaining balance of {}",
                                format_currency(due, &invoice.currency)
                            ));
                        }
                    }
                    Ok(Payment {
                        id: self.editing_payment,
                        invoice_id,
                        date,
                        amount,
                        method: self.payment_form.method.clone(),
                        reference: self.payment_form.reference.trim().to_string(),
                        notes: self.payment_form.notes.clone(),
                    })
                })();

                let editing = self.editing_payment.is_some();
                match payment {
                    Ok(payment) => {
                        let result = if editing {
                            self.db.update_payment(&payment)
                        } else {
                            self.db.insert_payment(&payment).map(|_| ())
                        };
                        match result {
                            Ok(()) => {
                                self.toast_ok(if editing {
                                    "Payment updated"
                                } else {
                                    "Payment recorded"
                                });
                                self.editing_payment = None;
                                self.refresh_ui();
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
                            Err(e) => self.toast_err(format!("Could not save payment: {}", e)),
                        }
                    }
                    Err(message) => self.toast_err(message),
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
                self.editing_payment = None;
            }
            Message::ConfirmDelete => {
                let target = match &self.modal {
                    Modal::Confirm { target, .. } => target.clone(),
                    _ => {
                        self.modal = Modal::None;
                        return Task::none();
                    }
                };
                let deleted_payment = match &target {
                    DeleteTarget::Payment(id) => Some(*id),
                    _ => None,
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
                        // Stop editing a payment that was just removed.
                        if deleted_payment.is_some() && deleted_payment == self.editing_payment {
                            self.editing_payment = None;
                        }
                        // keep the payments modal open if we deleted a payment from it
                        let keep_payments = self.payment_invoice;
                        self.refresh_ui();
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
                self.refresh_analytics_ui();
            }
            Message::SetReportStart(v) => {
                self.range_start = v;
                self.range = RangePreset::Custom;
                self.refresh_analytics_ui();
            }
            Message::SetReportEnd(v) => {
                self.range_end = v;
                self.range = RangePreset::Custom;
                self.refresh_analytics_ui();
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
                    SettingsField::TaxRate => match parse_decimal_optional(&v) {
                        Ok(rate) if rate >= Decimal::ZERO && rate <= Decimal::from(100) => {
                            s.default_tax_rate = rate
                        }
                        // Keep the last valid rate instead of silently saving 0
                        // for a typo.
                        _ => return Task::none(),
                    },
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
            // data safety --------------------------------------------------------
            Message::BackupNow => {
                match backup::create_backup(&self.db.conn, &backup_dir(), "manual") {
                    Ok(path) => {
                        self.toast_ok(format!("Backup created: {}", path.display()));
                        self.refresh_ui();
                    }
                    Err(e) => self.toast_err(format!("Backup failed: {}", e)),
                }
            }
            Message::PickRestore => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Ledger database", &["db"])
                    .pick_file()
                {
                    let key = self.db_key.as_ref().map(|key| key.as_str());
                    match backup::validate_database(&path, key) {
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
                        self.startup_error = None;
                        self.refresh_ui();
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
            Message::UnlockInput(v) => self.unlock_passphrase = Zeroizing::new(v),
            Message::UnlockSubmit => {}
            Message::ToggleRecoveryMode => {}
            Message::RecoveryInput(v) => self.recovery_input = Zeroizing::new(v),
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
            Message::EncryptPassphrase(v) => self.encrypt_passphrase = Zeroizing::new(v),
            Message::EncryptConfirm(v) => self.encrypt_confirm = Zeroizing::new(v),
            Message::EnableEncryption => {
                if self.encrypt_passphrase.len() < 8 {
                    self.toast_err("Use a passphrase of at least 8 characters");
                } else if self.encrypt_passphrase != self.encrypt_confirm {
                    self.toast_err("Passphrases do not match");
                } else {
                    match self.enable_encryption() {
                        Ok(None) => {
                            self.encrypt_passphrase = Zeroizing::new(String::new());
                            self.encrypt_confirm = Zeroizing::new(String::new());
                            self.toast_ok("Database encrypted");
                        }
                        Ok(Some(warning)) => {
                            self.encrypt_passphrase = Zeroizing::new(String::new());
                            self.encrypt_confirm = Zeroizing::new(String::new());
                            self.toast_err(format!("Database encrypted. {warning}"));
                        }
                        Err(e) => self.toast_err(format!("Encryption failed: {}", e)),
                    }
                }
            }
            Message::ChangePassphrase(v) => self.new_passphrase = Zeroizing::new(v),
            Message::ChangePassphraseConfirm(v) => self.new_passphrase_confirm = Zeroizing::new(v),
            Message::SaveNewPassphrase => {
                if self.new_passphrase.len() < 8 {
                    self.toast_err("Use a passphrase of at least 8 characters");
                } else if self.new_passphrase != self.new_passphrase_confirm {
                    self.toast_err("Passphrases do not match");
                } else {
                    match self.change_passphrase() {
                        Ok(None) => {
                            self.new_passphrase = Zeroizing::new(String::new());
                            self.new_passphrase_confirm = Zeroizing::new(String::new());
                            self.toast_ok("Passphrase changed");
                        }
                        Ok(Some(warning)) => {
                            self.new_passphrase = Zeroizing::new(String::new());
                            self.new_passphrase_confirm = Zeroizing::new(String::new());
                            self.toast_err(format!("Passphrase changed. {warning}"));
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
        let db_path = database_path();
        if same_path(source, &db_path) {
            return Err(DbError::Parse(
                "That is the live database. Choose a backup file instead.".to_string(),
            ));
        }

        // A database with a write-ahead log cannot be copied safely on its
        // own: the newest committed pages may still live in the sidecar.
        for suffix in ["-wal", "-shm"] {
            let sidecar = PathBuf::from(format!("{}{}", source.display(), suffix));
            if sidecar.exists() {
                return Err(DbError::Parse(
                    "That database has a write-ahead log. Choose a backup file instead."
                        .to_string(),
                ));
            }
        }

        let key = self.db_key.clone();
        let key_str = key.as_ref().map(|key| key.as_str());
        // Refuse anything that is not a healthy Ledger database before the
        // live file is touched. The read-only validation does not modify the
        // chosen file.
        backup::validate_database(source, key_str)?;

        // Keep a snapshot of the current data so a restore can be undone even
        // if the selected file turns out to be unusable at open time. The old
        // file is also retained during the swap below.
        backup::create_backup(&self.db.conn, &backup_dir(), "pre-restore")?;

        // Stage inside the data directory instead of consuming the user's
        // chosen backup file.
        let staged = db_path.with_extension("db.restore");
        let _ = std::fs::remove_file(&staged);
        if let Err(error) = std::fs::copy(source, &staged) {
            let _ = std::fs::remove_file(&staged);
            return Err(error.into());
        }
        crate::utils::restrict_file(&staged);

        self.swap_database_file(&staged, key_str)
    }

    /// Swap `source` into the live database path, rolling back to the original
    /// file if the replacement cannot be opened.
    fn swap_database_file(&mut self, source: &Path, key: Option<&str>) -> crate::db::Result<()> {
        let db_path = database_path();
        if same_path(source, &db_path) {
            return Err(DbError::Parse(
                "Refusing to replace the live database with itself".to_string(),
            ));
        }
        backup::validate_database(source, key)?;

        // Flush and release the live connection before touching the file.
        let _ = self
            .db
            .conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        let placeholder = Database::open(Path::new(":memory:"))?;
        let old = std::mem::replace(&mut self.db, placeholder);
        drop(old);
        remove_sidecars(&db_path);

        // Keep the original aside until the replacement has been opened
        // successfully.
        let previous = db_path.with_extension("db.previous");
        let _ = std::fs::remove_file(&previous);
        if let Err(error) = move_file(&db_path, &previous) {
            let _ = self.reopen(&db_path, key);
            return Err(error.into());
        }

        if let Err(error) = move_file(source, &db_path) {
            let _ = move_file(&previous, &db_path);
            let _ = self.reopen(&db_path, key);
            return Err(error.into());
        }
        crate::utils::restrict_file(&db_path);

        match self.reopen(&db_path, key) {
            Ok(()) => {
                let _ = std::fs::remove_file(&previous);
                Ok(())
            }
            Err(error) => {
                // The replacement could not be opened: discard any sidecars it
                // created, then put the original back.
                let _ = std::fs::remove_file(&db_path);
                remove_sidecars(&db_path);
                let _ = move_file(&previous, &db_path);
                let _ = self.reopen(&db_path, key);
                Err(error)
            }
        }
    }

    fn reopen(&mut self, path: &Path, key: Option<&str>) -> crate::db::Result<()> {
        self.db = match key {
            Some(key) => Database::open_with_key(path, key)?,
            None => Database::open(path)?,
        };
        Ok(())
    }

    /// Unlock the encrypted database with the entered passphrase.
    fn try_unlock(&mut self) {
        let path = database_path();
        match Database::open_with_key(&path, self.unlock_passphrase.as_str()) {
            Ok(db) => {
                self.db = db;
                self.locked = false;
                self.unlock_error = None;
                self.recovery_mode = false;
                self.db_key = Some(std::mem::replace(
                    &mut self.unlock_passphrase,
                    Zeroizing::new(String::new()),
                ));
                let _ = backup::automatic_backup(&self.db.conn, &backup_dir(), 24);
                self.refresh_ui();
                self.toast_ok("Database unlocked");
            }
            Err(_) => {
                self.unlock_passphrase = Zeroizing::new(String::new());
                self.unlock_error = Some("Incorrect passphrase".to_string());
            }
        }
    }

    /// Unlock with a recovery key by unwrapping the stored passphrase.
    fn try_recovery_unlock(&mut self) {
        match recovery::unwrap(&recovery_path(), self.recovery_input.as_str()) {
            Ok(passphrase) => match Database::open_with_key(&database_path(), &passphrase) {
                Ok(db) => {
                    self.db = db;
                    self.locked = false;
                    self.unlock_error = None;
                    self.db_key = Some(Zeroizing::new(passphrase));
                    self.recovery_input = Zeroizing::new(String::new());
                    self.recovery_mode = false;
                    self.screen = Screen::Settings;
                    let _ = backup::automatic_backup(&self.db.conn, &backup_dir(), 24);
                    self.refresh_ui();
                    self.toast_ok("Unlocked with recovery key. Set a new passphrase.");
                }
                Err(_) => {
                    self.recovery_input = Zeroizing::new(String::new());
                    self.unlock_error =
                        Some("Recovery key does not match this database".to_string());
                }
            },
            Err(_) => {
                self.recovery_input = Zeroizing::new(String::new());
                self.unlock_error =
                    Some("Invalid recovery key or missing recovery file".to_string());
            }
        }
    }

    /// Replace the live database with an encrypted copy and reopen it.
    fn install_encrypted(&mut self, source: &Path, key: &str) -> crate::db::Result<()> {
        self.swap_database_file(source, Some(key))
    }

    /// Drop the open connection and clear cached data from memory.
    fn lock_now(&mut self) {
        let placeholder = Database::open(Path::new(":memory:")).expect("temporary database");
        self.db = placeholder;
        // Dropping `db_key` zeroizes the passphrase.
        self.db_key = None;
        self.locked = true;
        self.unlock_passphrase = Zeroizing::new(String::new());
        self.encrypt_passphrase = Zeroizing::new(String::new());
        self.encrypt_confirm = Zeroizing::new(String::new());
        self.new_passphrase = Zeroizing::new(String::new());
        self.new_passphrase_confirm = Zeroizing::new(String::new());
        self.unlock_error = None;
        self.modal = Modal::None;
        self.refresh_ui();
    }

    /// Convert the plaintext database to a SQLCipher-encrypted one in place.
    ///
    /// Returns a warning when historical snapshots could not be re-encrypted,
    /// so the caller can tell the user that plaintext data may remain.
    fn enable_encryption(&mut self) -> crate::db::Result<Option<String>> {
        if self.db_key.is_some() {
            return Ok(None);
        }
        let key = self.encrypt_passphrase.clone();
        let db_path = database_path();
        let encrypted_path = db_path.with_extension("db.enc");
        let pending_recovery = recovery_path().with_extension("pending");

        // Keep a plaintext snapshot of the pre-encryption state, then verify
        // the encrypted copy opens before replacing the live database.
        backup::create_backup(&self.db.conn, &backup_dir(), "pre-encrypt")?;
        if let Err(error) = self.db.export_encrypted(&encrypted_path, key.as_str()) {
            let _ = std::fs::remove_file(&encrypted_path);
            return Err(error);
        }
        if let Err(error) = backup::validate_database(&encrypted_path, Some(key.as_str())) {
            let _ = std::fs::remove_file(&encrypted_path);
            return Err(error);
        }

        // Prepare the recovery key before the swap so a failure here leaves
        // the plaintext database usable.
        let recovery_key = recovery::generate();
        if let Err(error) = recovery::wrap(&pending_recovery, key.as_str(), &recovery_key) {
            let _ = std::fs::remove_file(&encrypted_path);
            return Err(error);
        }

        if let Err(error) = self.install_encrypted(&encrypted_path, key.as_str()) {
            let _ = std::fs::remove_file(&pending_recovery);
            let _ = std::fs::remove_file(&encrypted_path);
            return Err(error);
        }
        self.db_key = Some(key.clone());
        let mut warnings = Vec::new();
        if let Err(error) = publish_recovery(&pending_recovery, key.as_str(), &recovery_key) {
            warnings.push(format!(
                "The recovery file could not be updated ({error}); keep your passphrase safe."
            ));
        }

        // Historical snapshots were plaintext; re-encrypt them so the
        // passphrase protects all data at rest.
        match backup::encrypt_existing(&backup_dir(), key.as_str()) {
            Ok(report) if report.failed.is_empty() => {}
            Ok(report) => warnings.push(format!(
                "{} old backup(s) could not be re-encrypted and remain readable.",
                report.failed.len()
            )),
            Err(error) => warnings.push(format!("Old backups could not be re-encrypted: {error}")),
        }
        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok((!warnings.is_empty()).then(|| warnings.join(" ")))
    }

    /// Re-encrypt the database with a new passphrase and rotate the recovery
    /// key, because the old recovery file wrapped the old passphrase.
    fn change_passphrase(&mut self) -> crate::db::Result<Option<String>> {
        let old_key = self
            .db_key
            .clone()
            .ok_or_else(|| crate::db::DbError::Crypto("database is not encrypted".to_string()))?;
        let new_key = self.new_passphrase.clone();
        let db_path = database_path();
        let temp = db_path.with_extension("db.rekey");
        let pending_recovery = recovery_path().with_extension("pending");

        if let Err(error) = self.db.export_encrypted(&temp, new_key.as_str()) {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        if let Err(error) = backup::validate_database(&temp, Some(new_key.as_str())) {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }

        // Prepare the new recovery file before touching the live database.
        let recovery_key = recovery::generate();
        if let Err(error) = recovery::wrap(&pending_recovery, new_key.as_str(), &recovery_key) {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }

        if let Err(error) = self.install_encrypted(&temp, new_key.as_str()) {
            let _ = std::fs::remove_file(&pending_recovery);
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        self.db_key = Some(new_key.clone());
        let mut warnings = Vec::new();
        if let Err(error) = publish_recovery(&pending_recovery, new_key.as_str(), &recovery_key) {
            warnings.push(format!(
                "The recovery file could not be updated ({error}); keep your passphrase safe."
            ));
        }

        // Older encrypted snapshots still use the previous passphrase.
        match backup::rekey_existing(&backup_dir(), Some(old_key.as_str()), new_key.as_str()) {
            Ok(report) if report.failed.is_empty() => {}
            Ok(report) => warnings.push(format!(
                "{} old backup(s) still use the previous passphrase.",
                report.failed.len()
            )),
            Err(error) => warnings.push(format!("Old backups could not be re-encrypted: {error}")),
        }

        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok((!warnings.is_empty()).then(|| warnings.join(" ")))
    }

    /// Rotate the recovery key without changing the database passphrase.
    fn regenerate_recovery_key(&mut self) -> crate::db::Result<()> {
        let passphrase = self
            .db_key
            .clone()
            .ok_or_else(|| crate::db::DbError::Crypto("database is not encrypted".to_string()))?;
        let recovery_key = recovery::generate();
        recovery::wrap(&recovery_path(), passphrase.as_str(), &recovery_key)?;
        self.modal = Modal::RecoveryKey { key: recovery_key };
        Ok(())
    }
}

#[cfg(test)]
mod tests;
