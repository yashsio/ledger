use iced::widget::{column, container, text, text_input};
use iced::{Center, Element, Fill, Length};

use super::theme;
use super::widgets::{primary_btn, soft_btn, vspace};
use crate::app::{App, Message};

/// Full-window unlock screen shown before an encrypted database is opened.
pub fn view(app: &App) -> Element<'_, Message> {
    let mut form = column![
        text("LEDGER")
            .size(theme::sz(24.0))
            .font(theme::mono_bold())
            .style(theme::text_accent),
        text(if app.recovery_mode {
            "Enter the recovery key you saved when encryption was enabled."
        } else {
            "Enter your passphrase to unlock this encrypted database."
        })
        .size(theme::sz(12.0))
        .style(theme::text_muted),
        vspace(10),
    ]
    .spacing(10)
    .width(Fill);

    if app.recovery_mode {
        form = form.push(
            text_input("Recovery key", &app.recovery_input)
                .on_input(Message::RecoveryInput)
                .on_submit(Message::RecoverySubmit)
                .padding([10, 12])
                .size(theme::sz(13.0))
                .width(Fill)
                .style(theme::text_input),
        );
    } else {
        form = form.push(
            text_input("Passphrase", &app.unlock_passphrase)
                .on_input(Message::UnlockInput)
                .on_submit(Message::UnlockSubmit)
                .secure(true)
                .padding([10, 12])
                .size(theme::sz(13.0))
                .width(Fill)
                .style(theme::text_input),
        );
    }

    if let Some(error) = &app.unlock_error {
        form = form.push(
            text(error.clone())
                .size(theme::sz(12.0))
                .style(theme::text_danger),
        );
    }

    if app.recovery_mode {
        form = form
            .push(container(primary_btn(
                "unlock with recovery key",
                Message::RecoverySubmit,
            )))
            .push(container(soft_btn(
                "use passphrase",
                Message::ToggleRecoveryMode,
            )));
    } else {
        form = form
            .push(container(primary_btn("unlock", Message::UnlockSubmit)))
            .push(container(soft_btn(
                "use recovery key",
                Message::ToggleRecoveryMode,
            )));
    }

    let panel = container(form)
        .padding(28)
        .width(Length::Fixed(460.0))
        .style(theme::panel);

    container(panel)
        .width(Fill)
        .height(Fill)
        .align_x(Center)
        .align_y(Center)
        .style(theme::page)
        .into()
}
