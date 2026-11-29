use iced::widget::{column, container, pick_list, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, pill, primary_btn, table_header,
    table_row, vspace,
};
use crate::app::{App, Message};
use crate::models::InvoiceStatus;
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let header = page_header(
        "Invoices",
        &format!("{} invoices", app.invoices.len()),
        vec![primary_btn("New invoice", Message::NewInvoice).into()],
    );

    let mut statuses = vec!["All".to_string()];
    statuses.extend(InvoiceStatus::all().iter().map(|s| s.as_str().to_string()));

    let search = text_input("Search by number or client…", &app.invoice_search)
        .on_input(Message::InvoiceSearch)
        .padding([9, 12])
        .width(340)
        .style(theme::text_input);

    let filter = pick_list(
        statuses,
        Some(app.invoice_status_filter.clone()),
        Message::InvoiceStatusFilter,
    )
    .padding([9, 12])
    .width(180)
    .style(theme::pick_list)
    .menu_style(theme::pick_menu);

    let outstanding: Decimal = app
        .filtered_invoices()
        .iter()
        .map(|i| i.balance_due())
        .sum();

    let toolbar = row![
        search,
        filter,
        hfill(),
        text(format!(
            "Outstanding: {}",
            format_currency(outstanding, &currency)
        ))
        .size(14)
        .style(theme::text_warning),
    ]
    .spacing(12)
    .align_y(Center);

    super::page(column![header, vspace(18), toolbar, vspace(14), table_card(app)].width(Fill))
}

fn table_card<'a>(app: &App) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("Invoice", 120.0),
            th("Client", Fill),
            th("Date", 120.0),
            th("Due", 120.0),
            th("Status", 120.0),
            th_right("Total", 130.0),
            th_right("Balance", 130.0),
            th("", 260.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(0);
    let invoices = app.filtered_invoices();
    if invoices.is_empty() {
        body = body.push(empty_state(
            "No invoices yet",
            "Create your first invoice to get paid",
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
                        .size(13)
                        .style(theme::text_accent)
                )
                .width(120.0),
                container(
                    text(inv.client_name.clone())
                        .size(14)
                        .style(theme::text_primary)
                )
                .width(Fill),
                container(
                    text(inv.invoice_date.to_string())
                        .size(13)
                        .style(theme::text_muted)
                )
                .width(120.0),
                container(text(due).size(13).style(theme::text_muted)).width(120.0),
                container(pill(inv.status.as_str(), theme::status_badge(inv.status))).width(120.0),
                container(
                    text(format_currency(inv.grand_total, &inv.currency))
                        .size(13)
                        .style(theme::text_primary)
                )
                .width(130.0)
                .align_x(Right),
                container(
                    text(format_currency(inv.balance_due(), &inv.currency))
                        .size(13)
                        .style(if inv.balance_due() > Decimal::ZERO {
                            theme::text_warning
                        } else {
                            theme::text_success
                        })
                )
                .width(130.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("Pay", Message::OpenPayments(id)),
                        mini_btn("PDF", Message::ExportInvoicePdf(id)),
                        mini_btn("Edit", Message::EditInvoice(id)),
                        mini_danger_btn("Delete", Message::AskDeleteInvoice(id)),
                    ]
                    .spacing(6)
                )
                .width(260.0),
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
