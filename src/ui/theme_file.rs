//! `prefs.toml` support.
//!
//! Ledger reads `<data_dir>/prefs.toml`. The stable schema is:
//! `zoom = 115` plus `[colors]` tokens. Unknown keys are ignored.
//! Colors accept `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `rgb(...)`,
//! `rgba(...)`, `transparent`, `black`, `white`, or `{ r=, g=, b=, a= }`.

use std::path::PathBuf;

use iced::Color;

use super::theme::Colors;

pub fn theme_path() -> PathBuf {
    crate::app::App::data_dir().join("prefs.toml")
}

pub fn load_table(path: &std::path::Path) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str::<toml::Table>(&text).map_err(|e| e.to_string())
}

pub fn section(raw: &toml::Table, name: &str) -> Option<toml::Table> {
    raw.get(name).and_then(toml::Value::as_table).cloned()
}

pub fn apply_color(out: &mut Color, table: &toml::Table, keys: &[&str]) {
    for key in keys {
        if let Some(v) = table.get(*key).and_then(color_value) {
            *out = v;
        }
    }
}

pub fn color_value(v: &toml::Value) -> Option<Color> {
    match v {
        toml::Value::String(s) => parse_color(s),
        toml::Value::Table(t) => color_from_table(t),
        _ => None,
    }
}

pub fn parse_color(s: &str) -> Option<Color> {
    let s = s.trim();
    let lower = s.to_ascii_lowercase();

    if lower == "transparent" || lower == "none" {
        return Some(Color::TRANSPARENT);
    }
    if lower == "black" {
        return Some(Color::BLACK);
    }
    if lower == "white" {
        return Some(Color::WHITE);
    }

    if let Some(c) = parse_rgb_fn(&lower) {
        return Some(c);
    }

    let hex = lower
        .strip_prefix('#')
        .or_else(|| lower.strip_prefix("0x"))?;

    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            Some(Color::from_rgb8(r, g, b))
        }
        4 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            let a = u8::from_str_radix(&hex[3..4].repeat(2), 16).ok()?;
            Some(Color::from_rgba8(r, g, b, a as f32 / 255.0))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color::from_rgb8(r, g, b))
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Color::from_rgba8(r, g, b, a as f32 / 255.0))
        }
        _ => None,
    }
}

fn parse_rgb_fn(s: &str) -> Option<Color> {
    let (name, rest) = s.split_once('(')?;
    let inside = rest.strip_suffix(')')?;
    let (is_rgba, body) = match name.trim() {
        "rgb" => (false, inside),
        "rgba" => (true, inside),
        _ => return None,
    };
    let parts: Vec<&str> = body
        .split([',', ' '])
        .filter(|p| !p.is_empty() && *p != "/")
        .collect();
    if parts.len() < 3 {
        return None;
    }
    let parse_channel = |p: &str| -> Option<u8> {
        let p = p.trim();
        if let Some(pct) = p.strip_suffix('%') {
            let f: f32 = pct.trim().parse().ok()?;
            Some(((f / 100.0) * 255.0).round().clamp(0.0, 255.0) as u8)
        } else {
            p.parse::<u8>().ok()
        }
    };
    let r = parse_channel(parts[0])?;
    let g = parse_channel(parts[1])?;
    let b = parse_channel(parts[2])?;
    let a = if is_rgba && parts.len() >= 4 {
        let p = parts[3].trim();
        if let Some(pct) = p.strip_suffix('%') {
            pct.trim().parse::<f32>().ok()? / 100.0
        } else {
            p.parse::<f32>().ok()?
        }
    } else {
        1.0
    };
    Some(Color::from_rgba8(r, g, b, a.clamp(0.0, 1.0)))
}

fn color_from_table(t: &toml::Table) -> Option<Color> {
    let r = get_u8(t, "r").or_else(|| get_u8(t, "red"))?;
    let g = get_u8(t, "g").or_else(|| get_u8(t, "green"))?;
    let b = get_u8(t, "b").or_else(|| get_u8(t, "blue"))?;
    let a = get_f32(t, "a")
        .or_else(|| get_f32(t, "alpha"))
        .unwrap_or(1.0);
    Some(Color::from_rgba8(r, g, b, a))
}

fn get_u8(t: &toml::Table, key: &str) -> Option<u8> {
    let v = t.get(key)?;
    if let Some(i) = v.as_integer() {
        return u8::try_from(i).ok();
    }
    v.as_float().and_then(|f| u8::try_from(f as i64).ok())
}

fn get_f32(t: &toml::Table, key: &str) -> Option<f32> {
    let v = t.get(key)?;
    v.as_float()
        .map(|f| f as f32)
        .or_else(|| v.as_integer().map(|i| i as f32))
}

pub fn apply_colors(c: &mut Colors, t: &toml::Table) {
    apply_color(&mut c.bg, t, &["bg", "background"]);
    apply_color(&mut c.surface, t, &["surface"]);
    apply_color(&mut c.surface_alt, t, &["surface_alt", "raised"]);
    apply_color(
        &mut c.input_bg,
        t,
        &["input_bg", "input_background", "sunk"],
    );
    apply_color(&mut c.sidebar, t, &["sidebar", "sidebar_bg"]);
    apply_color(&mut c.sidebar_text, t, &["sidebar_text"]);
    apply_color(&mut c.sidebar_muted, t, &["sidebar_muted"]);
    apply_color(&mut c.sidebar_active, t, &["sidebar_active"]);
    apply_color(&mut c.border, t, &["border"]);
    apply_color(&mut c.border_hi, t, &["border_hi", "border_highlight"]);
    apply_color(&mut c.text, t, &["text", "fg"]);
    apply_color(&mut c.muted, t, &["muted", "dim"]);
    apply_color(&mut c.faint, t, &["faint"]);
    apply_color(&mut c.primary, t, &["primary", "accent"]);
    apply_color(
        &mut c.primary_hi,
        t,
        &["primary_hi", "accent_hi", "primary_highlight"],
    );
    apply_color(
        &mut c.primary_text,
        t,
        &["primary_text", "accent_dark", "accent_text"],
    );
    apply_color(&mut c.primary_soft, t, &["primary_soft", "accent_soft"]);
    apply_color(&mut c.success, t, &["success", "green"]);
    apply_color(&mut c.success_soft, t, &["success_soft"]);
    apply_color(&mut c.warning, t, &["warning", "amber"]);
    apply_color(&mut c.warning_soft, t, &["warning_soft"]);
    apply_color(&mut c.danger, t, &["danger", "red"]);
    apply_color(&mut c.danger_soft, t, &["danger_soft"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb_colors() {
        assert_eq!(
            parse_color("#F5A524"),
            Some(Color::from_rgb8(0xF5, 0xA5, 0x24))
        );
        assert_eq!(
            parse_color("#F5A52428"),
            Some(Color::from_rgba8(0xF5, 0xA5, 0x24, 0x28 as f32 / 255.0))
        );
        assert_eq!(
            parse_color("rgb(255, 165, 36)"),
            Some(Color::from_rgb8(255, 165, 36))
        );
        assert_eq!(
            parse_color("rgba(255, 165, 36, 0.5)"),
            Some(Color::from_rgba8(255, 165, 36, 0.5))
        );
        assert_eq!(parse_color("transparent"), Some(Color::TRANSPARENT));
        assert_eq!(
            parse_color("#abc"),
            Some(Color::from_rgb8(0xAA, 0xBB, 0xCC))
        );
    }
}
