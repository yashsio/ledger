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
            tf(
                "Address",
                "123 Main St, Springfield",
                &s.company_address,
                |v| { Message::SettingsField(SettingsField::CompanyAddress, v) }
            ),
        ]
        .spacing(14)
        .width(Fill),
    );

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

    super::page(
        column![
            header,
            vspace(18),
            company,
            vspace(16),
            card(defaults),
            vspace(16),
            card(preferences),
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
