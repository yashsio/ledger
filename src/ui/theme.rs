use iced::theme::Palette;
use iced::widget::pick_list as pl;
use iced::widget::scrollable as sl;
use iced::widget::text_input as ti;
use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

// ---------------------------------------------------------------------------
// Color tokens (gruvbox-based)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub sidebar: Color,
    pub sidebar_text: Color,
    pub sidebar_muted: Color,
    pub sidebar_active: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub primary: Color,
    pub primary_text: Color,
    pub primary_soft: Color,
    pub success: Color,
    pub success_soft: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

pub fn light() -> Colors {
    Colors {
        bg: rgb(0xFB, 0xF1, 0xC7),
        surface: rgb(0xF9, 0xF5, 0xD7),
        surface_alt: rgb(0xEB, 0xDB, 0xB2),
        sidebar: rgb(0x28, 0x28, 0x28),
        sidebar_text: rgb(0xEB, 0xDB, 0xB2),
        sidebar_muted: rgb(0xA8, 0x99, 0x84),
        sidebar_active: rgb(0x3C, 0x38, 0x36),
        border: rgb(0xD5, 0xC4, 0xA1),
        text: rgb(0x28, 0x28, 0x28),
        muted: rgb(0x7C, 0x6F, 0x64),
        primary: rgb(0x07, 0x66, 0x78),
        primary_text: rgb(0xF9, 0xF5, 0xD7),
        primary_soft: rgba(0x07, 0x66, 0x78, 0.13),
        success: rgb(0x79, 0x74, 0x0E),
        success_soft: rgba(0x79, 0x74, 0x0E, 0.12),
        warning: rgb(0xB5, 0x76, 0x14),
        warning_soft: rgba(0xB5, 0x76, 0x14, 0.12),
        danger: rgb(0xCC, 0x24, 0x1D),
        danger_soft: rgba(0xCC, 0x24, 0x1D, 0.10),
    }
}

pub fn dark() -> Colors {
    Colors {
        bg: rgb(0x28, 0x28, 0x28),
        surface: rgb(0x3C, 0x38, 0x36),
        surface_alt: rgb(0x50, 0x49, 0x45),
        sidebar: rgb(0x1D, 0x20, 0x21),
        sidebar_text: rgb(0xEB, 0xDB, 0xB2),
        sidebar_muted: rgb(0xA8, 0x99, 0x84),
        sidebar_active: rgb(0x3C, 0x38, 0x36),
        border: rgb(0x66, 0x5C, 0x54),
        text: rgb(0xEB, 0xDB, 0xB2),
        muted: rgb(0xA8, 0x99, 0x84),
        primary: rgb(0x83, 0xA5, 0x98),
        primary_text: rgb(0x1D, 0x20, 0x21),
        primary_soft: rgba(0x83, 0xA5, 0x98, 0.15),
        success: rgb(0xB8, 0xBB, 0x26),
        success_soft: rgba(0xB8, 0xBB, 0x26, 0.13),
        warning: rgb(0xFA, 0xBD, 0x2F),
        warning_soft: rgba(0xFA, 0xBD, 0x2F, 0.13),
        danger: rgb(0xFB, 0x49, 0x34),
        danger_soft: rgba(0xFB, 0x49, 0x34, 0.12),
    }
}

pub fn colors(theme: &Theme) -> Colors {
    if theme.extended_palette().is_dark {
        dark()
    } else {
        light()
    }
}

// ---------------------------------------------------------------------------
// Application theme
// ---------------------------------------------------------------------------

pub fn app_theme(dark_mode: bool) -> Theme {
    let c = if dark_mode { dark() } else { light() };
    Theme::custom(
        if dark_mode {
            "Ledger Dark".to_string()
        } else {
            "Ledger Light".to_string()
        },
        Palette {
            background: c.bg,
            text: c.text,
            primary: c.primary,
            success: c.success,
            warning: c.warning,
            danger: c.danger,
        },
    )
}

// ---------------------------------------------------------------------------
// Radii / borders / shadows
// ---------------------------------------------------------------------------

fn radius(value: f32) -> iced::border::Radius {
    value.into()
}

pub fn solid_border(color: Color, width: f32, r: f32) -> Border {
    Border {
        color,
        width,
        radius: radius(r),
    }
}

pub fn soft_shadow(c: &Colors) -> Shadow {
    let a = if c.bg.r > 0.5 { 0.10 } else { 0.22 };
    Shadow {
        color: rgba(0, 0, 0, a),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 10.0,
    }
}

// ---------------------------------------------------------------------------
// Container styles
// ---------------------------------------------------------------------------

pub fn page(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.bg)),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn card(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0, 6.0),
        ..Default::default()
    }
}

pub fn flat_card(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0, 6.0),
        ..Default::default()
    }
}

pub fn sidebar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        ..Default::default()
    }
}

pub fn backdrop(theme: &Theme) -> container::Style {
    let c = colors(theme);
    let a = if theme.extended_palette().is_dark {
        0.55
    } else {
        0.35
    };
    container::Style {
        background: Some(Background::Color(rgba(0, 0, 0, a))),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn panel(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0, 8.0),
        ..Default::default()
    }
}

pub fn accent_card(theme: &Theme, level: Badge) -> container::Style {
    let c = colors(theme);
    let accent = match level {
        Badge::Neutral => c.border,
        Badge::Primary => c.primary,
        Badge::Success => c.success,
        Badge::Warning => c.warning,
        Badge::Danger => c.danger,
    };
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(accent, 1.0, 6.0),
        ..Default::default()
    }
}

pub fn toolbar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn divider(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.border)),
        ..Default::default()
    }
}

pub fn sidebar_divider(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(fade(c.sidebar_text, 0.10))),
        ..Default::default()
    }
}

pub fn row_container(theme: &Theme, selected: bool) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(if selected {
            c.primary_soft
        } else {
            c.surface
        })),
        text_color: Some(c.text),
        border: Border {
            color: c.border,
            width: 0.0,
            radius: radius(0.0),
        },
        ..Default::default()
    }
}

pub fn table_head(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        text_color: Some(c.muted),
        border: Border {
            color: c.border,
            width: 0.0,
            radius: radius(0.0),
        },
        ..Default::default()
    }
}

pub fn badge(theme: &Theme, level: Badge) -> container::Style {
    let c = colors(theme);
    let bg = match level {
        Badge::Neutral => c.surface_alt,
        Badge::Primary => c.primary_soft,
        Badge::Success => c.success_soft,
        Badge::Warning => c.warning_soft,
        Badge::Danger => c.danger_soft,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(badge_text(theme, level)),
        border: solid_border(Color::TRANSPARENT, 0.0, 999.0),
        ..Default::default()
    }
}

pub fn badge_text(theme: &Theme, level: Badge) -> Color {
    let c = colors(theme);
    match level {
        Badge::Neutral => c.muted,
        Badge::Primary => c.primary,
        Badge::Success => c.success,
        Badge::Warning => c.warning,
        Badge::Danger => c.danger,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    Neutral,
    Primary,
    Success,
    Warning,
    Danger,
}

pub fn swatch(theme: &Theme, badge: Badge) -> container::Style {
    let c = colors(theme);
    let bg = match badge {
        Badge::Neutral => c.muted,
        Badge::Primary => c.primary,
        Badge::Success => c.success,
        Badge::Warning => c.warning,
        Badge::Danger => c.danger,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        border: solid_border(Color::TRANSPARENT, 0.0, 999.0),
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Button styles
// ---------------------------------------------------------------------------

fn button_base(c: &Colors) -> button::Style {
    button::Style {
        background: None,
        text_color: c.text,
        border: solid_border(Color::TRANSPARENT, 0.0, 6.0),
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.background = Some(Background::Color(c.primary));
    style.text_color = c.primary_text;
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(mix(c.primary, c.text, 0.20)))
        }
        button::Status::Pressed => {
            style.background = Some(Background::Color(mix(c.primary, c.text, 0.32)))
        }
        button::Status::Disabled => {
            style.background = Some(Background::Color(fade(c.primary, 0.4)));
            style.text_color = fade(c.primary_text, 0.7);
        }
        button::Status::Active => {}
    }
    style
}

pub fn soft_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.background = Some(Background::Color(c.surface_alt));
    style.border = solid_border(c.border, 1.0, 6.0);
    style.text_color = c.text;
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(mix(c.surface_alt, c.border, 0.45)))
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.border)),
        button::Status::Disabled => style.text_color = c.muted,
        button::Status::Active => {}
    }
    style
}

pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.muted;
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.border)),
        button::Status::Disabled => style.text_color = c.border,
        button::Status::Active => {}
    }
    style
}

pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.background = Some(Background::Color(c.danger));
    style.text_color = rgb(0xFF, 0xFF, 0xFF);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(darken(c.danger, 0.08)))
        }
        button::Status::Pressed => {
            style.background = Some(Background::Color(darken(c.danger, 0.16)))
        }
        button::Status::Disabled => style.background = Some(Background::Color(fade(c.danger, 0.4))),
        button::Status::Active => {}
    }
    style
}

pub fn danger_soft_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.background = Some(Background::Color(c.danger_soft));
    style.text_color = c.danger;
    match status {
        button::Status::Hovered => style.background = Some(Background::Color(fade(c.danger, 0.18))),
        button::Status::Pressed => style.background = Some(Background::Color(fade(c.danger, 0.30))),
        _ => {}
    }
    style
}

pub fn nav_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = if selected {
        c.sidebar_text
    } else {
        c.sidebar_muted
    };
    style.background = if selected {
        Some(Background::Color(c.sidebar_active))
    } else {
        None
    };
    style.border = solid_border(Color::TRANSPARENT, 0.0, 6.0);
    match status {
        button::Status::Hovered if !selected => {
            style.background = Some(Background::Color(c.sidebar_active));
            style.text_color = c.sidebar_text;
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.sidebar_active)),
        _ => {}
    }
    style
}

pub fn row_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.text;
    style.background = if selected {
        Some(Background::Color(c.primary_soft))
    } else {
        Some(Background::Color(c.surface))
    };
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.surface_alt));
        }
    }
    style
}

pub fn segment_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.border = solid_border(c.border, 1.0, 6.0);
    if selected {
        style.background = Some(Background::Color(c.primary));
        style.text_color = c.primary_text;
        style.border = solid_border(c.primary, 1.0, 6.0);
    } else {
        style.background = Some(Background::Color(c.surface));
        style.text_color = c.muted;
    }
    match status {
        button::Status::Hovered if !selected => {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
        }
        _ => {}
    }
    style
}

// ---------------------------------------------------------------------------
// Input styles
// ---------------------------------------------------------------------------

pub fn text_input(theme: &Theme, status: ti::Status) -> ti::Style {
    let c = colors(theme);
    let border_color = match status {
        ti::Status::Focused { .. } => c.primary,
        ti::Status::Hovered => mix(c.border, c.muted, 0.4),
        ti::Status::Disabled => c.border,
        ti::Status::Active => c.border,
    };
    let width = match status {
        ti::Status::Focused { .. } => 1.5,
        _ => 1.0,
    };
    ti::Style {
        background: Background::Color(c.surface),
        border: solid_border(border_color, width, 6.0),
        icon: c.muted,
        placeholder: c.muted,
        value: c.text,
        selection: c.primary_soft,
    }
}

pub fn pick_list(theme: &Theme, status: pl::Status) -> pl::Style {
    let c = colors(theme);
    let hovered = matches!(
        status,
        pl::Status::Hovered | pl::Status::Opened { is_hovered: true }
    );
    let border_color = if hovered {
        mix(c.border, c.muted, 0.4)
    } else {
        c.border
    };
    pl::Style {
        text_color: c.text,
        placeholder_color: c.muted,
        handle_color: c.muted,
        background: Background::Color(c.surface),
        border: solid_border(border_color, 1.0, 6.0),
    }
}

pub fn pick_menu(theme: &Theme) -> iced::overlay::menu::Style {
    let c = colors(theme);
    iced::overlay::menu::Style {
        background: Background::Color(c.surface),
        border: solid_border(c.border, 1.0, 6.0),
        text_color: c.text,
        selected_text_color: c.primary_text,
        selected_background: Background::Color(c.primary),
        shadow: soft_shadow(&c),
    }
}

pub fn scrollable(theme: &Theme, _status: sl::Status) -> sl::Style {
    let c = colors(theme);
    let rail = sl::Rail {
        background: None,
        border: solid_border(Color::TRANSPARENT, 0.0, 4.0),
        scroller: sl::Scroller {
            background: Background::Color(fade(c.muted, 0.45)),
            border: solid_border(Color::TRANSPARENT, 0.0, 4.0),
        },
    };
    sl::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: sl::AutoScroll {
            background: Background::Color(rgba(0, 0, 0, 0.0)),
            border: Border::default(),
            shadow: Shadow::default(),
            icon: c.muted,
        },
    }
}

pub fn tooltip(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        border: solid_border(Color::TRANSPARENT, 0.0, 4.0),
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Text styles
// ---------------------------------------------------------------------------

fn tstyle(color: Color) -> iced::widget::text::Style {
    iced::widget::text::Style { color: Some(color) }
}

pub fn text_primary(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).text)
}

pub fn text_muted(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).muted)
}

pub fn text_accent(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).primary)
}

pub fn text_success(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).success)
}

pub fn text_danger(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).danger)
}

pub fn text_warning(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).warning)
}

pub fn text_sidebar(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).sidebar_text)
}

pub fn text_sidebar_muted(theme: &Theme) -> iced::widget::text::Style {
    tstyle(colors(theme).sidebar_muted)
}

pub fn text_on_dark(theme: &Theme) -> iced::widget::text::Style {
    let _ = theme;
    tstyle(rgb(0xFF, 0xFF, 0xFF))
}

pub fn text_badge(theme: &Theme, level: Badge) -> iced::widget::text::Style {
    tstyle(badge_text(theme, level))
}

// ---------------------------------------------------------------------------
// Color helpers
// ---------------------------------------------------------------------------

fn darken(color: Color, amount: f32) -> Color {
    Color {
        r: (color.r - amount).max(0.0),
        g: (color.g - amount).max(0.0),
        b: (color.b - amount).max(0.0),
        a: color.a,
    }
}

fn fade(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub fn status_badge(status: crate::models::InvoiceStatus) -> Badge {
    use crate::models::InvoiceStatus::*;
    match status {
        Draft => Badge::Neutral,
        Sent => Badge::Primary,
        Paid => Badge::Success,
        Overdue => Badge::Danger,
        Void => Badge::Neutral,
    }
}
