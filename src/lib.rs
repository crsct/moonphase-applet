pub mod app;
pub mod locale;
pub mod moon;

rust_i18n::i18n!("src/locales", fallback = "en");

/// Run the applet inside the COSMIC panel.
///
/// # Errors
/// If the iced/wayland runtime fails to start.
pub fn run() -> cosmic::iced::Result {
    cosmic::applet::run::<app::Moonphase>(())
}
