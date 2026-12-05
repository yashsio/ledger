use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, panel, primary_btn, selectable_row,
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
        vec![primary_btn("new client", Message::NewClient).into()],
    );

    let search = text_input("search by name, email or phone…", &app.client_search)
        .on_input(Message::ClientSearch)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(360)
        .style(theme::text_input);

    let toolbar = panel("search", row![search, hfill()].align_y(Center));

    super::page(
        column![
            header,
            toolbar,
            vspace(16),
            panel("clients", table_body(app, &currency)),
        ]
        .width(Fill),
    )
}

fn table_body<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("name", Fill),
            th("email", Fill),
            th("phone", 170.0),
            th_right("outstanding", 160.0),
            th("", 150.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(6);
    let clients = app.filtered_clients();
    if clients.is_empty() {
        body = body.push(empty_state(
            "no clients yet",
            "add your first client to start invoicing",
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
                container(
                    text(c.name.clone())
                        .size(theme::sz(12.0))
                        .style(theme::text_primary)
                )
                .width(Fill),
                container(
                    text(if c.email.is_empty() {
                        "—".to_string()
                    } else {
                        c.email.clone()
                    })
                    .size(theme::sz(12.0))
                    .style(theme::text_muted)
                )
                .width(Fill),
                container(
                    text(if c.phone.is_empty() {
                        "—".to_string()
                    } else {
                        c.phone.clone()
                    })
                    .size(theme::sz(12.0))
                    .style(theme::text_muted)
                )
                .width(170.0),
                container(
                    text(format_currency(outstanding, currency))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(if outstanding > Decimal::ZERO {
                            theme::text_warning
                        } else {
                            theme::text_muted
                        })
                )
                .width(160.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("edit", Message::EditClient(id)),
                        mini_danger_btn("rm", Message::AskDeleteClient(id)),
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
