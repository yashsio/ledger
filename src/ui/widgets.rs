use iced::widget::{button, container, row, text, Button, Container, Space};
use iced::{Center, Element, Fill, Length, Pixels};

use super::theme;
use crate::app::Message;

pub type Elem<'a> = Element<'a, Message>;

pub fn hfill<'a>() -> Elem<'a> {
    Space::new().width(Length::Fill).into()
}

pub fn hspace<'a>(w: impl Into<Pixels>) -> Elem<'a> {
    Space::new().width(w.into()).into()
}

pub fn vspace<'a>(h: impl Into<Pixels>) -> Elem<'a> {
    Space::new().height(h.into()).into()
}

pub fn divider<'a>() -> Elem<'a> {
    container(Space::new().width(Fill).height(1))
        .width(Fill)
        .height(1)
        .style(theme::divider)
        .into()
}

pub fn vdivider<'a>() -> Elem<'a> {
    container(Space::new().width(1))
        .width(1)
        .height(Fill)
        .style(theme::divider)
        .into()
}

// ---------------------------------------------------------------------------
// Panels and typography
// ---------------------------------------------------------------------------

/// A raised panel with an optional uppercase monospace header, matching the
/// reference layout.
pub fn panel<'a>(title: &str, content: impl Into<Elem<'a>>) -> Container<'a, Message> {
    let mut children: Vec<Elem<'a>> = Vec::new();
    if !title.is_empty() {
        children.push(panel_head(title));
        children.push(vspace(12));
    }
    children.push(content.into());

    container(iced::widget::column(children).spacing(4.0))
        .padding(20)
        .width(Fill)
        .style(theme::panel)
}

pub fn panel_head<'a>(s: &str) -> Elem<'a> {
    text(s.to_uppercase())
        .size(theme::sz(11.0))
        .font(theme::mono_bold())
        .style(theme::text_accent)
        .into()
}

pub fn card<'a>(content: impl Into<Elem<'a>>) -> Container<'a, Message> {
    container(content)
        .padding(14)
        .width(Fill)
        .style(theme::card)
}

pub fn flat_card<'a>(content: impl Into<Elem<'a>>) -> Container<'a, Message> {
    container(content)
        .padding(14)
        .width(Fill)
        .style(theme::flat_card)
}

pub fn label<'a>(s: impl Into<String>) -> Elem<'a> {
    text(s.into())
        .size(theme::sz(11.0))
        .style(theme::text_muted)
        .into()
}

pub fn muted<'a>(s: impl Into<String>) -> Elem<'a> {
    text(s.into())
        .size(theme::sz(12.0))
        .style(theme::text_muted)
        .into()
}

pub fn body<'a>(s: impl Into<String>) -> Elem<'a> {
    text(s.into())
        .size(theme::sz(13.0))
        .style(theme::text_primary)
        .into()
}

pub fn title<'a>(s: impl Into<String>) -> Elem<'a> {
    text(s.into())
        .size(theme::sz(20.0))
        .font(theme::mono_bold())
        .style(theme::text_primary)
        .into()
}

pub fn section<'a>(s: impl Into<String>) -> Elem<'a> {
    text(s.into())
        .size(theme::sz(14.0))
        .font(theme::mono_bold())
        .style(theme::text_primary)
        .into()
}

pub fn field<'a>(name: &str, control: impl Into<Elem<'a>>) -> Elem<'a> {
    iced::widget::column![label(name), vspace(6), control.into()].into()
}

pub fn page_header<'a>(heading: &str, subtitle: &str, actions: Vec<Elem<'a>>) -> Elem<'a> {
    let mut right = row![].spacing(8).align_y(Center);
    for action in actions {
        right = right.push(action);
    }

    let heading_block = iced::widget::column![
        text(heading.to_string())
            .size(theme::sz(24.0))
            .font(theme::mono_bold())
            .style(theme::text_primary),
        text(subtitle.to_string())
            .size(theme::sz(12.0))
            .style(theme::text_muted),
    ]
    .spacing(4);

    iced::widget::column![
        row![heading_block, hfill(), right].align_y(Center),
        vspace(4),
        divider(),
        vspace(16),
    ]
    .width(Fill)
    .into()
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

pub fn primary_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(13.0)).font(theme::MONO))
        .on_press(msg)
        .padding([10, 18])
        .style(theme::primary_button)
}

pub fn soft_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(13.0)).font(theme::MONO))
        .on_press(msg)
        .padding([10, 18])
        .style(theme::ghost_button)
}

pub fn ghost_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(13.0)).font(theme::MONO))
        .on_press(msg)
        .padding([8, 14])
        .style(theme::ghost_button)
}

pub fn danger_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(13.0)).font(theme::MONO))
        .on_press(msg)
        .padding([10, 16])
        .style(theme::danger_button)
}

pub fn mini_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(12.0)).font(theme::MONO))
        .on_press(msg)
        .padding([6, 12])
        .style(theme::ghost_button)
}

pub fn mini_danger_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(12.0)).font(theme::MONO))
        .on_press(msg)
        .padding([6, 12])
        .style(theme::danger_button)
}

/// A clickable table row that highlights when selected.
pub fn selectable_row<'a>(
    selected: bool,
    on_press: Message,
    content: impl Into<Elem<'a>>,
) -> Elem<'a> {
    let inner = iced::widget::mouse_area(content).on_press(on_press);
    container(inner)
        .padding([8, 12])
        .width(Fill)
        .style(move |t| theme::row_container(t, selected))
        .into()
}

/// A non-interactive table row.
pub fn table_row<'a>(content: impl Into<Elem<'a>>) -> Elem<'a> {
    container(content)
        .padding([8, 12])
        .width(Fill)
        .style(|t| theme::row_container(t, false))
        .into()
}

pub fn table_header<'a>(content: impl Into<Elem<'a>>) -> Elem<'a> {
    container(content)
        .padding([4, 12])
        .width(Fill)
        .style(theme::table_head)
        .into()
}

pub fn icon_btn<'a>(label: impl Into<String>, msg: Message) -> Button<'a, Message> {
    button(text(label.into()).size(theme::sz(14.0)).font(theme::MONO))
        .on_press(msg)
        .padding([6, 9])
        .style(theme::ghost_button)
}

pub fn pill<'a>(label: impl Into<String>, badge: theme::Badge) -> Elem<'a> {
    container(
        text(label.into())
            .size(theme::sz(11.0))
            .font(theme::MONO)
            .style(move |t| theme::text_badge(t, badge)),
    )
    .padding([3, 9])
    .style(move |t| theme::badge(t, badge))
    .into()
}

pub fn swatch<'a>(badge: theme::Badge, size: f32) -> Elem<'a> {
    container(Space::new().width(size).height(size))
        .style(move |t| theme::swatch(t, badge))
        .into()
}

pub fn empty_state<'a>(heading: &str, subtitle: &str) -> Elem<'a> {
    container(
        iced::widget::column![
            text(heading.to_string())
                .size(theme::sz(14.0))
                .font(theme::mono_bold())
                .style(theme::text_primary),
            vspace(6),
            text(subtitle.to_string())
                .size(theme::sz(12.0))
                .style(theme::text_muted)
                .center(),
        ]
        .align_x(Center)
        .width(Fill),
    )
    .width(Fill)
    .padding([44, 20])
    .into()
}

/// A fixed-width cell for table-style rows.
pub fn cell<'a>(content: impl Into<Elem<'a>>, width: f32) -> Elem<'a> {
    container(content).width(Length::Fixed(width)).into()
}

pub fn flex_cell<'a>(content: impl Into<Elem<'a>>) -> Elem<'a> {
    container(content).width(Fill).into()
}
