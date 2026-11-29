use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, primary_btn, selectable_row,
    table_header, vspace,
};
use crate::app::{App, Message};
use crate::utils::format_currency;
use rust_decimal::Decimal;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();
    let header = page_header(
        "Clients",
        &format!("{} saved clients", app.clients.len()),
        vec![primary_btn("New client", Message::NewClient).into()],
    );

    let search = text_input("Search by name, email or phone…", &app.client_search)
        .on_input(Message::ClientSearch)
        .padding([9, 12])
        .width(360)
        .style(theme::text_input);

    let toolbar = row![search, hfill()].align_y(Center);

    let table = table_card(app, &currency);

    super::page(column![header, vspace(18), toolbar, vspace(14), table].width(Fill))
}

fn table_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("Name", Fill),
            th("Email", Fill),
            th("Phone", 170.0),
            th_right("Outstanding", 160.0),
            th("", 150.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(0);
    let clients = app.filtered_clients();
    if clients.is_empty() {
        body = body.push(empty_state(
            "No clients yet",
            "Add your first client to start invoicing",
        ));
    } else {
        for c in clients {
            let id = c.id.unwrap_or_default();
            let selected = app.selected_client == Some(id);
            let outstanding = app
                .client_balances
                .get(&id)
                .copied()
                .unwrap_or(Decimal::ZERO);

            let content = row![
                container(text(c.name.clone()).size(14).style(theme::text_primary)).width(Fill),
                container(
                    text(if c.email.is_empty() {
                        "—".to_string()
                    } else {
                        c.email.clone()
                    })
                    .size(13)
                    .style(theme::text_muted)
                )
                .width(Fill),
                container(
                    text(if c.phone.is_empty() {
                        "—".to_string()
                    } else {
                        c.phone.clone()
                    })
                    .size(13)
                    .style(theme::text_muted)
                )
                .width(170.0),
                container(text(format_currency(outstanding, currency)).size(13).style(
                    if outstanding > Decimal::ZERO {
                        theme::text_warning
                    } else {
                        theme::text_muted
                    }
                ))
                .width(160.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("Edit", Message::EditClient(id)),
                        mini_danger_btn("Delete", Message::AskDeleteClient(id)),
                    ]
                    .spacing(6)
                )
                .width(150.0),
            ]
            .spacing(12)
            .align_y(Center);

            body = body.push(selectable_row(selected, Message::SelectClient(id), content));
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
