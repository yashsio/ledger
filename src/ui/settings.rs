use iced::widget::{column, container, pick_list, row, text, text_input};
use iced::{Element, Fill};

use super::theme;
use super::widgets::{page_header, primary_btn, soft_btn, vspace};
use crate::app::{currency_choices, App, Message, SettingsField};

pub fn view(app: &App) -> Element<'_, Message> {
    let s = &app.settings;

    let header = page_header(
        "Settings",
        "Company details and invoice defaults",
        vec![primary_btn("Save settings", Message::SaveSettings).into()],
    );

    let company = card(
        column![
            text("Company".to_string())
                .size(15)
                .style(theme::text_primary),
            vspace(16),
            tf("Company name", "Acme Inc.", &s.company_name, |v| {
                Message::SettingsField(SettingsField::CompanyName, v)
            }),
            row![
                tf("Phone", "+1 555 0100", &s.company_phone, |v| {
                    Message::SettingsField(SettingsField::CompanyPhone, v)
                }),
                tf("Email", "billing@acme.com", &s.company_email, |v| {
                    Message::SettingsField(SettingsField::CompanyEmail, v)
                }),
            ]
            .spacing(14),
            tf("Tax / VAT ID", "Optional", &s.company_tax_id, |v| {
                Message::SettingsField(SettingsField::CompanyTaxId, v)
            }),
            tf(
                "Address",
                "123 Main St, Springfield",
                &s.company_address,
                |v| { Message::SettingsField(SettingsField::CompanyAddress, v) }
            ),
            field(
                "Company logo",
                row![
                    Into::<iced::Element<'_, Message>>::into(ti(
                        "Path to a PNG or JPEG file",
                        &s.company_logo_path,
                        |v| { Message::SettingsField(SettingsField::CompanyLogoPath, v) }
                    )),
                    soft_btn("Clear", Message::ClearLogo),
                ]
                .spacing(8)
                .into(),
            ),
        ]
        .spacing(14)
        .width(Fill),
    );

    let payment_details = column![
        text("Payment details".to_string())
            .size(15)
            .style(theme::text_primary),
        text(
            "Shown on every invoice, with a scannable QR code when a payment link is set."
                .to_string()
        )
        .size(12)
        .style(theme::text_muted),
        vspace(16),
        row![
            tf("Bank name", "First National Bank", &s.bank_name, |v| {
                Message::SettingsField(SettingsField::BankName, v)
            }),
            tf("Account name", "Acme Inc.", &s.bank_account_name, |v| {
                Message::SettingsField(SettingsField::BankAccountName, v)
            }),
        ]
        .spacing(14),
        row![
            tf(
                "Account number",
                "000123456789",
                &s.bank_account_number,
                |v| Message::SettingsField(SettingsField::BankAccountNumber, v)
            ),
            tf("IBAN", "GB00 BANK 0000 0000 0000 00", &s.bank_iban, |v| {
                Message::SettingsField(SettingsField::BankIban, v)
            }),
        ]
        .spacing(14),
        row![
            tf("SWIFT / BIC", "BANKGB2L", &s.bank_swift, |v| {
                Message::SettingsField(SettingsField::BankSwift, v)
            }),
            tf(
                "Payment link",
                "https://pay.example.com/acme",
                &s.payment_link,
                |v| Message::SettingsField(SettingsField::PaymentLink, v)
            ),
        ]
        .spacing(14),
    ]
    .spacing(14)
    .width(Fill);

    let defaults = column![
        text("Invoice defaults".to_string())
            .size(15)
            .style(theme::text_primary),
        vspace(16),
        row![
            field(
                "Default currency",
                pick_list(
                    currency_choices(),
                    Some(s.default_currency.clone()),
                    Message::SetDefaultCurrency
                )
                .padding([9, 12])
                .width(Fill)
                .style(theme::pick_list)
                .menu_style(theme::pick_menu)
                .into(),
            ),
            field(
                "Default tax name",
                tf("Tax", "Tax", &s.default_tax_name, |v| {
                    Message::SettingsField(SettingsField::TaxName, v)
                }),
            ),
            field(
                "Default tax rate %",
                tf("0", "0", &s.default_tax_rate.to_string(), |v| {
                    Message::SettingsField(SettingsField::TaxRate, v)
                }),
            ),
        ]
        .spacing(14),
    ]
    .spacing(14)
    .width(Fill);

    let preferences = column![
        text("Preferences".to_string())
            .size(15)
            .style(theme::text_primary),
        vspace(14),
        row![
            column![
                text(
                    if app.dark_mode {
                        "Dark theme is on"
                    } else {
                        "Light theme is on"
                    }
                    .to_string()
                )
                .size(14)
                .style(theme::text_primary),
                text("Switch between light and dark appearance".to_string())
                    .size(12)
                    .style(theme::text_muted),
            ]
            .spacing(2)
            .width(Fill),
            soft_btn("Toggle theme", Message::ToggleTheme),
        ]
        .align_y(iced::Center),
        vspace(14),
        container(iced::widget::Space::new().height(1))
            .width(Fill)
            .style(theme::divider),
        vspace(14),
        column![
            text("Data location".to_string())
                .size(12)
                .style(theme::text_muted),
            text(App::data_dir().display().to_string())
                .size(13)
                .style(theme::text_primary),
        ]
        .spacing(4),
    ]
    .spacing(10)
    .width(Fill);

    let data_safety = column![
        text("Data safety".to_string())
            .size(15)
            .style(theme::text_primary),
        text(
            "A snapshot is taken automatically once a day. Backups and exports stay on this device."
                .to_string()
        )
        .size(12)
        .style(theme::text_muted),
        vspace(14),
        row![
            primary_btn("Back up now", Message::BackupNow),
            soft_btn("Restore backup…", Message::PickRestore),
            soft_btn("Export JSON", Message::ExportJson),
        ]
        .spacing(10),
        vspace(6),
        text(format!("{} backup(s) kept", app.backups.len()))
            .size(12)
            .style(theme::text_muted),
        {
            let mut list = column![].spacing(3);
            for entry in app.audit.iter().take(5) {
                list = list.push(
                    text(format!(
                        "{} · {} {} {}",
                        entry.created_at, entry.action, entry.entity, entry.details
                    ))
                    .size(11)
                    .style(theme::text_muted),
                );
            }
            list
        },
    ]
    .spacing(6)
    .width(Fill);

    let security = if app.db_key.is_some() {
        column![
            text("Encryption".to_string())
                .size(15)
                .style(theme::text_primary),
            text("This database is encrypted with SQLCipher.".to_string())
                .size(12)
                .style(theme::text_muted),
            vspace(14),
            row![
                soft_btn("Lock now", Message::LockNow),
                text("A backup was kept before encryption and remains on this device.".to_string())
                    .size(12)
                    .style(theme::text_muted),
            ]
            .spacing(10)
            .align_y(iced::Center),
            vspace(14),
            container(iced::widget::Space::new().height(1))
                .width(Fill)
                .style(theme::divider),
            vspace(14),
            text("Change passphrase".to_string())
                .size(13)
                .style(theme::text_primary),
            row![
                field(
                    "New passphrase",
                    text_input("At least 8 characters", &app.new_passphrase)
                        .on_input(Message::ChangePassphrase)
                        .secure(true)
                        .padding([9, 12])
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
                field(
                    "Confirm new passphrase",
                    text_input("Repeat passphrase", &app.new_passphrase_confirm)
                        .on_input(Message::ChangePassphraseConfirm)
                        .secure(true)
                        .padding([9, 12])
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
            ]
            .spacing(14),
            vspace(6),
            row![
                primary_btn("Change passphrase", Message::SaveNewPassphrase),
                text("Changing the passphrase also creates a new recovery key.".to_string())
                    .size(12)
                    .style(theme::text_muted),
            ]
            .spacing(10)
            .align_y(iced::Center),
            vspace(10),
            row![
                soft_btn("New recovery key", Message::RegenerateRecoveryKey),
                text("Rotate the recovery key and show it once.".to_string())
                    .size(12)
                    .style(theme::text_muted),
            ]
            .spacing(10)
            .align_y(iced::Center),
        ]
        .spacing(6)
        .width(Fill)
    } else {
        column![
            text("Encryption".to_string())
                .size(15)
                .style(theme::text_primary),
            text(
                "Encrypt the database with a passphrase. You will need it every time Ledger starts."
                    .to_string()
            )
            .size(12)
            .style(theme::text_muted),
            vspace(10),
            row![
                field(
                    "Passphrase",
                    text_input("At least 8 characters", &app.encrypt_passphrase)
                        .on_input(Message::EncryptPassphrase)
                        .secure(true)
                        .padding([9, 12])
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
                field(
                    "Confirm passphrase",
                    text_input("Repeat passphrase", &app.encrypt_confirm)
                        .on_input(Message::EncryptConfirm)
                        .secure(true)
                        .padding([9, 12])
                        .width(Fill)
                        .style(theme::text_input)
                        .into(),
                ),
            ]
            .spacing(14),
            vspace(6),
            row![
                primary_btn("Encrypt database", Message::EnableEncryption),
                text(
                    "A recovery key is generated next; save it somewhere safe.".to_string()
                )
                .size(12)
                .style(theme::text_muted),
            ]
            .spacing(10)
            .align_y(iced::Center),
        ]
        .spacing(6)
        .width(Fill)
    };

    super::page(
        column![
            header,
            vspace(18),
            company,
            vspace(16),
            card(payment_details),
            vspace(16),
            card(defaults),
            vspace(16),
            card(preferences),
            vspace(16),
            card(data_safety),
            vspace(16),
            card(security),
            vspace(20),
        ]
        .width(Fill),
    )
}

fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(20)
        .width(Fill)
        .style(theme::card)
        .into()
}

fn field<'a>(name: &str, control: Element<'a, Message>) -> Element<'a, Message> {
    column![
        text(name.to_uppercase()).size(11).style(theme::text_muted),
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
    field(
        label,
        text_input(placeholder, value)
            .on_input(on_input)
            .padding([9, 12])
            .width(Fill)
            .style(theme::text_input)
            .into(),
    )
}

fn ti<'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
) -> iced::widget::TextInput<'a, Message> {
    text_input(placeholder, value)
        .on_input(on_input)
        .padding([9, 12])
        .width(Fill)
        .style(theme::text_input)
}
