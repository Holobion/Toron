/// Whether this browser lets the app show notifications.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotificationAccess {
    /// The user has not been asked yet.
    Undecided,
    Granted,
    /// Refused by the user; only the settings of the browser can change it.
    Denied,
    /// This browser, or an address without HTTPS, cannot show them.
    Unavailable,
}
