#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> iced::Result {
    // On Linux, prefer the Vulkan backend. The GL/EGL backend can panic during
    // initialization on some drivers/sessions (khronos-egl `get_platform_display`
    // returning `None`), so default to Vulkan unless the user overrides it.
    #[cfg(target_os = "linux")]
    if std::env::var("WGPU_BACKEND").is_err() {
        std::env::set_var("WGPU_BACKEND", "vulkan");
    }
    ledger::run()
}
