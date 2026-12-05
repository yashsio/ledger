use iced::widget::{column, container, pick_list, row, text, text_input};
use iced::{Center, Element, Fill};

use super::theme;
use super::widgets::{page_header, panel, primary_btn, soft_btn, vspace};
use crate::app::{currency_choices, App, Message, SettingsField};

pub fn view(app: &App) -> Element<'_, Message> {
    let s = &app.settings;

    let header = page_header(
        "Settings",
        "company details and invoice defaults · changes save automatically",
        vec![],
    );

    let company = panel(
        "company",
        column![
            tf("company name", "Acme Inc.", &s.company_name, |v| {
                Message::SettingsField(SettingsField::CompanyName, v)
            }),
            row![
                tf("phone", "+1 555 0100", &s.company_phone, |v| {
                    Message::SettingsField(SettingsField::CompanyPhone, v)
                }),
                tf("email", "billing@acme.com", &s.company_email, |v| {
                    Message::SettingsField(SettingsField::CompanyEmail, v)
                }),
            ]
            .spacing(12),
            tf("tax / vat id", "Optional", &s.company_tax_id, |v| {
                Message::SettingsField(SettingsField::CompanyTaxId, v)
            }),
            tf(
                "address",
                "123 Main St, Springfield",
                &s.company_address,
                |v| Message::SettingsField(SettingsField::CompanyAddress, v),
            ),
            field(
                "company logo",
                row![
                    Into::<iced::Element<'_, Message>>::into(ti(
                        "path to a PNG or JPEG file",
                        &s.company_logo_path,
                        |v| Message::SettingsField(SettingsField::CompanyLogoPath, v)
                    )),
                    soft_btn("browse…", Message::PickLogo),
                    soft_btn("clear", Message::ClearLogo),
                ]
                .spacing(8)
                .into(),
            ),
        ]
        .spacing(12)
        .width(Fill),
    );

    let payment_details = panel(
        "payment details",
        column![
            text(
                "Shown on every invoice, with a scannable QR code when a payment link is set."
                    .to_string()
            )
            .size(theme::sz(11.0))
            .style(theme::text_faint),
            row![
                tf("bank name", "First National Bank", &s.bank_name, |v| {
                    Message::SettingsField(SettingsField::BankName, v)
                }),
                tf("account name", "Acme Inc.", &s.bank_account_name, |v| {
                    Message::SettingsField(SettingsField::BankAccountName, v)
                }),
            ]
            .spacing(12),
            row![
                tf(
                    "account number",
                    "000123456789",
                    &s.bank_account_number,
                    |v| Message::SettingsField(SettingsField::BankAccountNumber, v)
                ),
                tf("iban", "GB00 BANK 0000 0000 0000 00", &s.bank_iban, |v| {
                    Message::SettingsField(SettingsField::BankIban, v)
                }),
            ]
            .spacing(12),
            row![
                tf("swift / bic", "BANKGB2L", &s.bank_swift, |v| {
                    Message::SettingsField(SettingsField::BankSwift, v)
                }),
                tf(
                    "payment link",
                    "https://pay.example.com/acme",
                    &s.payment_link,
                    |v| Message::SettingsField(SettingsField::PaymentLink, v)
                ),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .width(Fill),
    );

    let defaults = panel(
        "invoice defaults",
        row![
            field(
                "default currency",
                pick_list(
                    currency_choices(),
                    Some(s.default_currency.clone()),
                    Message::SetDefaultCurrency
                )
                .padding([10, 12])
                .text_size(theme::sz(13.0))
                .width(Fill)
                .style(theme::pick_list)
                .menu_style(theme::pick_menu)
                .into(),
            ),
            field(
                "default tax name",
                tf("", "Tax", &s.default_tax_name, |v| {
                    Message::SettingsField(SettingsField::TaxName, v)
                }),
            ),
            field(
                "default tax %",
                tf("", "0", &s.default_tax_rate.to_string(), |v| {
                    Message::SettingsField(SettingsField::TaxRate, v)
                }),
            ),
        ]
        .spacing(12),
    );

    let preferences = panel(
        "data location",
        column![text(App::data_dir().display().to_string())
            .size(theme::sz(12.0))
            .font(theme::MONO)
            .style(theme::text_primary),]
        .spacing(8)
        .width(Fill),
    );

    let data_safety = panel(
        "data safety",
        column![
            text(
                "A snapshot is taken automatically once a day. Backups and exports stay on this device."
                    .to_string()
            )
            .size(theme::sz(11.0))
            .style(theme::text_faint),
            row![
                primary_btn("back up now", Message::BackupNow),
                soft_btn("restore backup…", Message::PickRestore),
                soft_btn("export json", Message::ExportJson),
            ]
            .spacing(8),
            text(format!("{} backup(s) kept", app.backups.len()))
                .size(theme::sz(11.0))
                .style(theme::text_faint),
            {
                let mut list = column![].spacing(4);
                for entry in app.audit.iter().take(5) {
                    list = list.push(
                        container(
                            text(format!(
                                "{} · {} {} {}",
                                entry.created_at, entry.action, entry.entity, entry.details
                            ))
                            .size(theme::sz(10.0))
                            .font(theme::MONO)
                            .style(theme::text_faint),
                        )
                        .style(theme::card)
                        .padding([6, 9])
                        .width(Fill),
                    );
                }
                list
            },
        ]
        .spacing(10)
        .width(Fill),
    );

    let security_body = if app.db_key.is_some() {
        column![
            text("This database is encrypted with SQLCipher.".to_string())
                .size(theme::sz(11.0))
                .style(theme::text_faint),
            row![
                soft_btn("lock now", Message::LockNow),
                text("A backup was kept before encryption and remains on this device.".to_string())
                    .size(theme::sz(11.0))
                    .style(theme::text_faint),
            ]
            .spacing(10)
            .align_y(Center),
            container(iced::widget::Space::new().height(1))
                .width(Fill)
                .style(theme::divider),
            text("change passphrase".to_string())
                .size(theme::sz(12.0))
                .font(theme::MONO)
                .style(theme::text_primary),
            row![
                field(
                    "new passphrase",
                    text_input("At least 8 characters", &app.new_passphrase)
                        .on_input(Message::ChangePassphrase)
                        .secure(true)
                        .padding([10, 12])
                        .size(theme::sz(13.0))
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
                field(
                    "confirm new passphrase",
                    text_input("Repeat passphrase", &app.new_passphrase_confirm)
                        .on_input(Message::ChangePassphraseConfirm)
                        .secure(true)
                        .padding([10, 12])
                        .size(theme::sz(13.0))
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
            ]
            .spacing(12),
            row![
                primary_btn("change passphrase", Message::SaveNewPassphrase),
                text("Changing the passphrase also creates a new recovery key.".to_string())
                    .size(theme::sz(11.0))
                    .style(theme::text_faint),
            ]
            .spacing(10)
            .align_y(Center),
            row![
                soft_btn("new recovery key", Message::RegenerateRecoveryKey),
                text("Rotate the recovery key and show it once.".to_string())
                    .size(theme::sz(11.0))
                    .style(theme::text_faint),
            ]
            .spacing(10)
            .align_y(Center),
        ]
        .spacing(10)
        .width(Fill)
    } else {
        column![
            text(
                "Encrypt the database with a passphrase. You will need it every time Ledger starts."
                    .to_string()
            )
            .size(theme::sz(11.0))
            .style(theme::text_faint),
            row![
                field(
                    "passphrase",
                    text_input("At least 8 characters", &app.encrypt_passphrase)
                        .on_input(Message::EncryptPassphrase)
                        .secure(true)
                        .padding([10, 12])
                        .size(theme::sz(13.0))
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
                field(
                    "confirm passphrase",
                    text_input("Repeat passphrase", &app.encrypt_confirm)
                        .on_input(Message::EncryptConfirm)
                        .secure(true)
                        .padding([10, 12])
                        .size(theme::sz(13.0))
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
            ]
            .spacing(12),
            row![
                primary_btn("encrypt database", Message::EnableEncryption),
                text("A recovery key is generated next; save it somewhere safe.".to_string())
                    .size(theme::sz(11.0))
                    .style(theme::text_faint),
            ]
            .spacing(10)
            .align_y(Center),
        ]
        .spacing(10)
        .width(Fill)
    };

    let security = panel("encryption", security_body);

    super::page(
        column![
            header,
            company,
            vspace(16),
            payment_details,
            vspace(16),
            defaults,
            vspace(16),
            preferences,
            vspace(16),
            data_safety,
            vspace(16),
            security,
            vspace(20),
        ]
        .width(Fill),
    )
}

fn field<'a>(name: &str, control: Element<'a, Message>) -> Element<'a, Message> {
    column![
        text(name.to_string())
            .size(theme::sz(11.0))
            .font(theme::MONO)
            .style(theme::text_muted),
        control,
    ]
    .spacing(6)
    .width(Fill)
    .into()
}

fn tf<'a>(
    label: &str,
    placeholder: &str,
    value: &str,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let input: Element<'a, Message> = text_input(placeholder, value)
        .on_input(on_input)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(Fill)
        .style(theme::text_input)
        .into();

    if label.is_empty() {
        input
    } else {
        field(label, input)
    }
}

fn ti<'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
) -> iced::widget::TextInput<'a, Message> {
    text_input(placeholder, value)
        .on_input(on_input)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(Fill)
        .style(theme::text_input)
}
