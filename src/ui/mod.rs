pub mod clients;
pub mod dashboard;
pub mod expenses;
pub mod invoices;
pub mod items;
pub mod modal;
pub mod payments;
pub mod reports;
pub mod settings;
pub mod sidebar;
pub mod theme;
pub mod theme_file;
pub mod unlock;
pub mod widgets;

use iced::widget::{container, row, stack, text};
use iced::{Element, Fill};

use crate::app::{App, Message, Screen, ToastKind};

/// A scrollable, padded page body.
pub fn page<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    iced::widget::scrollable(container(content).padding([8, 4]).width(Fill).height(Fill))
        .width(Fill)
        .height(Fill)
        .style(theme::scrollable)
        .into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    theme::set_zoom(app.zoom);

    let base: Element<'_, Message> = if app.locked {
        unlock::view(app)
    } else if app.startup_error.is_some() {
        startup_error_view(app)
    } else {
        screen_view(app)
    };

    let mut layers: Vec<Element<'_, Message>> = vec![base];
    // The lock screen has its own inline errors; modals are only meaningful
    // once the database is open (including the startup-error recovery flow).
    if !app.locked {
        if let Some(overlay) = modal::view(app) {
            layers.push(overlay);
        }
    }
    if let Some(toast) = toast_overlay(app) {
        layers.push(toast);
    }

    stack(layers).width(Fill).height(Fill).into()
}

fn screen_view(app: &App) -> Element<'_, Message> {
    let content: Element<'_, Message> = match app.screen {
        Screen::Dashboard => dashboard::view(app),
        Screen::Invoices => invoices::view(app),
        Screen::Clients => clients::view(app),
        Screen::Items => items::view(app),
        Screen::Expenses => expenses::view(app),
        Screen::Payments => payments::view(app),
        Screen::Reports => reports::view(app),
        Screen::Settings => settings::view(app),
    };

    let main = container(content)
        .width(Fill)
        .height(Fill)
        .padding([20, 24]);
    let layout = row![sidebar::view(app), main].width(Fill).height(Fill);

    container(layout)
        .width(Fill)
        .height(Fill)
        .style(theme::page)
        .into()
}

/// Shown instead of the app when the database could not be opened, so the
/// user cannot keep entering data that would never be saved.
fn startup_error_view(app: &App) -> Element<'_, Message> {
    let message = app.startup_error.as_deref().unwrap_or_default();
    let card = container(
        iced::widget::column![
            text("Ledger could not open your data")
                .size(theme::sz(20.0))
                .style(theme::text_danger),
            text(message)
                .size(theme::sz(14.0))
                .style(theme::text_primary),
            row![
                widgets::soft_btn("restore backup…", Message::PickRestore),
                widgets::danger_btn("Quit", Message::Quit),
            ]
            .spacing(10),
        ]
        .spacing(16),
    )
    .padding(28)
    .max_width(680)
    .style(theme::card);

    container(card)
        .width(Fill)
        .height(Fill)
        .align_x(iced::Center)
        .align_y(iced::Center)
        .style(theme::page)
        .into()
}

fn toast_overlay(app: &App) -> Option<Element<'_, Message>> {
    let toast = app.toast.as_ref()?;
    let badge = match toast.kind {
        ToastKind::Success => theme::Badge::Success,
        ToastKind::Error => theme::Badge::Danger,
        ToastKind::Info => theme::Badge::Primary,
    };
    let inner = container(
        row![text(toast.message.clone())
            .size(theme::sz(14.0))
            .style(theme::text_primary),]
        .spacing(10)
        .align_y(iced::Center),
    )
    .padding([12, 16])
    .style(move |t| theme::accent_card(t, badge));

    let dismiss = iced::widget::button(text("✕").size(theme::sz(12.0)).style(theme::text_muted))
        .on_press(Message::DismissToast)
        .padding([4, 8])
        .style(theme::ghost_button);

    let card = container(
        row![inner, dismiss]
            .spacing(6)
            .align_y(iced::Center)
            .width(360),
    )
    .width(Fill)
    .height(Fill)
    .align_x(iced::Right)
    .align_y(iced::Bottom)
    .padding(20);

    Some(card.into())
}
