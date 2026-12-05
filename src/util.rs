//! Small persistence helpers mirroring `zoom-ref.rs` (`crate::util::*`).

/// Load persisted UI zoom percent. Defaults to 115; `theme::reload_theme_from_disk`
/// has already applied `prefs.toml`, and `theme::zoom_percent` is clamped 80..=300.
pub fn load_zoom() -> u16 {
    crate::ui::theme::zoom_percent()
}

/// Persist UI zoom percent alongside theme settings and update the in-memory
/// scale. Mirrors `crate::util::save_zoom` in zoom-ref.rs; ledger keeps zoom in
/// `prefs.toml`, so it reuses `crate::ui::theme::save_zoom`.
pub fn save_zoom(zoom: u16) {
    let zoom = zoom.clamp(80, 300);
    let _ = crate::ui::theme::save_zoom(zoom, crate::ui::theme::theme_path());
    crate::ui::theme::set_zoom(zoom);
}
