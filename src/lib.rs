//! Ledger — a polished desktop accounting & invoicing application.
//!
//! The crate is split into a reusable domain layer ([`models`], [`db`],
//! [`pdf`], [`utils`]) and an iced-based presentation layer ([`app`], [`ui`]).

pub mod app;
pub mod db;
pub mod models;
pub mod pdf;
pub mod ui;
pub mod util;
pub mod utils;

/// Boots the graphical application.
pub fn run() -> iced::Result {
    #[cfg(target_os = "linux")]
    prepare_desktop_environment();
    app::App::run()
}

/// Point xkbcommon at keyboard data when the host keeps it outside the usual
/// search path (notably NixOS). This is harmless everywhere else.
#[cfg(target_os = "linux")]
fn prepare_desktop_environment() {
    install_desktop_library_hint();

    if std::env::var_os("XKB_CONFIG_ROOT").is_some() {
        return;
    }
    if std::path::Path::new("/usr/share/X11/xkb").exists() {
        return;
    }
    let Ok(entries) = std::fs::read_dir("/nix/store") else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().contains("-xkeyboard-config-") {
            let path = entry.path().join("share/X11/xkb");
            if path.exists() {
                std::env::set_var("XKB_CONFIG_ROOT", path);
                return;
            }
        }
    }
}

/// Replace winit's opaque library-loading panic with instructions the user can
/// act on. The original panic still prints afterwards for bug reports.
#[cfg(target_os = "linux")]
fn install_desktop_library_hint() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = format!("{info}");
        if message.contains("XKBNotFound") || message.contains("NoWaylandLib") {
            eprintln!(
                "\nLedger could not load the desktop libraries it needs.\n\
                 \n\
                 On NixOS, run the packaged launcher (`./ledger`), or install\n\
                 with the flake: `nix run github:yashsio/ledger`.\n\
                 \n\
                 On other distributions install the missing packages:\n\
                 \x20 Debian/Ubuntu: sudo apt install libxkbcommon0 libwayland-client0\n\
                 \x20 Fedora:        sudo dnf install libxkbcommon wayland\n\
                 \x20 Arch:          sudo pacman -S libxkbcommon wayland\n"
            );
        }
        default_hook(info);
    }));
}
