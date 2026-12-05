use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{LazyLock, RwLock};

use iced::theme::Palette;
use iced::widget::pick_list as pl;
use iced::widget::scrollable as sl;
use iced::widget::text_input as ti;
use iced::widget::{button, checkbox, container, slider, text, toggler};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector};

use crate::ui::theme_file;

// ---------------------------------------------------------------------------
// Zoom
// ---------------------------------------------------------------------------

static ZOOM_PERCENT: AtomicU16 = AtomicU16::new(115);

pub fn set_zoom(percent: u16) {
    ZOOM_PERCENT.store(percent.clamp(80, 300), Ordering::Relaxed);
}

#[must_use]
pub fn zoom_percent() -> u16 {
    ZOOM_PERCENT.load(Ordering::Relaxed)
}

/// Scale a base font size by the current interface zoom.
#[must_use]
pub fn sz(base: f32) -> f32 {
    base * zoom_percent() as f32 / 100.0
}

// ---------------------------------------------------------------------------
// Custom prefs.toml
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ThemeConfig {
    pub colors: Colors,
    pub zoom: u16,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            colors: dark(),
            zoom: 115,
        }
    }
}

static THEME_CONFIG: LazyLock<RwLock<ThemeConfig>> =
    LazyLock::new(|| RwLock::new(ThemeConfig::default()));

#[must_use]
pub fn current_theme_config() -> ThemeConfig {
    THEME_CONFIG.read().map(|g| g.clone()).unwrap_or_default()
}

pub fn theme_path() -> PathBuf {
    crate::app::App::data_dir().join("prefs.toml")
}

pub fn reload_theme_from_disk(path: impl AsRef<Path>) -> Result<(), String> {
    let path = path.as_ref();
    if !path.exists() {
        write_default_theme_template(path).map_err(|e| e.to_string())?;
    }

    match theme_file::load_table(path) {
        Ok(raw) => {
            let mut colors = dark();
            if let Some(t) = theme_file::section(&raw, "colors") {
                theme_file::apply_colors(&mut colors, &t);
            }
            if let Some(t) = theme_file::section(&raw, "palette") {
                theme_file::apply_colors(&mut colors, &t);
            }
            let zoom = raw
                .get("zoom")
                .and_then(|v| {
                    v.as_integer()
                        .map(|i| i as u16)
                        .or_else(|| v.as_float().map(|f| f as u16))
                })
                .unwrap_or(115)
                .clamp(80, 300);
            let mut guard = THEME_CONFIG.write().map_err(|e| e.to_string())?;
            *guard = ThemeConfig { colors, zoom };
            set_zoom(zoom);
            Ok(())
        }
        Err(e) => {
            let mut guard = THEME_CONFIG.write().map_err(|e| e.to_string())?;
            *guard = ThemeConfig::default();
            Err(e)
        }
    }
}

pub fn reset_theme() {
    if let Ok(mut guard) = THEME_CONFIG.write() {
        *guard = ThemeConfig::default();
    }
}

pub fn save_zoom(percent: u16, path: impl AsRef<Path>) -> Result<(), String> {
    let path = path.as_ref();
    if !path.exists() {
        write_default_theme_template(path).map_err(|e| e.to_string())?;
    }
    let mut table = theme_file::load_table(path)?;
    table.insert(
        "zoom".to_string(),
        toml::Value::Integer(percent.clamp(80, 300) as i64),
    );
    let text = toml::to_string(&table).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::utils::write_private_file(path, text.as_bytes()).map_err(|e| e.to_string())
}

pub fn write_default_theme_template(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::utils::write_private_file(path, DEFAULT_THEME_TOML.as_bytes())
}

pub const DEFAULT_THEME_TOML: &str = r##"# Ledger preferences.
# File location: <Ledger data dir>/prefs.toml
# All values are optional. Unknown keys are ignored.
#
# zoom = 115
#
# Colors accept #RGB, #RGBA, #RRGGBB, #RRGGBBAA, rgb(r,g,b), rgba(r,g,b,a),
# { r=, g=, b=, a= }, transparent, black, or white. [palette] is an alias.

zoom = 115

[colors]
bg = "#0F1115"
surface = "#161A22"
surface_alt = "#1E2430"
input_bg = "#090B0F"
sidebar = "#090B0F"
sidebar_text = "#E8ECF2"
sidebar_muted = "#6B778C"
sidebar_active = "#1E2430"
border = "#2A3140"
border_hi = "#3A4356"
text = "#E8ECF2"
muted = "#A9B4C4"
faint = "#6B778C"
primary = "#F5A524"
primary_hi = "#FFB84D"
primary_text = "#1A1208"
primary_soft = "#F5A52428"
success = "#34D399"
success_soft = "#34D39924"
warning = "#FBBF24"
warning_soft = "#FBBF2424"
danger = "#F87171"
danger_soft = "#F8717121"
"##;

pub fn apply_colors(c: &mut Colors, t: &toml::Table) {
    theme_file::apply_colors(c, t);
}

// ---------------------------------------------------------------------------
// Color tokens (ink + amber, based on src/ui/reference/theme.rs)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub input_bg: Color,
    pub sidebar: Color,
    pub sidebar_text: Color,
    pub sidebar_muted: Color,
    pub sidebar_active: Color,
    pub border: Color,
    pub border_hi: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub primary: Color,
    pub primary_hi: Color,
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

pub fn dark() -> Colors {
    Colors {
        bg: rgb(0x0F, 0x11, 0x15),
        surface: rgb(0x16, 0x1A, 0x22),
        surface_alt: rgb(0x1E, 0x24, 0x30),
        input_bg: rgb(0x09, 0x0B, 0x0F),
        sidebar: rgb(0x09, 0x0B, 0x0F),
        sidebar_text: rgb(0xE8, 0xEC, 0xF2),
        sidebar_muted: rgb(0x6B, 0x77, 0x8C),
        sidebar_active: rgb(0x1E, 0x24, 0x30),
        border: rgb(0x2A, 0x31, 0x40),
        border_hi: rgb(0x3A, 0x43, 0x56),
        text: rgb(0xE8, 0xEC, 0xF2),
        muted: rgb(0xA9, 0xB4, 0xC4),
        faint: rgb(0x6B, 0x77, 0x8C),
        primary: rgb(0xF5, 0xA5, 0x24),
        primary_hi: rgb(0xFF, 0xB8, 0x4D),
        primary_text: rgb(0x1A, 0x12, 0x08),
        primary_soft: rgba(0xF5, 0xA5, 0x24, 0.16),
        success: rgb(0x34, 0xD3, 0x99),
        success_soft: rgba(0x34, 0xD3, 0x99, 0.14),
        warning: rgb(0xFB, 0xBF, 0x24),
        warning_soft: rgba(0xFB, 0xBF, 0x24, 0.14),
        danger: rgb(0xF8, 0x71, 0x71),
        danger_soft: rgba(0xF8, 0x71, 0x71, 0.13),
    }
}

pub fn colors(_theme: &Theme) -> Colors {
    current_theme_config().colors
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

pub const MONO: Font = Font::MONOSPACE;

pub fn mono_bold() -> Font {
    Font {
        weight: iced::font::Weight::Bold,
        ..Font::MONOSPACE
    }
}

// ---------------------------------------------------------------------------
// Application theme
// ---------------------------------------------------------------------------

pub fn app_theme() -> Theme {
    let c = current_theme_config().colors;
    Theme::custom(
        "Ledger Ink".to_string(),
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

pub fn soft_shadow(_c: &Colors) -> Shadow {
    Shadow {
        color: rgba(0, 0, 0, 0.35),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 12.0,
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

pub fn panel(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0, 10.0),
        shadow: soft_shadow(&c),
        ..Default::default()
    }
}

pub fn card(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0, 8.0),
        ..Default::default()
    }
}

pub fn flat_card(theme: &Theme) -> container::Style {
    card(theme)
}

pub fn sidebar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        border: solid_border(c.border, 1.0, 0.0),
        ..Default::default()
    }
}

pub fn backdrop(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(rgba(0, 0, 0, 0.62))),
        text_color: Some(c.text),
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
        border: solid_border(accent, 1.0, 8.0),
        shadow: soft_shadow(&c),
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

pub fn divider_faint(theme: &Theme) -> container::Style {
    divider(theme)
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
            c.surface_alt
        })),
        text_color: Some(c.text),
        border: solid_border(if selected { c.primary } else { c.border }, 1.0, 8.0),
        ..Default::default()
    }
}

pub fn table_head(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: None,
        text_color: Some(c.faint),
        border: Border::default(),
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

pub fn tooltip(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        border: solid_border(c.border, 1.0, 6.0),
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
    style.border = solid_border(c.primary, 1.0, 6.0);
    style.text_color = c.primary_text;
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.primary_hi));
            style.border = solid_border(c.primary_hi, 1.0, 6.0);
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.primary)),
        button::Status::Disabled => {
            style.background = Some(Background::Color(c.surface_alt));
            style.border = solid_border(c.border, 1.0, 6.0);
            style.text_color = c.faint;
        }
        button::Status::Active => {}
    }
    style
}

pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.muted;
    style.border = solid_border(c.border, 1.0, 6.0);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
            style.border = solid_border(c.border_hi, 1.0, 6.0);
        }
        button::Status::Pressed => {
            style.background = Some(Background::Color(c.input_bg));
            style.text_color = c.primary;
        }
        button::Status::Disabled => style.text_color = c.faint,
        button::Status::Active => {}
    }
    style
}

pub fn soft_button(theme: &Theme, status: button::Status) -> button::Style {
    ghost_button(theme, status)
}

pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.danger;
    style.background = Some(Background::Color(c.input_bg));
    style.border = solid_border(c.danger, 1.0, 6.0);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.danger));
            style.text_color = c.primary_text;
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.surface_alt)),
        button::Status::Disabled => {
            style.text_color = c.faint;
            style.border = solid_border(c.border, 1.0, 6.0);
        }
        button::Status::Active => {}
    }
    style
}

pub fn danger_soft_button(theme: &Theme, status: button::Status) -> button::Style {
    danger_button(theme, status)
}

pub fn nav_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    if selected {
        style.text_color = c.primary;
        style.background = Some(Background::Color(c.surface_alt));
        style.border = solid_border(c.primary, 1.0, 6.0);
    } else {
        style.text_color = c.muted;
        style.border = solid_border(c.border, 1.0, 6.0);
        match status {
            button::Status::Hovered => {
                style.background = Some(Background::Color(c.sidebar_active));
                style.text_color = c.text;
                style.border = solid_border(c.border_hi, 1.0, 6.0);
            }
            button::Status::Pressed => {
                style.background = Some(Background::Color(c.input_bg));
                style.text_color = c.primary;
            }
            button::Status::Disabled => style.text_color = c.faint,
            button::Status::Active => {}
        }
    }
    style
}

pub fn sidebar_button(theme: &Theme, status: button::Status) -> button::Style {
    ghost_button(theme, status)
}

pub fn row_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.text;
    style.background = Some(Background::Color(if selected {
        c.primary_soft
    } else {
        c.surface_alt
    }));
    style.border = solid_border(if selected { c.primary } else { c.border }, 1.0, 8.0);
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.surface));
            style.border = solid_border(c.border_hi, 1.0, 8.0);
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
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
            style.border = solid_border(c.border_hi, 1.0, 6.0);
        }
    }
    style
}

// ---------------------------------------------------------------------------
// Input styles
// ---------------------------------------------------------------------------

pub fn text_input(theme: &Theme, status: ti::Status) -> ti::Style {
    let c = colors(theme);
    let (border_color, width) = match status {
        ti::Status::Focused { .. } => (c.primary, 1.5),
        ti::Status::Hovered => (c.border, 1.0),
        ti::Status::Disabled => (c.border, 1.0),
        ti::Status::Active => (c.border, 1.0),
    };
    ti::Style {
        background: Background::Color(c.input_bg),
        border: solid_border(border_color, width, 8.0),
        icon: c.muted,
        placeholder: c.faint,
        value: c.text,
        selection: Color::from_rgba8(0xFF, 0xA5, 0x24, 0.25),
    }
}

pub fn pick_list(theme: &Theme, status: pl::Status) -> pl::Style {
    let c = colors(theme);
    let border_color = match status {
        pl::Status::Hovered | pl::Status::Opened { .. } => c.primary,
        pl::Status::Active => c.border,
    };
    pl::Style {
        text_color: c.text,
        placeholder_color: c.faint,
        handle_color: c.muted,
        background: Background::Color(c.input_bg),
        border: solid_border(border_color, 1.0, 8.0),
    }
}

pub fn pick_menu(theme: &Theme) -> iced::overlay::menu::Style {
    let c = colors(theme);
    iced::overlay::menu::Style {
        background: Background::Color(c.surface),
        border: solid_border(c.border, 1.0, 8.0),
        text_color: c.text,
        selected_text_color: c.primary_text,
        selected_background: Background::Color(c.primary),
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.4),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
    }
}

pub fn scrollable(theme: &Theme, _status: sl::Status) -> sl::Style {
    let c = colors(theme);
    let rail = sl::Rail {
        background: Some(Background::Color(c.surface)),
        border: solid_border(Color::TRANSPARENT, 0.0, 4.0),
        scroller: sl::Scroller {
            background: Background::Color(c.border_hi),
            border: solid_border(Color::TRANSPARENT, 0.0, 4.0),
        },
    };
    sl::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: sl::AutoScroll {
            background: Background::Color(c.surface),
            border: solid_border(c.border, 1.0, 4.0),
            shadow: Shadow::default(),
            icon: c.muted,
        },
    }
}

pub fn checkbox_style(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let c = colors(theme);
    let (checked, enabled) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, true),
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
        checkbox::Status::Disabled { is_checked } => (is_checked, false),
    };
    let (background, border) = if checked {
        (c.primary, c.primary)
    } else if enabled {
        (c.input_bg, c.border)
    } else {
        (c.surface_alt, c.border)
    };
    checkbox::Style {
        background: Background::Color(background),
        icon_color: c.primary_text,
        border: solid_border(border, 1.0, 4.0),
        text_color: Some(if enabled { c.muted } else { c.faint }),
    }
}

pub fn toggler_style(theme: &Theme, status: toggler::Status) -> toggler::Style {
    toggler::default(theme, status)
}

pub fn slider_style(theme: &Theme, _status: slider::Status) -> slider::Style {
    let c = colors(theme);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(c.primary),
                Background::Color(c.surface_alt),
            ),
            width: 4.0,
            border: solid_border(Color::TRANSPARENT, 0.0, 2.0),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                width: 12,
                border_radius: radius(3.0),
            },
            background: Background::Color(c.primary),
            border_width: 0.0,
            border_color: c.primary,
        },
    }
}

// ---------------------------------------------------------------------------
// Text styles
// ---------------------------------------------------------------------------

fn tstyle(color: Color) -> text::Style {
    text::Style { color: Some(color) }
}

pub fn text_primary(theme: &Theme) -> text::Style {
    tstyle(colors(theme).text)
}

pub fn text_muted(theme: &Theme) -> text::Style {
    tstyle(colors(theme).muted)
}

pub fn text_faint(theme: &Theme) -> text::Style {
    tstyle(colors(theme).faint)
}

pub fn text_accent(theme: &Theme) -> text::Style {
    tstyle(colors(theme).primary)
}

pub fn text_success(theme: &Theme) -> text::Style {
    tstyle(colors(theme).success)
}

pub fn text_danger(theme: &Theme) -> text::Style {
    tstyle(colors(theme).danger)
}

pub fn text_warning(theme: &Theme) -> text::Style {
    tstyle(colors(theme).warning)
}

pub fn text_sidebar(theme: &Theme) -> text::Style {
    tstyle(colors(theme).sidebar_text)
}

pub fn text_sidebar_muted(theme: &Theme) -> text::Style {
    tstyle(colors(theme).sidebar_muted)
}

pub fn text_brand(theme: &Theme) -> text::Style {
    tstyle(colors(theme).primary)
}

pub fn text_on_dark(theme: &Theme) -> text::Style {
    let _ = theme;
    tstyle(rgb(0xFF, 0xFF, 0xFF))
}

pub fn text_badge(theme: &Theme, level: Badge) -> text::Style {
    tstyle(badge_text(theme, level))
}

// ---------------------------------------------------------------------------
// Color helpers
// ---------------------------------------------------------------------------

fn fade(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_template_is_valid_toml() {
        let _: toml::Table = toml::from_str(DEFAULT_THEME_TOML).unwrap();
    }

    #[test]
    fn saves_zoom_alongside_colors() {
        let dir = std::env::temp_dir().join(format!("ledger-prefs-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prefs.toml");
        std::fs::write(&path, "[colors]\nprimary = \"#FF0000\"\n").unwrap();

        save_zoom(150, &path).unwrap();
        let table = theme_file::load_table(&path).unwrap();
        assert_eq!(
            table.get("zoom").and_then(toml::Value::as_integer),
            Some(150)
        );
        assert_eq!(
            table
                .get("colors")
                .and_then(toml::Value::as_table)
                .and_then(|c| c.get("primary"))
                .and_then(toml::Value::as_str),
            Some("#FF0000")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reloads_prefs_toml() {
        let dir = std::env::temp_dir().join(format!("ledger-prefs-reload-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prefs.toml");
        std::fs::write(
            &path,
            "zoom = 150\n[colors]\nprimary = \"#FF0000\"\nbg = \"#000000\"\n",
        )
        .unwrap();

        reload_theme_from_disk(&path).unwrap();
        let cfg = current_theme_config();
        assert_eq!(cfg.zoom, 150);
        assert_eq!(cfg.colors.primary, Color::from_rgb8(0xFF, 0, 0));
        assert_eq!(cfg.colors.bg, Color::from_rgb8(0, 0, 0));
        let _ = std::fs::remove_dir_all(&dir);
        reset_theme();
    }
}
