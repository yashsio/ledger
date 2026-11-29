use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{empty_state, hfill, page_header, table_header, table_row, vspace};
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

    let search = text_input("Search payments…", &app.payment_search)
        .on_input(Message::PaymentSearch)
        .padding([9, 12])
        .width(360)
        .style(theme::text_input);

    let toolbar = row![
        search,
        hfill(),
        text(format!(
            "Total collected: {}",
            format_currency(total, &currency)
        ))
        .size(14)
        .style(theme::text_success),
    ]
    .spacing(12)
    .align_y(Center);

    super::page(
        column![
            header,
            vspace(18),
            toolbar,
            vspace(14),
            table_card(app, &currency)
        ]
        .width(Fill),
    )
}

fn table_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("Invoice", 130.0),
            th("Date", 130.0),
            th("Method", 170.0),
            th("Reference", Fill),
            th_right("Amount", 140.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(0);
    let payments = app.filtered_payments();
    if payments.is_empty() {
        body = body.push(empty_state(
            "No payments recorded",
            "Record payments against your invoices",
        ));
    } else {
        for p in payments {
            let content = row![
                container(
                    text(app.invoice_number_for(p.invoice_id))
                        .size(13)
                        .style(theme::text_accent)
                )
                .width(130.0),
                container(text(p.date.to_string()).size(13).style(theme::text_muted)).width(130.0),
                container(text(p.method.clone()).size(13).style(theme::text_primary)).width(170.0),
                container(
                    text(if p.reference.is_empty() {
                        "—".to_string()
                    } else {
                        p.reference.clone()
                    })
                    .size(13)
                    .style(theme::text_muted)
                )
                .width(Fill),
                container(
                    text(format_currency(p.amount, currency))
                        .size(13)
                        .style(theme::text_success)
                )
                .width(140.0)
                .align_x(Right),
            ]
            .spacing(12)
            .align_y(Center);

            body = body.push(table_row(content));
        }
    }

    container(column![head, body].width(Fill))
        .width(Fill)
        .style(theme::card)
        .into()
}

fn th<'a>(label: &str, width: impl Into<iced::Length>) -> Element<'a, Message> {
    container(text(label.to_string()).size(11).style(theme::text_muted))
        .width(width)
        .into()
}

fn th_right<'a>(label: &str, width: f32) -> Element<'a, Message> {
    container(text(label.to_string()).size(11).style(theme::text_muted))
        .width(width)
        .align_x(Right)
        .into()
}
