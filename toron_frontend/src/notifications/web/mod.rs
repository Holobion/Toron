//! The browser APIs behind the reminders: notifications, page visibility and locks between tabs.

mod notification;
mod page;
mod page_claim;

pub use notification::{current_access, request_access, show_notification};
pub use page::{is_page_visible, random_up_to};
pub use page_claim::claim_for_this_page;
