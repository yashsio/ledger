use iced::widget::{button, column, container, text, Space};
use iced::{Element, Fill};

use super::theme;
use crate::app::{App, Message, Screen};

pub fn view(app: &App) -> Element<'_, Message> {
    let mut nav = column![].spacing(2).width(Fill);
    for screen in Screen::all() {
        nav = nav.push(nav_item(app, screen));
    }

    let company = if app.settings.company_name.trim().is_empty() {
        "Your company".to_string()
    } else {
        app.settings.company_name.clone()
    };

    let brand = column![
        text("Ledger").size(18).style(theme::text_sidebar),
        text(company).size(12).style(theme::text_sidebar_muted),
    ]
    .spacing(3);

    let theme_toggle = button(
        text(if app.dark_mode {
            "Light mode"
        } else {
            "Dark mode"
        })
        .size(13),
    )
    .on_press(Message::ToggleTheme)
    .width(Fill)
    .padding([9, 12])
    .style(|t, status| theme::nav_button(t, status, false));

    container(
        column![
            container(brand).padding(iced::Padding::new(22.0).left(18.0).right(18.0).bottom(16.0)),
            container(hdivider())
                .padding(iced::Padding::new(4.0).left(12.0).right(12.0).bottom(12.0)),
            container(nav).padding([8, 10]),
            Space::new().height(Fill),
            container(theme_toggle).padding([10, 12]),
        ]
        .width(Fill)
        .height(Fill),
    )
    .width(232)
    .height(Fill)
    .style(theme::sidebar)
    .into()
}

fn nav_item(app: &App, screen: Screen) -> Element<'_, Message> {
    let selected = app.screen == screen;
    button(text(screen.title().to_string()).size(14))
        .on_press(Message::Navigate(screen))
        .width(Fill)
        .padding([9, 12])
        .style(move |t, status| theme::nav_button(t, status, selected))
        .into()
}

fn hdivider<'a>() -> Element<'a, Message> {
    container(Space::new().height(1))
        .width(Fill)
        .height(1)
        .style(theme::sidebar_divider)
        .into()
}
