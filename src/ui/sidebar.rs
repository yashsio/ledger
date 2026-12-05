use iced::widget::{button, column, container, row, text, Space};
use iced::{Element, Fill, Length};

use super::theme;
use crate::app::{App, Message, Screen};

pub fn view(app: &App) -> Element<'_, Message> {
    let mut nav = column![].spacing(6).width(Fill);
    for screen in Screen::all() {
        nav = nav.push(nav_item(app, screen));
    }

    let company = if app.settings.company_name.trim().is_empty() {
        "local first · accounting · invoice".to_string()
    } else {
        app.settings.company_name.clone()
    };

    let zoom = column![
        text("ZOOM")
            .size(theme::sz(10.0))
            .style(theme::text_sidebar_muted),
        row![
            btn_tiny("−", Message::ZoomOut),
            text(format!("{}%", app.zoom))
                .size(theme::sz(11.0))
                .style(theme::text_muted),
            btn_tiny("+", Message::ZoomIn),
            btn_tiny("reset", Message::ZoomReset),
        ]
        .spacing(4)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(6);

    container(
        column![
            text("LEDGER")
                .size(theme::sz(20.0))
                .font(theme::mono_bold())
                .style(theme::text_brand),
            text(company)
                .size(theme::sz(10.0))
                .style(theme::text_sidebar_muted),
            Space::new().height(Length::Fixed(18.0)),
            nav,
            Space::new().height(Fill),
            zoom,
            Space::new().height(Length::Fixed(12.0)),
            text("Tip: You can customise the theme with prefs.toml, checkout path in settings")
                .size(theme::sz(10.0))
                .style(theme::text_sidebar_muted),
        ]
        .spacing(6)
        .padding(16),
    )
    .width(Length::Fixed(
        (210.0 * theme::zoom_percent() as f32 / 100.0).clamp(210.0, 360.0),
    ))
    .height(Fill)
    .style(theme::sidebar)
    .into()
}

fn nav_item(app: &App, screen: Screen) -> Element<'_, Message> {
    let selected = app.screen == screen;
    button(
        text(screen.title().to_lowercase())
            .size(theme::sz(13.0))
            .font(theme::MONO),
    )
    .on_press(Message::Navigate(screen))
    .width(Fill)
    .padding([10, 14])
    .style(move |t, status| theme::nav_button(t, status, selected))
    .into()
}

fn btn_tiny<'a>(label: &'static str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(theme::sz(11.0)).font(theme::MONO))
        .on_press(msg)
        .padding([6, 12])
        .style(theme::ghost_button)
        .into()
}
