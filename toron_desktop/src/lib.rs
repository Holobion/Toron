//! The Toron desktop application: a window on the web frontend of the user's own server.

mod connection;
mod instance_lock;
mod ipc;
mod labels;
mod local_page;
mod server_address;
mod server_probe;
mod settings;
mod startup_error;
mod window;

pub use connection::{Connection, Effect, Event, FormError, LocalView};
pub use instance_lock::{InstanceLock, InstanceLockError};
pub use server_address::{ServerAddress, ServerAddressError};
pub use server_probe::{ProbeError, probe};
pub use settings::{SettingsError, SettingsStore};
pub use startup_error::{StartupError, show_startup_error};
pub use window::{WindowError, run};
