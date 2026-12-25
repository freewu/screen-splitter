pub mod app;
pub mod config;
pub mod layout;
pub mod model;
pub mod platform;

/// Application version.
///
/// Release builds override it through the `SCREEN_SPLITTER_VERSION` build-time
/// env var (see `justfile`); otherwise the crate version from `Cargo.toml` is
/// used.
pub const VERSION: &str = match option_env!("SCREEN_SPLITTER_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
