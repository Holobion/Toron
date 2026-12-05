//! Structured logging setup.

use std::io::IsTerminal;

use crate::config::LogFilter;

/// Installs the global `tracing` subscriber, writing structured logs filtered by `filter`
/// to standard output, with colours only when it is a terminal.
pub fn init(filter: &LogFilter) {
    tracing_subscriber::fmt()
        .with_env_filter(filter.to_env_filter())
        .with_target(true)
        .with_ansi(std::io::stdout().is_terminal())
        .init();
}
