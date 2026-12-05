use iced::widget::{
    button, column, container, opaque, pick_list, row, scrollable, text, text_input, toggler, Space,
};
use iced::{Center, Element, Fill, Length};

use super::theme;
use super::widgets::{hfill, primary_btn, soft_btn};
use crate::app::{
    currency_choices, expense_categories, payment_methods, App, ClientField, ExpenseField,
    InvoiceField, ItemField, LineField, Message, Modal, NameChoice, PaymentField,
};
use crate::models::{DiscountType, InvoiceStatus};

fn tf<'a>(
    placeholder: &str,
    value: &str,
    on_input: impl Fn(String) -> Message + 'a,
) -> iced::widget::TextInput<'a, Message> {
    text_input(placeholder, value)
        .on_input(on_input)
        .padding([10, 12])
        .size(theme::sz(13.0))
        .width(Fill)
        .style(theme::text_input)
}

fn pick<'a, T>(
    options: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'a,
) -> iced::widget::PickList<'a, T, Vec<T>, T, Message>
where
    T: ToString + PartialEq + Clone + 'a,
{
    pick_list(options, selected, on_select)
        .padding([10, 12])
        .text_size(theme::sz(13.0))
        .width(Fill)
        .style(theme::pick_list)
        .menu_style(theme::pick_menu)
}

fn overlay<'a>(
    content: Element<'a, Message>,
    width: Length,
    height: Length,
) -> Element<'a, Message> {
    let card = container(content)
        .width(width)
        .height(height)
        .padding(22)
        .style(theme::panel);
    let layer = container(card)
        .width(Fill)
        .height(Fill)
        .padding(20)
        .align_x(Center)
        .align_y(Center)
        .style(theme::backdrop);
    opaque(layer)
}

fn header<'a>(title: &str) -> Element<'a, Message> {
    row![
        text(title.to_uppercase())
            .size(theme::sz(17.0))
            .font(theme::mono_bold())
            .style(theme::text_primary),
        hfill(),
        button(text("✕").size(theme::sz(13.0)).style(theme::text_muted))
            .on_press(Message::CloseModal)
            .padding([4, 9])
            .style(theme::ghost_button),
    ]
    .align_y(Center)
    .into()
}

fn field<'a>(name: &str, control: Element<'a, Message>) -> Element<'a, Message> {
    column![
        text(name.to_string())
            .size(theme::sz(11.0))
            .font(theme::MONO)
            .style(theme::text_muted),
        control,
    ]
    .spacing(6)
    .width(Fill)
    .into()
}

pub fn view(app: &App) -> Option<Element<'_, Message>> {
    match &app.modal {
        Modal::None => None,
        Modal::Client => Some(client_modal(app)),
        Modal::Item => Some(item_modal(app)),
        Modal::Expense => Some(expense_modal(app)),
        Modal::Invoice => Some(invoice_modal(app)),
        Modal::Payments => Some(payments_modal(app)),
        Modal::Confirm { title, message, .. } => Some(confirm_modal(title, message)),
        Modal::ConfirmRestore { path } => Some(restore_modal(path)),
        Modal::RecoveryKey { key } => Some(recovery_modal(key)),
    }
}

// ---------------------------------------------------------------------------
// Client
// ---------------------------------------------------------------------------

fn client_modal(app: &App) -> Element<'_, Message> {
    let f = &app.client_form;
    let editing = f.id.is_some();
    let body = column![
        field(
            "Name",
            tf("Acme Corp", &f.name, |v| Message::ClientField(
                ClientField::Name,
                v
            ))
            .into()
        ),
        row![
            field(
                "Email",
                tf("billing@acme.com", &f.email, |v| Message::ClientField(
                    ClientField::Email,
                    v
                ))
                .into()
            ),
            field(
                "Phone",
                tf("+1 555 0100", &f.phone, |v| Message::ClientField(
                    ClientField::Phone,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
        field(
            "Address",
            tf("123 Main St", &f.address, |v| Message::ClientField(
                ClientField::Address,
                v
            ))
            .into()
        ),
        field(
            "Tax / VAT ID",
            tf("Optional", &f.tax_id, |v| Message::ClientField(
                ClientField::TaxId,
                v
            ))
            .into()
        ),
        field(
            "Notes",
            tf("", &f.notes, |v| Message::ClientField(
                ClientField::Notes,
                v
            ))
            .into()
        ),
    ]
    .spacing(14)
    .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        primary_btn(
            if editing {
                "Save changes"
            } else {
                "Add client"
            },
            Message::SaveClient
        ),
    ]
    .spacing(10);

    overlay(
        column![
            header(if editing { "Edit client" } else { "New client" }),
            Space::new().height(16),
            body,
            Space::new().height(22),
            footer
        ]
        .into(),
        Length::Fixed(520.0),
        Length::Shrink,
    )
}

// ---------------------------------------------------------------------------
// Item
// ---------------------------------------------------------------------------

fn item_modal(app: &App) -> Element<'_, Message> {
    let f = &app.item_form;
    let editing = f.id.is_some();
    let body = column![
        field(
            "Name",
            tf("Consulting hour", &f.name, |v| Message::ItemField(
                ItemField::Name,
                v
            ))
            .into()
        ),
        field(
            "Description",
            tf("", &f.description, |v| Message::ItemField(
                ItemField::Description,
                v
            ))
            .into()
        ),
        row![
            field(
                "Unit price",
                tf("0.00", &f.unit_price, |v| Message::ItemField(
                    ItemField::UnitPrice,
                    v
                ))
                .into()
            ),
            field(
                "Tax rate %",
                tf("0", &f.tax_rate, |v| Message::ItemField(
                    ItemField::TaxRate,
                    v
                ))
                .into()
            ),
            field(
                "Unit",
                tf("hour", &f.unit, |v| Message::ItemField(ItemField::Unit, v)).into()
            ),
        ]
        .spacing(14),
        row![
            column![
                text("ACTIVE")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                toggler(f.is_active)
                    .on_toggle(Message::ItemActive)
                    .size(theme::sz(20.0))
                    .style(theme::toggler_style),
            ]
            .spacing(6),
            hfill(),
        ],
    ]
    .spacing(14)
    .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        primary_btn(
            if editing { "Save changes" } else { "Add item" },
            Message::SaveItem
        ),
    ]
    .spacing(10);

    overlay(
        column![
            header(if editing { "Edit item" } else { "New item" }),
            Space::new().height(16),
            body,
            Space::new().height(22),
            footer
        ]
        .into(),
        Length::Fixed(560.0),
        Length::Shrink,
    )
}

// ---------------------------------------------------------------------------
// Expense
// ---------------------------------------------------------------------------

fn expense_modal(app: &App) -> Element<'_, Message> {
    let f = &app.expense_form;
    let editing = f.id.is_some();
    let body = column![
        row![
            field(
                "Date (YYYY-MM-DD)",
                tf("2026-01-01", &f.date, |v| Message::ExpenseField(
                    ExpenseField::Date,
                    v
                ))
                .into()
            ),
            field(
                "Category",
                pick(
                    expense_categories(),
                    Some(f.category.clone()),
                    Message::SetExpenseCategory,
                )
                .into(),
            ),
        ]
        .spacing(14),
        field(
            "Description",
            tf("Cloud hosting", &f.description, |v| Message::ExpenseField(
                ExpenseField::Description,
                v
            ))
            .into()
        ),
        row![
            field(
                "Vendor",
                tf("", &f.vendor, |v| Message::ExpenseField(
                    ExpenseField::Vendor,
                    v
                ))
                .into()
            ),
            field(
                "Amount",
                tf("0.00", &f.amount, |v| Message::ExpenseField(
                    ExpenseField::Amount,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
        row![
            field(
                "Reference",
                tf("", &f.reference, |v| Message::ExpenseField(
                    ExpenseField::Reference,
                    v
                ))
                .into()
            ),
            field(
                "Notes",
                tf("", &f.notes, |v| Message::ExpenseField(
                    ExpenseField::Notes,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
    ]
    .spacing(14)
    .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        primary_btn(
            if editing {
                "Save changes"
            } else {
                "Add expense"
            },
            Message::SaveExpense
        ),
    ]
    .spacing(10);

    overlay(
        column![
            header(if editing {
                "Edit expense"
            } else {
                "New expense"
            }),
            Space::new().height(16),
            body,
            Space::new().height(22),
            footer
        ]
        .into(),
        Length::Fixed(620.0),
        Length::Shrink,
    )
}

// ---------------------------------------------------------------------------
// Invoice editor
// ---------------------------------------------------------------------------

fn invoice_modal(app: &App) -> Element<'_, Message> {
    let e = &app.editor;
    let editing = e.id.is_some();
    let preview = e.to_invoice();
    let currency = &preview.currency;

    let client_choices: Vec<NameChoice> = app
        .clients
        .iter()
        .filter_map(|c| c.id.map(|id| NameChoice(id, c.name.clone())))
        .collect();
    let selected_client = app
        .editor
        .client_id
        .and_then(|id| client_choices.iter().find(|c| c.0 == id).cloned());

    let top = column![
        row![
            field(
                "Invoice #",
                tf("INV-001", &e.number, |v| Message::InvoiceField(
                    InvoiceField::Number,
                    v
                ))
                .into()
            ),
            field(
                "Client",
                pick(client_choices, selected_client, |c| {
                    Message::SetInvoiceClient(Some(c.0))
                },)
                .into(),
            ),
            field(
                "Status",
                pick(
                    InvoiceStatus::all().to_vec(),
                    Some(e.status),
                    Message::SetInvoiceStatus,
                )
                .into(),
            ),
        ]
        .spacing(14),
        field(
            "Client name",
            tf("", &e.client_name, |v| Message::InvoiceField(
                InvoiceField::ClientName,
                v
            ))
            .into()
        ),
        field(
            "Client address",
            tf("", &e.client_address, |v| Message::InvoiceField(
                InvoiceField::ClientAddress,
                v
            ))
            .into()
        ),
        row![
            field(
                "Reference / PO",
                tf("Optional", &e.reference, |v| Message::InvoiceField(
                    InvoiceField::Reference,
                    v
                ))
                .into()
            ),
            field(
                "Client tax / VAT ID",
                tf("Optional", &e.client_tax_id, |v| Message::InvoiceField(
                    InvoiceField::ClientTaxId,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
        row![
            field(
                "Invoice date",
                tf("2026-01-01", &e.invoice_date, |v| Message::InvoiceField(
                    InvoiceField::InvoiceDate,
                    v
                ))
                .into()
            ),
            field(
                "Due date",
                tf("2026-01-15", &e.due_date, |v| Message::InvoiceField(
                    InvoiceField::DueDate,
                    v
                ))
                .into()
            ),
            field(
                "Currency",
                pick(
                    currency_choices(),
                    Some(e.currency.clone()),
                    Message::SetInvoiceCurrency
                )
                .into(),
            ),
        ]
        .spacing(14),
    ]
    .spacing(14)
    .width(Fill);

    let lines = invoice_lines(app);

    let totals = column![
        total_row("Subtotal", format!("{}{}", currency, fmt(preview.subtotal))),
        total_row(
            "Discount",
            format!("-{}{}", currency, fmt(preview.discount_amount))
        ),
        total_row(
            &format!("{} ({}%)", preview.tax_name, fmt(preview.tax_rate)),
            format!("{}{}", currency, fmt(preview.tax_amount)),
        ),
        Space::new().height(6),
        iced::widget::rule::horizontal(1.0),
        Space::new().height(6),
        total_row_bold("Total", format!("{}{}", currency, fmt(preview.grand_total))),
        total_row("Paid", format!("-{}{}", currency, fmt(preview.amount_paid)),),
        total_row_accent(
            "Balance due",
            format!("{}{}", currency, fmt(preview.balance_due())),
        ),
    ]
    .spacing(7)
    .width(Fill);

    let settings_row = row![
        field(
            "Tax name",
            tf("Tax", &e.tax_name, |v| Message::InvoiceField(
                InvoiceField::TaxName,
                v
            ))
            .into()
        ),
        field(
            "Tax rate %",
            tf("0", &e.tax_rate, |v| Message::InvoiceField(
                InvoiceField::TaxRate,
                v
            ))
            .into()
        ),
        field(
            "Discount",
            pick(
                DiscountType::all().to_vec(),
                Some(e.discount_type),
                Message::SetInvoiceDiscountType,
            )
            .into(),
        ),
        field(
            "Discount value",
            tf("0", &e.discount_rate, |v| Message::InvoiceField(
                InvoiceField::DiscountRate,
                v
            ))
            .into()
        ),
    ]
    .spacing(14);

    let bottom = row![
        column![
            field(
                "Notes / terms",
                tf("", &e.notes, |v| Message::InvoiceField(
                    InvoiceField::Notes,
                    v
                ))
                .into()
            ),
            Space::new().height(14),
            settings_row,
        ]
        .width(Fill),
        container(totals).width(Length::Fixed(320.0)),
    ]
    .spacing(24);

    let body = column![
        top,
        Space::new().height(20),
        lines,
        Space::new().height(20),
        bottom
    ]
    .spacing(0)
    .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        primary_btn(
            if editing {
                "Save invoice"
            } else {
                "Create invoice"
            },
            Message::SaveInvoice
        ),
    ]
    .spacing(10);

    overlay(
        column![
            header(if editing {
                "Edit invoice"
            } else {
                "New invoice"
            }),
            Space::new().height(16),
            scrollable(body).height(Fill).style(theme::scrollable),
            Space::new().height(16),
            footer,
        ]
        .height(Fill)
        .into(),
        Length::Fixed(940.0),
        Length::Fill,
    )
}

fn invoice_lines(app: &App) -> Element<'_, Message> {
    let e = &app.editor;
    let mut rows = column![
        row![
            iced::widget::container(
                text("DESCRIPTION")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint)
            )
            .width(Fill),
            iced::widget::container(
                text("QTY")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint)
            )
            .width(70),
            iced::widget::container(
                text("RATE")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint)
            )
            .width(100),
            iced::widget::container(
                text("TOTAL")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint)
            )
            .width(110),
            iced::widget::container(text("").size(theme::sz(10.0))).width(40),
        ]
        .spacing(10),
        Space::new().height(6),
    ]
    .spacing(8);

    for (idx, line) in e.lines.iter().enumerate() {
        let total = crate::app::parse_dec(&line.qty) * crate::app::parse_dec(&line.rate);
        let row_widget = row![
            iced::widget::container(
                text_input("Description", &line.description)
                    .on_input(move |v| Message::LineField(idx, LineField::Description, v))
                    .padding([8, 10])
                    .size(theme::sz(12.0))
                    .style(theme::text_input)
            )
            .width(Fill),
            iced::widget::container(
                text_input("0", &line.qty)
                    .on_input(move |v| Message::LineField(idx, LineField::Qty, v))
                    .padding([8, 10])
                    .size(theme::sz(12.0))
                    .style(theme::text_input)
            )
            .width(70),
            iced::widget::container(
                text_input("0.00", &line.rate)
                    .on_input(move |v| Message::LineField(idx, LineField::Rate, v))
                    .padding([8, 10])
                    .size(theme::sz(12.0))
                    .style(theme::text_input)
            )
            .width(100),
            iced::widget::container(
                text(fmt(total))
                    .size(theme::sz(12.0))
                    .font(theme::MONO)
                    .style(theme::text_primary)
            )
            .width(110),
            iced::widget::container(
                button(text("✕").size(theme::sz(12.0)).style(theme::text_danger))
                    .on_press(Message::RemoveLine(idx))
                    .padding([8, 10])
                    .style(theme::danger_soft_button)
            )
            .width(40),
        ]
        .spacing(10)
        .align_y(Center);
        rows = rows.push(row_widget);
    }

    let active = app.active_items();
    let item_choices: Vec<NameChoice> = active
        .iter()
        .filter_map(|i| i.id.map(|id| NameChoice(id, i.name.clone())))
        .collect();

    let add_row = row![
        iced::widget::container(
            text_input("New line description", &e.new_line.description)
                .on_input(|v| Message::NewLineField(LineField::Description, v))
                .padding([8, 10])
                .size(theme::sz(12.0))
                .style(theme::text_input)
        )
        .width(Fill),
        iced::widget::container(
            text_input("0", &e.new_line.qty)
                .on_input(|v| Message::NewLineField(LineField::Qty, v))
                .padding([8, 10])
                .size(theme::sz(12.0))
                .style(theme::text_input)
        )
        .width(70),
        iced::widget::container(
            text_input("0.00", &e.new_line.rate)
                .on_input(|v| Message::NewLineField(LineField::Rate, v))
                .padding([8, 10])
                .size(theme::sz(12.0))
                .style(theme::text_input)
        )
        .width(100),
        soft_btn("Add", Message::AddLine),
        pick(item_choices, None::<NameChoice>, |c| {
            Message::AddCatalogLine(c.0)
        }),
    ]
    .spacing(10)
    .align_y(Center);

    container(
        column![
            text("line items")
                .size(theme::sz(11.0))
                .font(theme::mono_bold())
                .style(theme::text_accent),
            Space::new().height(10),
            rows,
            Space::new().height(12),
            add_row,
        ]
        .width(Fill),
    )
    .padding(16)
    .style(theme::flat_card)
    .into()
}

fn total_row(label: &str, value: String) -> Element<'static, Message> {
    row![
        text(label.to_string())
            .size(theme::sz(12.0))
            .style(theme::text_faint),
        hfill(),
        text(value)
            .size(theme::sz(12.0))
            .font(theme::MONO)
            .style(theme::text_primary),
    ]
    .into()
}

fn total_row_bold(label: &str, value: String) -> Element<'static, Message> {
    row![
        text(label.to_string())
            .size(theme::sz(14.0))
            .font(theme::mono_bold())
            .style(theme::text_primary),
        hfill(),
        text(value)
            .size(theme::sz(14.0))
            .font(theme::mono_bold())
            .style(theme::text_primary),
    ]
    .into()
}

fn total_row_accent(label: &str, value: String) -> Element<'static, Message> {
    row![
        text(label.to_string())
            .size(theme::sz(14.0))
            .font(theme::mono_bold())
            .style(theme::text_accent),
        hfill(),
        text(value)
            .size(theme::sz(14.0))
            .font(theme::mono_bold())
            .style(theme::text_accent),
    ]
    .into()
}

fn fmt(value: rust_decimal::Decimal) -> String {
    crate::utils::format_currency(value, "")
}

// ---------------------------------------------------------------------------
// Payments
// ---------------------------------------------------------------------------

fn payments_modal(app: &App) -> Element<'_, Message> {
    let invoice_id = app.payment_invoice.unwrap_or_default();
    let invoice_number = app.invoice_number_for(invoice_id);
    let invoice = app.invoices.iter().find(|i| i.id == Some(invoice_id));

    let currency = invoice.map(|i| i.currency.clone()).unwrap_or_default();
    let balance = invoice.map(|i| i.balance_due()).unwrap_or_default();
    let total = invoice.map(|i| i.grand_total).unwrap_or_default();
    let paid = invoice.map(|i| i.amount_paid).unwrap_or_default();

    let mut history = column![].spacing(8);
    if app.modal_payments.is_empty() {
        history = history.push(
            text("No payments recorded yet.")
                .size(theme::sz(13.0))
                .style(theme::text_muted),
        );
    } else {
        for p in &app.modal_payments {
            let id = p.id.unwrap_or_default();
            history = history.push(
                row![
                    text(p.date.to_string())
                        .size(theme::sz(13.0))
                        .style(theme::text_muted)
                        .width(120),
                    text(p.method.clone())
                        .size(theme::sz(13.0))
                        .style(theme::text_primary)
                        .width(150),
                    text(p.reference.clone())
                        .size(theme::sz(13.0))
                        .style(theme::text_muted)
                        .width(Fill),
                    text(format!("{}{}", currency, fmt(p.amount)))
                        .size(theme::sz(13.0))
                        .style(theme::text_success)
                        .width(120),
                    super::widgets::mini_btn("edit", Message::EditPayment(id)),
                    button(text("✕").size(theme::sz(12.0)).style(theme::text_danger))
                        .on_press(Message::AskDeletePayment(id))
                        .padding([6, 9])
                        .style(theme::danger_soft_button),
                ]
                .spacing(10)
                .align_y(Center),
            );
        }
    }

    let summary = row![
        container(
            column![
                text("TOTAL")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                text(format!("{}{}", currency, fmt(total)))
                    .size(theme::sz(16.0))
                    .font(theme::mono_bold())
                    .style(theme::text_primary),
            ]
            .spacing(2)
        )
        .style(theme::card)
        .padding([10, 12])
        .width(Fill),
        container(
            column![
                text("PAID")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                text(format!("{}{}", currency, fmt(paid)))
                    .size(theme::sz(16.0))
                    .font(theme::mono_bold())
                    .style(theme::text_success),
            ]
            .spacing(2)
        )
        .style(theme::card)
        .padding([10, 12])
        .width(Fill),
        container(
            column![
                text("BALANCE DUE")
                    .size(theme::sz(10.0))
                    .font(theme::MONO)
                    .style(theme::text_faint),
                text(format!("{}{}", currency, fmt(balance)))
                    .size(theme::sz(16.0))
                    .font(theme::mono_bold())
                    .style(theme::text_accent),
            ]
            .spacing(2)
        )
        .style(theme::card)
        .padding([10, 12])
        .width(Fill),
    ]
    .spacing(8);

    let f = &app.payment_form;
    let form = column![
        row![
            field(
                "Date",
                tf("2026-01-01", &f.date, |v| Message::PaymentField(
                    PaymentField::Date,
                    v
                ))
                .into()
            ),
            field(
                "Method",
                pick(
                    payment_methods(),
                    Some(f.method.clone()),
                    Message::SetPaymentMethod
                )
                .into(),
            ),
            field(
                "Amount",
                tf("0.00", &f.amount, |v| Message::PaymentField(
                    PaymentField::Amount,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
        row![
            field(
                "Reference",
                tf("", &f.reference, |v| Message::PaymentField(
                    PaymentField::Reference,
                    v
                ))
                .into()
            ),
            field(
                "Notes",
                tf("", &f.notes, |v| Message::PaymentField(
                    PaymentField::Notes,
                    v
                ))
                .into()
            ),
        ]
        .spacing(14),
    ]
    .spacing(14);

    let body = column![
        summary,
        Space::new().height(18),
        text(format!("payment history — {}", invoice_number))
            .size(theme::sz(11.0))
            .font(theme::mono_bold())
            .style(theme::text_accent),
        Space::new().height(10),
        history,
        Space::new().height(20),
        iced::widget::rule::horizontal(1.0),
        Space::new().height(18),
        text(if app.editing_payment.is_some() {
            "edit payment"
        } else {
            "record a payment"
        })
        .size(theme::sz(11.0))
        .font(theme::mono_bold())
        .style(theme::text_accent),
        Space::new().height(12),
        form,
    ]
    .spacing(0)
    .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Close", Message::CloseModal),
        primary_btn(
            if app.editing_payment.is_some() {
                "Update payment"
            } else {
                "Record payment"
            },
            Message::SavePayment,
        ),
    ]
    .spacing(10);

    overlay(
        column![
            header(&format!("Payments — {}", invoice_number)),
            Space::new().height(16),
            scrollable(body).height(Fill).style(theme::scrollable),
            Space::new().height(16),
            footer,
        ]
        .height(Fill)
        .into(),
        Length::Fixed(720.0),
        Length::Fill,
    )
}

// ---------------------------------------------------------------------------
// Confirm delete
// ---------------------------------------------------------------------------

fn recovery_modal(key: &str) -> Element<'static, Message> {
    let key = wrap_key(key);
    let body = column![
        text(
            "This key is shown only once and is not stored anywhere. Keep it \
             somewhere safe: it unlocks the encrypted passphrase stored in the \
             data folder, so keep it with your database backups."
                .to_string()
        )
        .size(theme::sz(14.0))
        .style(theme::text_muted)
        .width(Fill),
        Space::new().height(14),
        container(text(key).size(theme::sz(16.0)).style(theme::text_primary))
            .padding(14)
            .width(Fill)
            .style(theme::card),
        Space::new().height(18),
        row![
            soft_btn("Copy to clipboard", Message::CopyRecoveryKey),
            hfill(),
            primary_btn("I've saved it", Message::CloseModal),
        ]
        .spacing(10),
    ];

    overlay(
        column![
            header("Save your recovery key"),
            Space::new().height(16),
            body
        ]
        .into(),
        Length::Fixed(600.0),
        Length::Shrink,
    )
}

fn wrap_key(key: &str) -> String {
    let groups: Vec<&str> = key.split('-').collect();
    if groups.len() == 8 {
        format!("{}\n{}", groups[..4].join("-"), groups[4..].join("-"))
    } else {
        key.to_string()
    }
}

fn restore_modal(path: &std::path::Path) -> Element<'static, Message> {
    let body = column![
        text(
            "This replaces all current data with the selected backup. \
             A snapshot of the current database is saved first."
                .to_string()
        )
        .size(theme::sz(14.0))
        .style(theme::text_muted)
        .width(Fill),
        Space::new().height(10),
        text(path.display().to_string())
            .size(theme::sz(12.0))
            .style(theme::text_primary)
            .width(Fill),
    ];

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        crate::ui::widgets::danger_btn("Restore", Message::ConfirmRestore),
    ]
    .spacing(10);

    overlay(
        column![
            header("Restore backup"),
            Space::new().height(16),
            body,
            Space::new().height(22),
            footer
        ]
        .into(),
        Length::Fixed(520.0),
        Length::Shrink,
    )
}

fn confirm_modal(title: &str, message: &str) -> Element<'static, Message> {
    let body = text(message.to_string())
        .size(theme::sz(14.0))
        .style(theme::text_muted)
        .width(Fill);

    let footer = row![
        hfill(),
        soft_btn("Cancel", Message::CloseModal),
        crate::ui::widgets::danger_btn("Delete", Message::ConfirmDelete),
    ]
    .spacing(10);

    overlay(
        column![
            header(title),
            Space::new().height(16),
            body,
            Space::new().height(22),
            footer
        ]
        .into(),
        Length::Fixed(460.0),
        Length::Shrink,
    )
}
