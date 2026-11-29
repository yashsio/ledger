use iced::widget::{column, container, row, text, Space};
use iced::{Center, Element, Fill, Length};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{card, empty_state, hfill, page_header, pill, primary_btn, swatch, vspace};
use crate::app::{App, Message};
use crate::models::InvoiceStatus;
use crate::utils::format_currency;

const CHART_H: f32 = 150.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let mut invoiced = Decimal::ZERO;
    let mut collected = Decimal::ZERO;
    let mut outstanding = Decimal::ZERO;
    for inv in &app.invoices {
        if inv.status == InvoiceStatus::Void {
            continue;
        }
        invoiced += inv.grand_total;
        collected += inv.amount_paid;
        outstanding += inv.balance_due();
    }
    let expenses: Decimal = app.expenses.iter().map(|e| e.amount).sum();
    let net = collected - expenses;

    let header = page_header(
        "Dashboard",
        "A snapshot of your business at a glance",
        vec![primary_btn("New invoice", Message::NewInvoice).into()],
    );

    let kpis = row![
        kpi(
            "Total invoiced",
            format_currency(invoiced, &currency),
            theme::Badge::Primary,
            &format!("{} invoices", app.invoices.len()),
        ),
        kpi(
            "Collected",
            format_currency(collected, &currency),
            theme::Badge::Success,
            &format!("{} payments", app.payments.len()),
        ),
        kpi(
            "Outstanding",
            format_currency(outstanding, &currency),
            theme::Badge::Warning,
            "awaiting payment",
        ),
        kpi(
            "Expenses",
            format_currency(expenses, &currency),
            theme::Badge::Danger,
            &format!("{} records", app.expenses.len()),
        ),
    ]
    .spacing(16)
    .width(Fill);

    let net_card = card(
        row![
            column![
                text("Net profit".to_string())
                    .size(12)
                    .style(theme::text_muted),
                text(format_currency(net, &currency))
                    .size(26)
                    .style(if net >= Decimal::ZERO {
                        theme::text_success
                    } else {
                        theme::text_danger
                    }),
                text("collected minus expenses".to_string())
                    .size(12)
                    .style(theme::text_muted),
            ]
            .spacing(4),
            hfill(),
            swatch(
                if net >= Decimal::ZERO {
                    theme::Badge::Success
                } else {
                    theme::Badge::Danger
                },
                10.0,
            ),
        ]
        .align_y(Center),
    )
    .width(Fill);

    let chart = chart_card(app, &currency);

    let bottom = row![
        container(recent_invoices(app, &currency)).width(Fill),
        container(top_clients(app, &currency)).width(Fill),
    ]
    .spacing(16);

    super::page(
        column![
            header,
            vspace(22),
            kpis,
            vspace(16),
            net_card,
            vspace(16),
            chart,
            vspace(16),
            bottom,
            vspace(20),
        ]
        .width(Fill),
    )
}

fn kpi<'a>(
    label: &str,
    value: String,
    badge: theme::Badge,
    subtitle: &str,
) -> Element<'a, Message> {
    container(
        column![
            row![
                swatch(badge, 9.0),
                vspace(0.0),
                text(label.to_string()).size(12).style(theme::text_muted)
            ]
            .spacing(8)
            .align_y(Center),
            vspace(4),
            text(value).size(23).style(theme::text_primary),
            text(subtitle.to_string()).size(12).style(theme::text_muted),
        ]
        .spacing(6)
        .width(Fill),
    )
    .padding(18)
    .width(Fill)
    .style(theme::card)
    .into()
}

fn chart_card<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let body: Element<'_, Message> = if app.revenue.is_empty() {
        empty_state("No revenue data yet", "Create invoices to see trends here")
    } else {
        let max = app
            .revenue
            .iter()
            .map(|r| r.income.max(r.expenses))
            .max()
            .unwrap_or(Decimal::ZERO);
        let max = if max <= Decimal::ZERO {
            Decimal::ONE
        } else {
            max
        };

        let mut bars = row![].spacing(18).align_y(iced::Bottom);
        for point in &app.revenue {
            let ih = ratio(point.income, max);
            let eh = ratio(point.expenses, max);
            let column_widget = column![
                row![
                    bar(16.0, ih, theme::Badge::Primary),
                    bar(16.0, eh, theme::Badge::Warning),
                ]
                .spacing(4)
                .align_y(iced::Bottom),
                vspace(8),
                text(month_label(&point.period))
                    .size(11)
                    .style(theme::text_muted),
            ]
            .align_x(Center)
            .spacing(0);
            bars = bars.push(column_widget);
        }

        let legend = row![
            swatch(theme::Badge::Primary, 9.0),
            text("Income".to_string()).size(12).style(theme::text_muted),
            Space::new().width(14),
            swatch(theme::Badge::Warning, 9.0),
            text("Expenses".to_string())
                .size(12)
                .style(theme::text_muted),
        ]
        .align_y(Center);

        container(
            column![
                row![
                    text("Revenue — last 12 months".to_string())
                        .size(15)
                        .style(theme::text_primary),
                    hfill(),
                    legend,
                ]
                .align_y(Center),
                vspace(18),
                container(bars)
                    .height(Length::Fixed(CHART_H + 34.0))
                    .align_y(iced::Bottom)
                    .width(Fill),
            ]
            .width(Fill),
        )
        .into()
    };

    let _ = currency;
    card(body).width(Fill).into()
}

fn bar(size: f32, ratio: f32, badge: theme::Badge) -> Element<'static, Message> {
    let height = (ratio * CHART_H).max(3.0);
    container(Space::new().width(size).height(height))
        .style(move |t| theme::swatch(t, badge))
        .into()
}

fn ratio(value: Decimal, max: Decimal) -> f32 {
    if max <= Decimal::ZERO {
        return 0.0;
    }
    let v = value.to_string().parse::<f32>().unwrap_or(0.0);
    let m = max.to_string().parse::<f32>().unwrap_or(1.0);
    (v / m).clamp(0.0, 1.0)
}

fn recent_invoices<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut list = column![].spacing(10);
    if app.invoices.is_empty() {
        list = list.push(text("No invoices yet").size(13).style(theme::text_muted));
    } else {
        for inv in app.invoices.iter().take(5) {
            list = list.push(
                row![
                    column![
                        text(inv.invoice_number.clone())
                            .size(14)
                            .style(theme::text_primary),
                        text(inv.client_name.clone())
                            .size(12)
                            .style(theme::text_muted),
                    ]
                    .spacing(2)
                    .width(Fill),
                    text(format_currency(inv.grand_total, &inv.currency))
                        .size(14)
                        .style(theme::text_primary),
                    pill(inv.status.as_str(), theme::status_badge(inv.status)),
                ]
                .spacing(10)
                .align_y(Center),
            );
        }
    }
    let _ = currency;

    card(
        column![
            text("Recent invoices".to_string())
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

fn top_clients<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut rows: Vec<_> = app.statements.iter().collect();
    rows.sort_by_key(|s| std::cmp::Reverse(s.total_invoiced));

    let mut list = column![].spacing(10);
    if rows.is_empty() {
        list = list.push(
            text("No client activity yet")
                .size(13)
                .style(theme::text_muted),
        );
    } else {
        for s in rows.into_iter().take(5) {
            list = list.push(
                row![
                    column![
                        text(s.client_name.clone())
                            .size(14)
                            .style(theme::text_primary),
                        text(format!("{} invoices", s.invoice_count))
                            .size(12)
                            .style(theme::text_muted),
                    ]
                    .spacing(2)
                    .width(Fill),
                    text(format_currency(s.outstanding, currency))
                        .size(14)
                        .style(if s.outstanding > Decimal::ZERO {
                            theme::text_warning
                        } else {
                            theme::text_muted
                        }),
                ]
                .spacing(10)
                .align_y(Center),
            );
        }
    }

    card(
        column![
            text("Clients by revenue".to_string())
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

fn month_label(period: &str) -> String {
    let m = period
        .get(5..7)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    const NAMES: [&str; 13] = [
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    NAMES.get(m).copied().unwrap_or("").to_string()
}
