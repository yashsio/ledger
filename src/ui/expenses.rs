use iced::widget::{column, container, pick_list, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, mini_danger_btn, page_header, pill, primary_btn, selectable_row,
    table_header, vspace,
};
use crate::app::{expense_categories, App, Message};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let mut options = vec!["All".to_string()];
    options.extend(expense_categories());
    let selected = if app.expense_category.is_empty() {
        "All".to_string()
    } else {
        app.expense_category.clone()
    };

    let header = page_header(
        "Expenses",
        &format!("{} records", app.expenses.len()),
        vec![primary_btn("Add expense", Message::NewExpense).into()],
    );

    let search = text_input("Search expenses…", &app.expense_search)
        .on_input(Message::ExpenseSearch)
        .padding([9, 12])
        .width(340)
        .style(theme::text_input);

    let filter = pick_list(options, Some(selected), Message::ExpenseCategory)
        .padding([9, 12])
        .width(200)
        .style(theme::pick_list)
        .menu_style(theme::pick_menu);

    let total: Decimal = app.filtered_expenses().iter().map(|e| e.amount).sum();

    let toolbar = row![
        search,
        filter,
        hfill(),
        text(format!("Total: {}", format_currency(total, &currency)))
            .size(14)
            .style(theme::text_primary),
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
            th("Date", 120.0),
            th("Category", 170.0),
            th("Description", Fill),
            th("Vendor", Fill),
            th_right("Amount", 130.0),
            th("", 150.0),
        ]
        .spacing(12),
    );

    let mut body = column![].spacing(0);
    let expenses = app.filtered_expenses();
    if expenses.is_empty() {
        body = body.push(empty_state(
            "No expenses recorded",
            "Track spending to understand your profit",
        ));
    } else {
        for e in expenses {
            let id = e.id.unwrap_or_default();
            let selected = app.selected_expense == Some(id);

            let content = row![
                container(text(e.date.to_string()).size(13).style(theme::text_muted)).width(120.0),
                container(pill(e.category.clone(), theme::Badge::Neutral)).width(170.0),
                container(
                    text(e.description.clone())
                        .size(14)
                        .style(theme::text_primary)
                )
                .width(Fill),
                container(
                    text(if e.vendor.is_empty() {
                        "—".to_string()
                    } else {
                        e.vendor.clone()
                    })
                    .size(13)
                    .style(theme::text_muted)
                )
                .width(Fill),
                container(
                    text(format_currency(e.amount, currency))
                        .size(13)
                        .style(theme::text_danger)
                )
                .width(130.0)
                .align_x(Right),
                container(
                    row![
                        mini_btn("Edit", Message::EditExpense(id)),
                        mini_danger_btn("Delete", Message::AskDeleteExpense(id)),
                    ]
                    .spacing(6)
                )
                .width(150.0),
            ]
            .spacing(12)
            .align_y(Center);

            body = body.push(selectable_row(
                selected,
                Message::SelectExpense(id),
                content,
            ));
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
