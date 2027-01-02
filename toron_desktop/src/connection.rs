use crate::{
    server_address::{ServerAddress, ServerAddressError},
    server_probe::ProbeError,
};

/// Something that happened in the window.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    /// The application starts.
    Started,
    /// The user typed a server address.
    AddressSubmitted(String),
    /// The user wants to try the current server again.
    RetryRequested,
    /// The user wants to reload the pages of the current server.
    ReloadRequested,
    /// The user wants to use another server.
    ChangeRequested,
    /// The user keeps the current server after all.
    ChangeCancelled,
    /// A server check ended.
    Probed {
        attempt: u64,
        result: Result<(), ProbeError>,
    },
}

/// Something the window has to do.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    /// Show one of the application's own pages. Open server pages are kept behind it.
    Show(LocalView),
    /// Show the open server pages again, as the user left them.
    ReturnToServer,
    /// Check a server, then report [`Event::Probed`] with the same attempt number.
    Probe { attempt: u64, server: ServerAddress },
    /// Remember the server for the next start.
    Save(ServerAddress),
    /// Load the pages of the server, in place of those already open.
    Open(ServerAddress),
}

/// The reason the address form is shown again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormError {
    Address(ServerAddressError),
    Server(ProbeError),
}

/// A page of the application itself, shown while no server is open.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LocalView {
    /// The server address form.
    Form {
        address: String,
        error: Option<FormError>,
        can_cancel: bool,
    },
    /// A server check is running.
    Connecting { server: ServerAddress },
    /// The current server cannot be opened.
    Unavailable {
        server: ServerAddress,
        reason: ProbeError,
    },
}

#[derive(Clone, Debug)]
struct Check {
    attempt: u64,
    server: ServerAddress,
    is_new: bool,
}

/// Decides what the window shows: the address form, a server check or the server. It does no input
/// or output itself: it turns each [`Event`] into the [`Effect`]s to carry out.
#[derive(Debug)]
pub struct Connection {
    current: Option<ServerAddress>,
    check: Option<Check>,
    last_attempt: u64,
    is_open: bool,
}

impl Connection {
    /// Starts with the server remembered from the previous run, if any.
    pub fn new(current: Option<ServerAddress>) -> Self {
        Self {
            current,
            check: None,
            last_attempt: 0,
            is_open: false,
        }
    }

    /// Returns what to do after `event`.
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::ReloadRequested if self.is_open => {
                let mut effects = vec![Effect::ReturnToServer];
                if let Some(server) = self.current.clone() {
                    effects.push(self.probe(server, false));
                }
                effects
            }
            Event::ChangeCancelled if self.is_open => {
                self.check = None;
                vec![Effect::ReturnToServer]
            }
            Event::Started
            | Event::RetryRequested
            | Event::ReloadRequested
            | Event::ChangeCancelled => match self.current.clone() {
                Some(server) => self.start_check(server, false),
                None => vec![self.form(String::new(), None)],
            },
            Event::ChangeRequested => {
                self.check = None;
                let address = self
                    .current
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                vec![self.form(address, None)]
            }
            Event::AddressSubmitted(text) => match ServerAddress::parse(&text) {
                Ok(server) => self.start_check(server, true),
                Err(error) => vec![self.form(text, Some(FormError::Address(error)))],
            },
            Event::Probed { attempt, result } => self.finish_check(attempt, result),
        }
    }

    fn start_check(&mut self, server: ServerAddress, is_new: bool) -> Vec<Effect> {
        vec![
            Effect::Show(LocalView::Connecting {
                server: server.clone(),
            }),
            self.probe(server, is_new),
        ]
    }

    fn probe(&mut self, server: ServerAddress, is_new: bool) -> Effect {
        self.last_attempt += 1;
        self.check = Some(Check {
            attempt: self.last_attempt,
            server: server.clone(),
            is_new,
        });
        Effect::Probe {
            attempt: self.last_attempt,
            server,
        }
    }

    fn finish_check(&mut self, attempt: u64, result: Result<(), ProbeError>) -> Vec<Effect> {
        let Some(check) = self.check.take_if(|check| check.attempt == attempt) else {
            return Vec::new();
        };
        self.is_open |= result.is_ok();
        match result {
            Ok(()) if check.is_new => {
                self.current = Some(check.server.clone());
                vec![
                    Effect::Save(check.server.clone()),
                    Effect::Open(check.server),
                ]
            }
            Ok(()) => vec![Effect::Open(check.server)],
            Err(reason) if check.is_new => {
                vec![self.form(check.server.to_string(), Some(FormError::Server(reason)))]
            }
            Err(_) if self.is_open => Vec::new(),
            Err(reason) => vec![Effect::Show(LocalView::Unavailable {
                server: check.server,
                reason,
            })],
        }
    }

    fn form(&self, address: String, error: Option<FormError>) -> Effect {
        Effect::Show(LocalView::Form {
            address,
            error,
            can_cancel: self.current.is_some(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(address: &str) -> ServerAddress {
        ServerAddress::parse(address).expect("valid address")
    }

    fn submitted(address: &str) -> Event {
        Event::AddressSubmitted(address.to_owned())
    }

    fn probed(attempt: u64, result: Result<(), ProbeError>) -> Event {
        Event::Probed { attempt, result }
    }

    #[test]
    fn the_first_start_asks_for_a_server_then_remembers_it() {
        let mut connection = Connection::new(None);
        assert_eq!(
            connection.handle(Event::Started),
            [Effect::Show(LocalView::Form {
                address: String::new(),
                error: None,
                can_cancel: false
            })]
        );
        let one = server("https://one.example.com");
        assert_eq!(
            connection.handle(submitted("one.example.com")),
            [
                Effect::Show(LocalView::Connecting {
                    server: one.clone()
                }),
                Effect::Probe {
                    attempt: 1,
                    server: one.clone()
                }
            ]
        );
        assert_eq!(
            connection.handle(probed(1, Ok(()))),
            [Effect::Save(one.clone()), Effect::Open(one)]
        );
    }

    #[test]
    fn a_refused_address_comes_back_in_the_form() {
        let mut connection = Connection::new(None);
        assert_eq!(
            connection.handle(submitted("http://example.com")),
            [Effect::Show(LocalView::Form {
                address: "http://example.com".to_owned(),
                error: Some(FormError::Address(ServerAddressError::Insecure)),
                can_cancel: false
            })]
        );
        connection.handle(submitted("example.com"));
        assert_eq!(
            connection.handle(probed(1, Err(ProbeError::NotToron))),
            [Effect::Show(LocalView::Form {
                address: "https://example.com".to_owned(),
                error: Some(FormError::Server(ProbeError::NotToron)),
                can_cancel: false
            })]
        );
    }

    #[test]
    fn an_unavailable_server_can_be_tried_again() {
        let one = server("https://one.example.com");
        let mut connection = Connection::new(Some(one.clone()));
        connection.handle(Event::Started);
        assert_eq!(
            connection.handle(probed(1, Err(ProbeError::Unreachable))),
            [Effect::Show(LocalView::Unavailable {
                server: one.clone(),
                reason: ProbeError::Unreachable
            })]
        );
        connection.handle(Event::RetryRequested);
        assert_eq!(
            connection.handle(probed(2, Ok(()))),
            [Effect::Open(one)],
            "an already saved server is not saved again"
        );
    }

    #[test]
    fn a_failed_change_keeps_the_current_server() {
        let one = server("https://one.example.com");
        let mut connection = Connection::new(Some(one.clone()));
        connection.handle(Event::ChangeRequested);
        connection.handle(submitted("two.example.com"));
        connection.handle(probed(1, Err(ProbeError::Unreachable)));
        connection.handle(Event::ChangeCancelled);
        assert_eq!(connection.handle(probed(2, Ok(()))), [Effect::Open(one)]);
    }

    fn opened(address: &str) -> Connection {
        let mut connection = Connection::new(Some(server(address)));
        connection.handle(Event::Started);
        connection.handle(probed(1, Ok(())));
        connection
    }

    #[test]
    fn a_reload_keeps_the_open_pages_until_the_server_answers() {
        let one = server("https://one.example.com");
        let mut connection = opened("https://one.example.com");
        for (attempt, result, effects) in [
            (2, Err(ProbeError::Unreachable), vec![]),
            (3, Ok(()), vec![Effect::Open(one.clone())]),
        ] {
            assert_eq!(
                connection.handle(Event::ReloadRequested),
                [
                    Effect::ReturnToServer,
                    Effect::Probe {
                        attempt,
                        server: one.clone()
                    }
                ]
            );
            assert_eq!(connection.handle(probed(attempt, result)), effects);
        }
    }

    #[test]
    fn cancelling_a_change_returns_to_the_open_pages() {
        let mut connection = opened("https://one.example.com");
        connection.handle(Event::ChangeRequested);
        connection.handle(submitted("two.example.com"));
        assert_eq!(
            connection.handle(Event::ChangeCancelled),
            [Effect::ReturnToServer]
        );
        assert_eq!(connection.handle(probed(2, Ok(()))), []);
    }

    #[test]
    fn late_answers_are_ignored() {
        let mut connection = Connection::new(Some(server("https://one.example.com")));
        connection.handle(Event::Started);
        connection.handle(Event::ChangeRequested);
        assert_eq!(connection.handle(probed(1, Ok(()))), []);
        connection.handle(submitted("two.example.com"));
        assert_eq!(connection.handle(probed(1, Ok(()))), []);
    }
}
