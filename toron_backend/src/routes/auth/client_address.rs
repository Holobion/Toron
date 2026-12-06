use std::net::{IpAddr, SocketAddr};

use axum::{extract::ConnectInfo, http::request::Parts};

/// Header the reverse proxy (Nginx) sets to the address of the client it serves.
const REAL_IP_HEADER: &str = "x-real-ip";

/// Address a request comes from, used as the rate limiting key.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ClientAddress {
    Ip(IpAddr),
    /// No address is known (no socket information, e.g. in tests); all such requests share one
    /// limit.
    Unknown,
}

impl ClientAddress {
    /// Reads the address of the request: from `X-Real-IP` when `trust_proxy_headers` is set
    /// (the backend is only reachable through the proxy), from the socket otherwise.
    pub fn of(parts: &Parts, trust_proxy_headers: bool) -> Self {
        let forwarded = trust_proxy_headers
            .then(|| parts.headers.get(REAL_IP_HEADER))
            .flatten()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<IpAddr>().ok());
        let socket = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip());
        forwarded.or(socket).map_or(Self::Unknown, Self::Ip)
    }
}

#[cfg(test)]
mod tests {
    use axum::http::Request;

    use super::*;

    fn parts(real_ip: Option<&str>, socket: Option<&str>) -> Parts {
        let mut builder = Request::builder();
        if let Some(ip) = real_ip {
            builder = builder.header(REAL_IP_HEADER, ip);
        }
        let mut request = builder.body(()).expect("request");
        if let Some(socket) = socket {
            request
                .extensions_mut()
                .insert(ConnectInfo(socket.parse::<SocketAddr>().expect("socket")));
        }
        request.into_parts().0
    }

    fn ip(raw: &str) -> ClientAddress {
        ClientAddress::Ip(raw.parse().expect("ip"))
    }

    #[test]
    fn uses_the_socket_unless_proxy_headers_are_trusted() {
        let request = parts(Some("203.0.113.7"), Some("10.0.0.2:5000"));
        assert_eq!(ClientAddress::of(&request, false), ip("10.0.0.2"));
        assert_eq!(ClientAddress::of(&request, true), ip("203.0.113.7"));
    }

    #[test]
    fn falls_back_when_the_header_is_missing_or_invalid() {
        assert_eq!(
            ClientAddress::of(&parts(Some("not an ip"), Some("10.0.0.2:5000")), true),
            ip("10.0.0.2")
        );
        assert_eq!(
            ClientAddress::of(&parts(None, None), true),
            ClientAddress::Unknown
        );
    }
}
