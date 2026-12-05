use iced::widget::{column, container, row, text, Space};
use iced::{Center, Element, Fill, Length};
use rust_decimal::Decimal;

use super::theme;
use super::widgets::{hfill, page_header, panel, pill, primary_btn, swatch, vspace};
use crate::app::{App, Message};
use crate::models::InvoiceStatus;
use crate::utils::format_currency;

const CHART_H: f32 = 150.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let currency = app.settings.default_currency.clone();

    let mut invoiced = Decimal::ZERO;
    let mut collected = Decimal::ZERO;
    let mut outstanding = Decimal::ZERO;
    let mut issued_count = 0usize;
    for inv in &app.invoices {
        if inv.status == InvoiceStatus::Void {
            continue;
        }
        collected += inv.amount_paid;
        if inv.status == InvoiceStatus::Draft {
            continue;
        }
        issued_count += 1;
        invoiced += inv.grand_total;
        outstanding += inv.balance_due();
    }
    let expenses: Decimal = app.expenses.iter().map(|e| e.amount).sum();
    let net = invoiced - expenses;

    let header = page_header(
        "Dashboard",
        "a snapshot of your business at a glance",
        vec![primary_btn("new invoice", Message::NewInvoice).into()],
    );

    let kpis = panel(
        "overview",
        row![
            kpi(
                "total invoiced",
                format_currency(invoiced, &currency),
                theme::Badge::Primary,
                &format!("{} issued", issued_count),
            ),
            kpi(
                "collected",
                format_currency(collected, &currency),
                theme::Badge::Success,
                &format!("{} payments", app.payments.len()),
            ),
            kpi(
                "outstanding",
                format_currency(outstanding, &currency),
                theme::Badge::Warning,
                "awaiting payment",
            ),
            kpi(
                "expenses",
                format_currency(expenses, &currency),
                theme::Badge::Danger,
                &format!("{} records", app.expenses.len()),
            ),
        ]
        .spacing(8),
    );

    let net_card = panel(
        "net profit",
        row![
            column![
                text(format_currency(net, &currency))
                    .size(theme::sz(28.0))
                    .font(theme::mono_bold())
                    .style(if net >= Decimal::ZERO {
                        theme::text_success
                    } else {
                        theme::text_danger
                    }),
                text("issued invoices minus expenses")
                    .size(theme::sz(11.0))
                    .style(theme::text_faint),
            ]
            .spacing(2),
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
    );

    let chart = panel("revenue — last 12 months", chart_body(app));

    let bottom = row![
        panel("recent invoices", recent_invoices(app)),
        panel("clients by revenue", top_clients(app, &currency)),
    ]
    .spacing(16);

    super::page(
        column![
            header,
            kpis,
            vspace(16),
            row![
                container(net_card).width(Fill),
                container(chart).width(Fill)
            ]
            .spacing(16)
            .align_y(iced::Alignment::Start),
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
                text(label.to_uppercase())
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                hfill(),
                swatch(badge, 7.0),
            ]
            .align_y(Center),
            vspace(6),
            text(value)
                .size(theme::sz(21.0))
                .font(theme::mono_bold())
                .style(theme::text_primary),
            text(subtitle.to_string())
                .size(theme::sz(10.0))
                .style(theme::text_faint),
        ]
        .spacing(2)
        .width(Fill),
    )
    .padding(12)
    .width(Fill)
    .style(theme::card)
    .into()
}

fn chart_body<'a>(app: &App) -> Element<'a, Message> {
    if app.revenue.is_empty() {
        return super::widgets::empty_state(
            "no revenue data yet",
            "create invoices to see trends here",
        );
    }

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
                .size(theme::sz(10.0))
                .font(theme::MONO)
                .style(theme::text_faint),
        ]
        .align_x(Center)
        .spacing(0);
        bars = bars.push(column_widget);
    }

    let legend = row![
        swatch(theme::Badge::Primary, 8.0),
        text("income")
            .size(theme::sz(11.0))
            .style(theme::text_muted),
        Space::new().width(14),
        swatch(theme::Badge::Warning, 8.0),
        text("expenses")
            .size(theme::sz(11.0))
            .style(theme::text_muted),
    ]
    .align_y(Center);

    column![
        row![hfill(), legend].align_y(Center),
        vspace(18),
        container(bars)
            .height(Length::Fixed(CHART_H + 34.0))
            .align_y(iced::Bottom)
            .width(Fill),
    ]
    .width(Fill)
    .into()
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

fn recent_invoices<'a>(app: &App) -> Element<'a, Message> {
    let mut list = column![].spacing(6);
    if app.invoices.is_empty() {
        list = list.push(
            text("no invoices yet")
                .size(theme::sz(12.0))
                .style(theme::text_faint),
        );
    } else {
        for inv in app.invoices.iter().take(5) {
            list = list.push(
                container(
                    row![
                        column![
                            text(inv.invoice_number.clone())
                                .size(theme::sz(12.0))
                                .font(theme::MONO)
                                .style(theme::text_primary),
                            text(inv.client_name.clone())
                                .size(theme::sz(11.0))
                                .style(theme::text_faint),
                        ]
                        .spacing(2)
                        .width(Fill),
                        text(format_currency(inv.grand_total, &inv.currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(theme::text_primary),
                        pill(inv.status.as_str(), theme::status_badge(inv.status)),
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .style(theme::card)
                .padding([8, 10])
                .width(Fill),
            );
        }
    }

    list.width(Fill).into()
}

fn top_clients<'a>(app: &App, currency: &str) -> Element<'a, Message> {
    let mut rows: Vec<_> = app.statements.iter().collect();
    rows.sort_by_key(|s| std::cmp::Reverse(s.total_invoiced));

    let mut list = column![].spacing(6);
    if rows.is_empty() {
        list = list.push(
            text("no client activity yet")
                .size(theme::sz(12.0))
                .style(theme::text_faint),
        );
    } else {
        for s in rows.into_iter().take(5) {
            list = list.push(
                container(
                    row![
                        column![
                            text(s.client_name.clone())
                                .size(theme::sz(12.0))
                                .style(theme::text_primary),
                            text(format!("{} invoices", s.invoice_count))
                                .size(theme::sz(11.0))
                                .style(theme::text_faint),
                        ]
                        .spacing(2)
                        .width(Fill),
                        text(format_currency(s.outstanding, currency))
                            .size(theme::sz(12.0))
                            .font(theme::MONO)
                            .style(if s.outstanding > Decimal::ZERO {
                                theme::text_warning
                            } else {
                                theme::text_muted
                            }),
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .style(theme::card)
                .padding([8, 10])
                .width(Fill),
            );
        }
    }

    list.width(Fill).into()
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
