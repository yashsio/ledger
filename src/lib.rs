//! Ledger — a polished desktop accounting & invoicing application.
//!
//! The crate is split into a reusable domain layer ([`models`], [`db`],
//! [`pdf`], [`utils`]) and an iced-based presentation layer ([`app`], [`ui`]).

pub mod app;
pub mod db;
pub mod models;
pub mod pdf;
pub mod ui;
pub mod utils;

/// Boots the graphical application.
pub fn run() -> iced::Result {
    app::App::run()
}
