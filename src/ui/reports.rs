use iced::widget::{button, column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    card, empty_state, hfill, mini_btn, page_header, table_header, table_row, vspace,
};
use crate::app::{App, Message, RangePreset};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let header = page_header(
        "Reports",
        "Financial performance and outstanding balances",
        vec![],
    );

    let presets = row![
        preset_button(app, RangePreset::ThisMonth),
        preset_button(app, RangePreset::LastMonth),
        preset_button(app, RangePreset::ThisQuarter),
        preset_button(app, RangePreset::ThisYear),
        preset_button(app, RangePreset::LastYear),
        preset_button(app, RangePreset::AllTime),
        preset_button(app, RangePreset::Custom),
    ]
    .spacing(8);

    let start = text_input("YYYY-MM-DD", &app.range_start)
        .on_input(Message::SetReportStart)
        .padding([8, 12])
        .width(150)
        .style(theme::text_input);
    let end = text_input("YYYY-MM-DD", &app.range_end)
        .on_input(Message::SetReportEnd)
        .padding([8, 12])
        .width(150)
        .style(theme::text_input);

    let controls = row![
        presets,
        hfill(),
        text("From".to_string()).size(12).style(theme::text_muted),
        start,
        text("To".to_string()).size(12).style(theme::text_muted),
        end,
    ]
    .spacing(10)
    .align_y(Center);

    let pl = profit_loss_card(app, &currency);
    let breakdown = breakdown_card(app, &currency);
    let outstanding = outstanding_card(app, &currency);
    let statements = statements_card(app, &currency);

    super::page(
        column![
            header,
            vspace(18),
            controls,
            vspace(18),
            pl,
            vspace(16),
            row![
                container(breakdown).width(Fill),
                container(outstanding).width(Fill),
            ]
            .spacing(16),
            vspace(16),
            statements,
            vspace(20),
        ]
        .width(Fill),
    )
}

fn preset_button<'a>(app: &App, preset: RangePreset) -> Element<'a, Message> {
    let selected = app.range == preset;
    button(text(preset.label().to_string()).size(13))
        .on_press(Message::SetRange(preset))
        .padding([8, 12])
        .style(move |t, status| theme::segment_button(t, status, selected))
        .into()
}

fn profit_loss_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let Some(pl) = app.profit_loss.as_ref() else {
        return card(empty_state("No data", "Adjust the date range")).into();
    };

    let cell = |label: &str, value: String, badge: theme::Badge| {
        container(
            column![
                text(label.to_string()).size(12).style(theme::text_muted),
                text(value)
                    .size(24)
                    .style(move |t| theme::text_badge(t, badge)),
            ]
            .spacing(6),
        )
        .width(Fill)
    };

    card(
        column![
            row![
                text("Profit & Loss".to_string())
                    .size(15)
                    .style(theme::text_primary),
                hfill(),
                mini_btn("Export CSV", Message::ExportProfitLossCsv),
            ]
            .align_y(Center),
            vspace(18),
            row![
                cell(
                    "Income",
                    format_currency(pl.total_income, currency),
                    theme::Badge::Primary
                ),
                cell(
                    "Expenses",
                    format_currency(pl.total_expenses, currency),
                    theme::Badge::Danger
                ),
                cell(
                    "Net profit",
                    format_currency(pl.net_profit, currency),
                    if pl.net_profit >= Decimal::ZERO {
                        theme::Badge::Success
                    } else {
                        theme::Badge::Danger
                    }
                ),
            ]
            .spacing(20),
        ]
        .width(Fill),
    )
    .width(Fill)
    .into()
}

fn breakdown_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut list = column![].spacing(10);
    match app.profit_loss.as_ref() {
        Some(pl) if !pl.expenses_by_category.is_empty() => {
            for (category, amount) in pl.expenses_by_category.iter().take(8) {
                list = list.push(
                    row![
                        text(category.clone())
                            .size(13)
                            .style(theme::text_primary)
                            .width(Fill),
                        text(format_currency(*amount, currency))
                            .size(13)
                            .style(theme::text_danger),
                    ]
                    .align_y(Center),
                );
            }
        }
        _ => {
            list = list.push(
                text("No expenses in range")
                    .size(13)
                    .style(theme::text_muted),
            );
        }
    }

    card(
        column![
            text("Expenses by category".to_string())
                .size(15)
                .style(theme::text_primary),
            vspace(14),
            list,
        ]
        .width(Fill),
    )
    .width(Fill)
    .into()
}

fn outstanding_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut list = column![].spacing(0);
    if app.outstanding.is_empty() {
        list = list.push(
            text("Nothing outstanding 🎉")
                .size(13)
                .style(theme::text_muted),
        );
    } else {
        list = list.push(table_header(
            row![
                th("Invoice", 110.0),
                th("Client", Fill),
                th_right("Balance", 120.0),
            ]
            .spacing(10),
        ));
        for o in app.outstanding.iter().take(8) {
            list = list.push(table_row(
                row![
                    container(
                        text(o.invoice_number.clone())
                            .size(13)
                            .style(theme::text_accent)
                    )
                    .width(110.0),
                    container(
                        text(o.client_name.clone())
                            .size(13)
                            .style(theme::text_primary)
                    )
                    .width(Fill),
                    container(
                        text(format_currency(o.balance_due, currency))
                            .size(13)
                            .style(theme::text_warning)
                    )
                    .width(120.0)
                    .align_x(Right),
                ]
                .spacing(10)
                .align_y(Center),
            ));
        }
    }

    column![card(
        column![
            row![
                text("Outstanding invoices".to_string())
                    .size(15)
                    .style(theme::text_primary),
                hfill(),
                mini_btn("Export CSV", Message::ExportOutstandingCsv),
            ]
            .align_y(Center),
            vspace(14),
            list,
        ]
        .width(Fill),
    )
    .width(Fill),]
    .into()
}

fn statements_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut body = column![table_header(
        row![
            th("Client", Fill),
            th_right("Invoices", 110.0),
            th_right("Invoiced", 140.0),
            th_right("Paid", 140.0),
            th_right("Outstanding", 140.0),
        ]
        .spacing(12),
    ),]
    .spacing(0);

    if app.statements.is_empty() {
        body = body.push(empty_state(
            "No client statements",
            "Client activity will appear here",
        ));
    } else {
        for s in &app.statements {
            body = body.push(table_row(
                row![
                    container(
                        text(s.client_name.clone())
                            .size(13)
                            .style(theme::text_primary)
                    )
                    .width(Fill),
                    container(
                        text(s.invoice_count.to_string())
                            .size(13)
                            .style(theme::text_muted)
                    )
                    .width(110.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.total_invoiced, currency))
                            .size(13)
                            .style(theme::text_primary)
                    )
                    .width(140.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.total_paid, currency))
                            .size(13)
                            .style(theme::text_success)
                    )
                    .width(140.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.outstanding, currency))
                            .size(13)
                            .style(if s.outstanding > Decimal::ZERO {
                                theme::text_warning
                            } else {
                                theme::text_muted
                            })
                    )
                    .width(140.0)
                    .align_x(Right),
                ]
                .spacing(12)
                .align_y(Center),
            ));
        }
    }

    container(
        column![
            row![
                text("Client statements".to_string())
                    .size(15)
                    .style(theme::text_primary),
                hfill(),
                mini_btn("Export CSV", Message::ExportClientStatementsCsv),
            ]
            .align_y(Center),
            vspace(14),
            body,
        ]
        .width(Fill),
    )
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
