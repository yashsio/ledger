use iced::widget::{column, container, pick_list, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, panel, pill, primary_btn,
    table_header, table_row, vspace,
};
use crate::app::{App, Message};
use crate::models::InvoiceStatus;
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let header = page_header(
        "Invoices",
        &format!("{} invoices", app.invoices.len()),
        vec![primary_btn("new invoice", Message::NewInvoice).into()],
    );

    let mut statuses = vec!["All".to_string()];
    statuses.extend(InvoiceStatus::all().iter().map(|s| s.as_str().to_string()));

    let search = text_input("search by number or client…", &app.invoice_search)
        .on_input(Message::InvoiceSearch)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(340)
        .style(theme::text_input);

    let filter = pick_list(
        statuses,
        Some(app.invoice_status_filter.clone()),
        Message::InvoiceStatusFilter,
    )
    .padding([10, 12])
    .text_size(theme::sz(13.0))
    .width(180)
    .style(theme::pick_list)
    .menu_style(theme::pick_menu);

    let outstanding: Decimal = app
        .filtered_invoices()
        .iter()
        .filter(|i| i.status != InvoiceStatus::Draft && i.status != InvoiceStatus::Void)
        .map(|i| i.balance_due())
        .sum();

    let toolbar = panel(
        "filters",
        row![
            search,
            filter,
            hfill(),
            text(format!(
                "outstanding · {}",
                format_currency(outstanding, &currency)
            ))
            .size(theme::sz(12.0))
            .font(theme::MONO)
            .style(theme::text_warning),
        ]
        .spacing(12)
        .align_y(Center),
    );

    super::page(
        column![
            header,
            toolbar,
            vspace(16),
            panel("invoices", table_body(app)),
        ]
        .width(Fill),
    )
}

fn table_body<'a>(app: &App) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("invoice", 120.0),
            th("client", Fill),
            th("date", 100.0),
            th("due", 100.0),
            th("status", 100.0),
            th_right("total", 110.0),
            th_right("balance", 110.0),
            th("", 230.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(6);
    let invoices = app.filtered_invoices();
    if invoices.is_empty() {
        body = body.push(empty_state(
            "no invoices yet",
            "create your first invoice to get paid",
        ));
    } else {
        for inv in invoices {
            let id = inv.id.unwrap_or_default();
            let due = inv
                .due_date
                .map(|d| d.to_string())
                .unwrap_or_else(|| "—".to_string());

            let content = row![
                container(
                    text(inv.invoice_number.clone())
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(theme::text_accent)
                )
                .width(120.0),
                container(
                    text(inv.client_name.clone())
                        .size(theme::sz(12.0))
                        .style(theme::text_primary)
                )
                .width(Fill),
                container(
                    text(inv.invoice_date.to_string())
                        .size(theme::sz(12.0))
                        .style(theme::text_muted)
                )
                .width(100.0),
                container(text(due).size(theme::sz(12.0)).style(theme::text_muted)).width(100.0),
                container(pill(inv.status.as_str(), theme::status_badge(inv.status))).width(100.0),
                container(
                    text(format_currency(inv.grand_total, &inv.currency))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(theme::text_primary)
                )
                .width(110.0)
                .align_x(Right),
                container(
                    text(format_currency(inv.balance_due(), &inv.currency))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(if inv.balance_due() > Decimal::ZERO {
                            theme::text_warning
                        } else {
                            theme::text_success
                        })
                )
                .width(110.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("pay", Message::OpenPayments(id)),
                        mini_btn("pdf", Message::ExportInvoicePdf(id)),
                        mini_btn("edit", Message::EditInvoice(id)),
                        mini_danger_btn("rm", Message::AskDeleteInvoice(id)),
                    ]
                    .spacing(6)
                )
                .width(230.0),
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
