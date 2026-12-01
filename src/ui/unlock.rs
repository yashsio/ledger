use iced::widget::{column, container, text, text_input, Space};
use iced::{Center, Element, Fill, Length};

use super::theme;
use crate::app::{App, Message};

/// Full-window unlock screen shown before an encrypted database is opened.
pub fn view(app: &App) -> Element<'_, Message> {
    let mut form = column![
        text("Ledger".to_string())
            .size(30)
            .style(theme::text_primary),
        text("Enter your passphrase to unlock this encrypted database.".to_string())
            .size(13)
            .style(theme::text_muted),
        Space::new().height(10),
        text_input("Passphrase", &app.unlock_passphrase)
            .on_input(Message::UnlockInput)
            .on_submit(Message::UnlockSubmit)
            .secure(true)
            .padding([10, 12])
            .width(Fill)
            .style(theme::text_input),
    ]
    .spacing(10)
    .width(Fill);

    if let Some(error) = &app.unlock_error {
        form = form.push(text(error.clone()).size(12).style(theme::text_danger));
    }

    form = form
        .push(container(super::widgets::primary_btn("Unlock", Message::UnlockSubmit)).width(Fill));

    let card = container(form)
        .padding(28)
        .width(Length::Fixed(420.0))
        .style(theme::panel);

    container(card)
        .width(Fill)
        .height(Fill)
        .align_x(Center)
        .align_y(Center)
        .style(theme::page)
        .into()
}
