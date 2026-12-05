use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, panel, pill, primary_btn,
    selectable_row, table_header, vspace,
};
use crate::app::{App, Message};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();
    let header = page_header(
        "Items & Services",
        &format!("{} catalog entries", app.items.len()),
        vec![primary_btn("new item", Message::NewItem).into()],
    );

    let search = text_input("search items…", &app.item_search)
        .on_input(Message::ItemSearch)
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
            panel("catalog", table_body(app, &currency)),
        ]
        .width(Fill),
    )
}

fn table_body<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let head = table_header(
        row![
            th("item", Fill),
            th_right("unit price", 150.0),
            th_right("tax %", 100.0),
            th("unit", 110.0),
            th("status", 120.0),
            th("", 150.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(6);
    let items = app.filtered_items();
    if items.is_empty() {
        body = body.push(empty_state(
            "no items yet",
            "add products or services you bill for",
        ));
    } else {
        for item in items {
            let id = item.id.unwrap_or_default();
            let selected = app.selected_item == Some(id);

            let content = row![
                container(
                    column![
                        text(item.name.clone())
                            .size(theme::sz(12.0))
                            .style(theme::text_primary),
                        text(if item.description.is_empty() {
                            "—".to_string()
                        } else {
                            item.description.clone()
                        })
                        .size(theme::sz(11.0))
                        .style(theme::text_faint),
                    ]
                    .spacing(2)
                )
                .width(Fill),
                container(
                    text(format_currency(item.unit_price, currency))
                        .size(theme::sz(12.0))
                        .font(theme::MONO)
                        .style(theme::text_primary)
                )
                .width(150.0)
                .align_x(Right),
                container(
                    text(format!("{}%", item.tax_rate))
                        .size(theme::sz(12.0))
                        .style(theme::text_muted)
                )
                .width(100.0)
                .align_x(Right),
                container(
                    text(item.unit.clone())
                        .size(theme::sz(12.0))
                        .style(theme::text_muted)
                )
                .width(110.0),
                container(pill(
                    if item.is_active { "active" } else { "inactive" },
                    if item.is_active {
                        theme::Badge::Success
                    } else {
                        theme::Badge::Neutral
                    },
                ))
                .width(120.0),
                container(
                    row![
                        mini_btn("edit", Message::EditItem(id)),
                        mini_danger_btn("rm", Message::AskDeleteItem(id)),
                    ]
                    .spacing(6)
                )
                .width(150.0),
            ]
            .spacing(12)
            .align_y(Center);

            body = body.push(selectable_row(selected, Message::SelectItem(id), content));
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
