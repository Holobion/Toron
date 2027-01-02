use crate::connection::Event;
use serde::Deserialize;

/// A message of the application's own page. Pages of a server have no channel to the application.
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum PageMessage {
    /// The page is loaded and waits for its content.
    Ready,
    /// The address form was sent.
    Submit { address: String },
    /// The retry button was pressed.
    Retry,
    /// The button to use another server was pressed.
    Change,
    /// The cancel button of the form was pressed.
    Cancel,
}

impl PageMessage {
    /// Reads a message, or returns `None` when it is not one the page can send.
    pub fn parse(json: &str) -> Option<Self> {
        serde_json::from_str(json).ok()
    }

    /// Returns what the user asked for, or `None` when the page only says it is loaded.
    pub fn into_event(self) -> Option<Event> {
        match self {
            Self::Ready => None,
            Self::Submit { address } => Some(Event::AddressSubmitted(address)),
            Self::Retry => Some(Event::RetryRequested),
            Self::Change => Some(Event::ChangeRequested),
            Self::Cancel => Some(Event::ChangeCancelled),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_messages_only() {
        assert_eq!(
            PageMessage::parse(r#"{"type":"submit","address":"a"}"#)
                .and_then(PageMessage::into_event),
            Some(Event::AddressSubmitted("a".to_owned()))
        );
        assert_eq!(
            PageMessage::parse(r#"{"type":"ready"}"#),
            Some(PageMessage::Ready)
        );
        for json in ["", "{}", r#"{"type":"quit"}"#, r#"{"type":"submit"}"#] {
            assert_eq!(PageMessage::parse(json), None, "{json}");
        }
    }
}
