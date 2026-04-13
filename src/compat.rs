/// Compatibility layer: re-exports ratatui types from the appropriate crate
/// depending on whether we're building for terminal (tui) or browser (web).

#[cfg(feature = "tui")]
pub use ratatui::*;

#[cfg(feature = "web")]
pub use ratzilla::ratatui::*;
