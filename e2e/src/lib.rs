//! End-to-end test harness for Toron: starts the backend, the frontend dev server and a
//! browser driver, and hands tests a ready-to-use WebDriver session.

pub mod account;
pub mod app;
pub mod backend_server;
pub mod browser;
pub mod clock;
pub mod config;
pub mod dev_server;
pub mod devices;
pub mod error;
pub mod network;
pub mod notifications;
pub mod page;
pub mod process;
pub mod readiness;

pub use app::TestApp;
pub use error::E2eError;
