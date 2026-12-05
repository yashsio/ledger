use iced::widget::{button, column, container, row, text, text_input};
use iced::{Center, Element, Fill, Right};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{
    empty_state, hfill, mini_btn, page_header, panel, table_header, table_row, vspace,
};
use crate::app::{App, Message, RangePreset};
use crate::utils::format_currency;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let header = page_header(
        "Reports",
        "financial performance and outstanding balances",
        vec![
            mini_btn("export p&l", Message::ExportProfitLossCsv).into(),
            mini_btn("export outstanding", Message::ExportOutstandingCsv).into(),
        ],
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
    .spacing(6);

    let start = text_input("YYYY-MM-DD", &app.range_start)
        .on_input(Message::SetReportStart)
        .padding([8, 12])
        .size(theme::sz(12.0))
        .width(150)
        .style(theme::text_input);
    let end = text_input("YYYY-MM-DD", &app.range_end)
        .on_input(Message::SetReportEnd)
        .padding([8, 12])
        .size(theme::sz(12.0))
        .width(150)
        .style(theme::text_input);

    let controls = panel(
        "range",
        column![
            presets,
            vspace(10),
            row![
                text("from")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                start,
                text("to")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                end,
                hfill(),
            ]
            .spacing(10)
            .align_y(Center),
        ]
        .width(Fill),
    );

    super::page(
        column![
            header,
            controls,
            vspace(16),
            profit_loss_card(app, &currency),
            vspace(16),
            row![
                container(breakdown_card(app, &currency)).width(Fill),
                container(outstanding_card(app, &currency)).width(Fill),
            ]
            .spacing(16),
            vspace(16),
            statements_card(app, &currency),
            vspace(20),
        ]
        .width(Fill),
    )
}

fn preset_button<'a>(app: &App, preset: RangePreset) -> Element<'a, Message> {
    let selected = app.range == preset;
    button(
        text(preset.label().to_lowercase())
            .size(theme::sz(12.0))
            .font(theme::MONO),
    )
    .on_press(Message::SetRange(preset))
    .padding([7, 12])
    .style(move |t, status| theme::segment_button(t, status, selected))
    .into()
}

fn profit_loss_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let Some(pl) = app.profit_loss.as_ref() else {
        return panel(
            "profit & loss",
            empty_state("no data", "adjust the date range"),
        )
        .into();
    };

    let cell = |label: &str, value: String, badge: theme::Badge| {
        container(
            column![
                text(label.to_uppercase())
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                text(value)
                    .size(theme::sz(24.0))
                    .font(theme::mono_bold())
                    .style(move |t| theme::text_badge(t, badge)),
            ]
            .spacing(6),
        )
        .style(theme::card)
        .padding([12, 14])
        .width(Fill)
    };

    panel(
        "profit & loss",
        row![
            cell(
                "income",
                format_currency(pl.total_income, currency),
                theme::Badge::Primary
            ),
            cell(
                "expenses",
                format_currency(pl.total_expenses, currency),
                theme::Badge::Danger
            ),
            cell(
                "net profit",
                format_currency(pl.net_profit, currency),
                if pl.net_profit >= Decimal::ZERO {
                    theme::Badge::Success
                } else {
                    theme::Badge::Danger
                }
            ),
        ]
        .spacing(8),
    )
    .width(Fill)
    .into()
}

fn breakdown_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut list = column![].spacing(6);
    match app.profit_loss.as_ref() {
        Some(pl) if !pl.expenses_by_category.is_empty() => {
            for (category, amount) in pl.expenses_by_category.iter().take(8) {
                list = list.push(
                    container(
                        row![
                            text(category.clone())
                                .size(theme::sz(12.0))
                                .style(theme::text_primary)
                                .width(Fill),
                            text(format_currency(*amount, currency))
                                .size(theme::sz(12.0))
                                .font(theme::MONO)
                                .style(theme::text_danger),
                        ]
                        .align_y(Center),
                    )
                    .style(theme::card)
                    .padding([7, 10])
                    .width(Fill),
                );
            }
        }
        _ => {
            list = list.push(
                text("no expenses in range")
                    .size(theme::sz(12.0))
                    .style(theme::text_faint),
            );
        }
    }

    panel("expenses by category", list.width(Fill))
        .width(Fill)
        .into()
}

fn outstanding_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut list = column![].spacing(6);
    if app.outstanding.is_empty() {
        list = list.push(
            text("nothing outstanding")
                .size(theme::sz(12.0))
                .style(theme::text_faint),
        );
    } else {
        list = list.push(table_header(
            row![
                th("invoice", 100.0),
                th("client", Fill),
                th_right("balance", 110.0),
            ]
            .spacing(10),
        ));
        for o in app.outstanding.iter().take(8) {
            list = list.push(table_row(
                row![
                    container(
                        text(o.invoice_number.clone())
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(theme::text_accent)
                    )
                    .width(100.0),
                    container(
                        text(o.client_name.clone())
                            .size(theme::sz(12.0))
                            .style(theme::text_primary)
                    )
                    .width(Fill),
                    container(
                        text(format_currency(o.balance_due, currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(theme::text_warning)
                    )
                    .width(110.0)
                    .align_x(Right),
                ]
                .spacing(10)
                .align_y(Center),
            ));
        }
    }

    panel("outstanding invoices", list.width(Fill))
        .width(Fill)
        .into()
}

fn statements_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut body = column![table_header(
        row![
            th("client", Fill),
            th_right("invoices", 110.0),
            th_right("invoiced", 140.0),
            th_right("paid", 140.0),
            th_right("outstanding", 140.0),
        ]
        .spacing(12),
    ),]
    .spacing(6);

    if app.statements.is_empty() {
        body = body.push(empty_state(
            "no client statements",
            "client activity will appear here",
        ));
    } else {
        for s in &app.statements {
            body = body.push(table_row(
                row![
                    container(
                        text(s.client_name.clone())
                            .size(theme::sz(12.0))
                            .style(theme::text_primary)
                    )
                    .width(Fill),
                    container(
                        text(s.invoice_count.to_string())
                            .size(theme::sz(12.0))
                            .style(theme::text_muted)
                    )
                    .width(110.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.total_invoiced, currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(theme::text_primary)
                    )
                    .width(140.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.total_paid, currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(theme::text_success)
                    )
                    .width(140.0)
                    .align_x(Right),
                    container(
                        text(format_currency(s.outstanding, currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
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

    panel(
        "client statements",
        column![
            body,
            vspace(10),
            row![
                hfill(),
                mini_btn("export csv", Message::ExportClientStatementsCsv)
            ],
        ]
        .width(Fill),
    )
    .width(Fill)
    .into()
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
