use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, panel, table_header, table_row,
    vspace,
};
use crate::app::{App, Message};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();
    let total: Decimal = app.payments.iter().map(|p| p.amount).sum();

    let header = page_header(
        "Payments",
        &format!("{} payments received", app.payments.len()),
        vec![],
    );

    let search = text_input("search payments…", &app.payment_search)
        .on_input(Message::PaymentSearch)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(360)
        .style(theme::text_input);

    let toolbar = panel(
        "search",
        row![
            search,
            hfill(),
            text(format!(
                "total collected · {}",
                format_currency(total, &currency)
            ))
            .size(theme::sz(12.0))
            .font(theme::MONO)
            .style(theme::text_success),
        ]
        .spacing(12)
        .align_y(Center),
    );

    super::page(
        column![
            header,
            toolbar,
            vspace(16),
            panel("payments", table_body(app, &currency)),
        ]
        .width(Fill),
    )
}

fn table_body<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("invoice", 130.0),
            th("date", 130.0),
            th("method", 170.0),
            th("reference", Fill),
            th_right("amount", 140.0),
            th("", 130.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(6);
    let payments = app.filtered_payments();
    if payments.is_empty() {
        body = body.push(empty_state(
            "no payments recorded",
            "record payments against your invoices",
        ));
    } else {
        for p in payments {
            let content = row![
                container(
                    text(app.invoice_number_for(p.invoice_id))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(theme::text_accent)
                )
                .width(130.0),
                container(
                    text(p.date.to_string())
                        .size(theme::sz(12.0))
                        .style(theme::text_muted)
                )
                .width(130.0),
                container(
                    text(p.method.clone())
                        .size(theme::sz(12.0))
                        .style(theme::text_primary)
                )
                .width(170.0),
                container(
                    text(if p.reference.is_empty() {
                        "—".to_string()
                    } else {
                        p.reference.clone()
                    })
                    .size(theme::sz(12.0))
                    .style(theme::text_muted)
                )
                .width(Fill),
                container(
                    text(format_currency(p.amount, currency))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(theme::text_success)
                )
                .width(140.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("edit", Message::EditPayment(p.id.unwrap_or_default())),
                        mini_danger_btn("rm", Message::AskDeletePayment(p.id.unwrap_or_default())),
                    ]
                    .spacing(6)
                    .align_y(Center)
                )
                .width(130.0),
            ]
            .spacing(12)
            .align_y(Center);

            body = body.push(table_row(content));
        }
    }

    column![head, vspace(6), body].width(Fill).into()
}

fn th<'a>(label: &str, width: impl Into<iced::Length>) -> Element<'a, Message> {
    container(
        text(label.to_uppercase())
            .size(theme::sz(10.0))
            .font(theme::MONO)
            .style(theme::text_faint),
    )
    .width(width)
    .into()
}

fn th_right<'a>(label: &str, width: f32) -> Element<'a, Message> {
    container(
        text(label.to_uppercase())
            .size(theme::sz(10.0))
            .font(theme::MONO)
            .style(theme::text_faint),
    )
    .width(width)
    .align_x(Right)
    .into()
}
