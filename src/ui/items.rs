use iced::widget::{column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, pill, primary_btn, selectable_row,
    table_header, vspace,
};
use crate::app::{App, Message};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();
    let header = page_header(
        "Items & Services",
        &format!("{} catalog entries", app.items.len()),
        vec![primary_btn("New item", Message::NewItem).into()],
    );

    let search = text_input("Search items…", &app.item_search)
        .on_input(Message::ItemSearch)
        .padding([9, 12])
        .width(360)
        .style(theme::text_input);

    let toolbar = row![search, hfill()].align_y(Center);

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
            th("Item", Fill),
            th_right("Unit price", 150.0),
            th_right("Tax %", 100.0),
            th("Unit", 110.0),
            th("Status", 120.0),
            th("", 150.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(0);
    let items = app.filtered_items();
    if items.is_empty() {
        body = body.push(empty_state(
            "No items yet",
            "Add products or services you bill for",
        ));
    } else {
        for item in items {
            let id = item.id.unwrap_or_default();
            let selected = app.selected_item == Some(id);

            let content = row![
                container(
                    column![
                        text(item.name.clone()).size(14).style(theme::text_primary),
                        text(if item.description.is_empty() {
                            "—".to_string()
                        } else {
                            item.description.clone()
                        })
                        .size(12)
                        .style(theme::text_muted),
                    ]
                    .spacing(2)
                )
                .width(Fill),
                container(
                    text(format_currency(item.unit_price, currency))
                        .size(13)
                        .style(theme::text_primary)
                )
                .width(150.0)
                .align_x(Right),
                container(
                    text(format!("{}%", item.tax_rate))
                        .size(13)
                        .style(theme::text_muted)
                )
                .width(100.0)
                .align_x(Right),
                container(text(item.unit.clone()).size(13).style(theme::text_muted)).width(110.0),
                container(pill(
                    if item.is_active { "Active" } else { "Inactive" },
                    if item.is_active {
                        theme::Badge::Success
                    } else {
                        theme::Badge::Neutral
                    },
                ))
                .width(120.0),
                container(
                    row![
                        mini_btn("Edit", Message::EditItem(id)),
                        mini_danger_btn("Delete", Message::AskDeleteItem(id)),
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
