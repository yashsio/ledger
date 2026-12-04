use crate::models::{DiscountType, InvoiceStatus};

use super::types::*;

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToastTick,
    DismissToast,
    Quit,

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
