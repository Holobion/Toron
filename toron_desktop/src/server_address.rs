use std::fmt;
use thiserror::Error;
use url::{Host, Url};

/// The reason a text is not the address of a Toron server.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ServerAddressError {
    #[error("the server address is empty")]
    Empty,
    #[error("the server address is not a valid http(s) address")]
    Invalid,
    #[error("the server address must not contain a user name or a password")]
    ContainsCredentials,
    #[error("the server address must use https, except on this computer")]
    Insecure,
}

/// The origin (`scheme://host[:port]`) of a Toron server. It uses HTTPS, or HTTP on this computer
/// only: web engines refuse the local database to other plain HTTP pages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerAddress(String);

impl ServerAddress {
    /// Reads an address typed by the user. The scheme may be left out, and anything after the host
    /// and port is ignored.
    ///
    /// Returns a [`ServerAddressError`] when the text is not an acceptable address.
    pub fn parse(input: &str) -> Result<Self, ServerAddressError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(ServerAddressError::Empty);
        }
        let url = if input.contains("://") {
            parse_url(input)?
        } else {
            let secure = parse_url(&format!("https://{input}"))?;
            if is_this_computer(&secure) {
                parse_url(&format!("http://{input}"))?
            } else {
                secure
            }
        };
        if !url.username().is_empty() || url.password().is_some() {
            return Err(ServerAddressError::ContainsCredentials);
        }
        match url.scheme() {
            "https" => {}
            "http" if is_this_computer(&url) => {}
            "http" => return Err(ServerAddressError::Insecure),
            _ => return Err(ServerAddressError::Invalid),
        }
        Ok(Self(url.origin().ascii_serialization()))
    }

    /// Returns the address, without a trailing slash.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns whether `url` is a page of this server.
    pub fn serves(&self, url: &str) -> bool {
        Url::parse(url).is_ok_and(|url| url.origin().ascii_serialization() == self.0)
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn parse_url(text: &str) -> Result<Url, ServerAddressError> {
    Url::parse(text)
        .ok()
        .filter(Url::has_host)
        .ok_or(ServerAddressError::Invalid)
}

fn is_this_computer(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(domain)) => domain == "localhost",
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(input: &str) -> Result<String, ServerAddressError> {
        ServerAddress::parse(input).map(|address| address.to_string())
    }

    #[test]
    fn keeps_only_the_origin() {
        for input in [
            "https://toron.example.com",
            "  https://toron.example.com/  ",
            "https://Toron.Example.com:443/connexion?next=1#top",
            "toron.example.com",
        ] {
            assert_eq!(parsed(input).as_deref(), Ok("https://toron.example.com"));
        }
        assert_eq!(
            parsed("toron.example.com:8443").as_deref(),
            Ok("https://toron.example.com:8443")
        );
    }

    #[test]
    fn allows_plain_http_on_this_computer_only() {
        assert_eq!(
            parsed("localhost:8000").as_deref(),
            Ok("http://localhost:8000")
        );
        assert_eq!(
            parsed("http://127.0.0.1:8000").as_deref(),
            Ok("http://127.0.0.1:8000")
        );
        assert_eq!(parsed("[::1]:8000").as_deref(), Ok("http://[::1]:8000"));
        for input in [
            "http://192.168.1.10:8000",
            "http://toron.example.com",
            "http://localhost.example.com",
        ] {
            assert_eq!(parsed(input), Err(ServerAddressError::Insecure), "{input}");
        }
    }

    #[test]
    fn refuses_what_is_not_a_server() {
        assert_eq!(parsed("  "), Err(ServerAddressError::Empty));
        for input in ["https://", "two words", "file:///etc/passwd", "ftp://host"] {
            assert_eq!(parsed(input), Err(ServerAddressError::Invalid), "{input}");
        }
        assert_eq!(
            parsed("https://user:secret@example.com"),
            Err(ServerAddressError::ContainsCredentials)
        );
    }

    #[test]
    fn serves_its_own_pages_only() {
        let address = ServerAddress::parse("https://toron.example.com").expect("valid");
        assert!(address.serves("https://toron.example.com/tasks/1"));
        for url in [
            "http://toron.example.com/",
            "https://toron.example.com:8443/",
            "https://toron.example.com.evil.test/",
            "https://toron.example.com@evil.test/",
            "about:blank",
        ] {
            assert!(!address.serves(url), "{url}");
        }
    }
}
