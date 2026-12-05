use super::*;

#[derive(Clone)]
pub(super) struct Identity {
    pub(super) local: bool,
    pub(super) capabilities: Vec<Capability>,
}
impl Identity {
    pub(super) fn require(&self, c: Capability) -> Result<()> {
        if self.capabilities.contains(&c) {
            Ok(())
        } else {
            Err(Error::new(ErrorCode::Forbidden, "Capability denied"))
        }
    }
    pub(super) fn local(&self) -> Result<()> {
        if self.local {
            Ok(())
        } else {
            Err(Error::new(
                ErrorCode::Forbidden,
                "This operation requires a local administrator",
            ))
        }
    }
}

pub(super) fn token(h: &HeaderMap) -> Result<Option<String>> {
    match h.get("authorization") {
        None => Ok(None),
        Some(v) => {
            let s = v
                .to_str()
                .map_err(|_| Error::new(ErrorCode::Unauthorized, "Invalid credential"))?;
            let t = s
                .strip_prefix("Bearer ")
                .filter(|t| !t.is_empty())
                .ok_or_else(|| Error::new(ErrorCode::Unauthorized, "Invalid credential"))?;
            Ok(Some(t.to_string()))
        }
    }
}
const FORWARDED_FOR: &str = "x-webdeck-forwarded-for";
const FORWARDED_HOST: &str = "x-webdeck-forwarded-host";

fn normalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(address) => address.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        IpAddr::V4(_) => ip,
    }
}

pub(super) fn forwarded_ip(h: &HeaderMap, peer: IpAddr) -> Result<IpAddr> {
    if !peer.is_loopback() {
        return Ok(peer);
    }
    let Some(value) = h.get(FORWARDED_FOR) else {
        return Ok(peer);
    };
    let value = value.to_str().map_err(|_| Error::invalid())?.trim();
    if value.is_empty() || value.contains(',') {
        return Err(Error::new(ErrorCode::Forbidden, "Invalid forwarded peer"));
    }
    let ip = value
        .parse::<IpAddr>()
        .map_err(|_| Error::new(ErrorCode::Forbidden, "Invalid forwarded peer"))?;
    Ok(normalize_ip(ip))
}

fn parse_authority(value: &str) -> Result<reqwest::Url> {
    reqwest::Url::parse(&format!("http://{value}")).map_err(|_| Error::invalid())
}

fn clean_authority(url: &reqwest::Url) -> bool {
    url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
}

pub(super) fn authority(
    h: &HeaderMap,
    peer: IpAddr,
    port: u16,
    method: &axum::http::Method,
) -> Result<()> {
    let host = h
        .get("host")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| Error::new(ErrorCode::Forbidden, "Invalid host"))?;
    let parsed = parse_authority(host)?;
    let host_name = parsed.host_str().unwrap_or("").trim_matches(['[', ']']);
    let valid = host_name
        .parse::<IpAddr>()
        .is_ok_and(|a| !peer.is_loopback() || a.is_loopback())
        || (host_name == "localhost" && peer.is_loopback());
    if parsed.port_or_known_default() != Some(port) || !clean_authority(&parsed) {
        return Err(Error::new(ErrorCode::Forbidden, "Invalid server authority"));
    }
    if !valid {
        return Err(Error::new(
            ErrorCode::Forbidden,
            "Host is not an approved local address",
        ));
    }
    if peer.is_loopback() && h.contains_key(FORWARDED_FOR) {
        forwarded_ip(h, peer)?;
        let forwarded_host = h
            .get(FORWARDED_HOST)
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| Error::new(ErrorCode::Forbidden, "Invalid forwarded authority"))?;
        let forwarded = parse_authority(forwarded_host)?;
        let forwarded_name = forwarded.host_str().unwrap_or("").trim_matches(['[', ']']);
        let valid_forwarded_host =
            forwarded_name.parse::<IpAddr>().is_ok() || forwarded_name == "localhost";
        if !valid_forwarded_host || !clean_authority(&forwarded) {
            return Err(Error::new(
                ErrorCode::Forbidden,
                "Invalid forwarded authority",
            ));
        }
        if let Some(origin) = h.get("origin") {
            let origin = origin.to_str().map_err(|_| Error::invalid())?;
            let origin = reqwest::Url::parse(origin).map_err(|_| Error::invalid())?;
            if !matches!(origin.scheme(), "http" | "https")
                || !clean_authority(&origin)
                || origin.host_str() != forwarded.host_str()
                || origin.port_or_known_default() != forwarded.port_or_known_default()
            {
                return Err(Error::new(
                    ErrorCode::Forbidden,
                    "Cross-origin request denied",
                ));
            }
        } else if !matches!(
            *method,
            axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
        ) {
            return Err(Error::new(
                ErrorCode::Forbidden,
                "Forwarded origin required",
            ));
        }
        return Ok(());
    }
    if let Some(origin) = h.get("origin") {
        let o = origin.to_str().map_err(|_| Error::invalid())?;
        let o = reqwest::Url::parse(o).map_err(|_| Error::invalid())?;
        if !matches!(o.scheme(), "http" | "https")
            || !clean_authority(&o)
            || o.host_str() != parsed.host_str()
            || o.port_or_known_default() != parsed.port_or_known_default()
        {
            return Err(Error::new(
                ErrorCode::Forbidden,
                "Cross-origin request denied",
            ));
        }
    }
    Ok(())
}

pub(super) fn network_allowed(ip: IpAddr, networks: &[String]) -> bool {
    if ip.is_loopback() || networks.is_empty() {
        return true;
    }
    networks.iter().any(|n| {
        let (a, p) = n
            .split_once('/')
            .map_or((n.as_str(), None), |(a, p)| (a, Some(p)));
        let Ok(a) = a.parse::<IpAddr>() else {
            return false;
        };
        match (ip, a) {
            (IpAddr::V4(ip), IpAddr::V4(a)) => {
                let p = match p {
                    None => 32,
                    Some(value) => match value.parse::<u32>() {
                        Ok(prefix) if prefix <= 32 => prefix,
                        _ => return false,
                    },
                };
                let m = u32::MAX.checked_shl(32 - p).unwrap_or(0);
                u32::from(ip) & m == u32::from(a) & m
            }
            (IpAddr::V6(ip), IpAddr::V6(a)) => {
                let p = match p {
                    None => 128,
                    Some(value) => match value.parse::<u32>() {
                        Ok(prefix) if prefix <= 128 => prefix,
                        _ => return false,
                    },
                };
                let m = u128::MAX.checked_shl(128 - p).unwrap_or(0);
                u128::from(ip) & m == u128::from(a) & m
            }
            _ => false,
        }
    })
}
pub(super) async fn policy_identity(
    app: &App,
    peer: IpAddr,
    credential: Option<String>,
    required: bool,
) -> Result<Option<Identity>> {
    if !peer.is_loopback()
        && app
            .network
            .as_ref()
            .is_some_and(|network| !network.enabled())
    {
        return Err(Error::new(ErrorCode::Forbidden, "Phone access is disabled"));
    }
    let owner = app.clone();
    blocking(app.authorization.clone(), move || {
        if !network_allowed(
            peer,
            &owner.config.last_valid().config.settings.allowed_networks,
        ) {
            return Err(Error::new(ErrorCode::Forbidden, "Network denied"));
        }
        if !required {
            return Ok(None);
        }
        let local = peer.is_loopback();
        let capabilities = owner.sessions.authorize(credential.as_deref(), local)?;
        Ok(Some(Identity {
            local: local && credential.is_none(),
            capabilities,
        }))
    })
    .await
}

pub(super) async fn authorize(
    app: &App,
    peer: IpAddr,
    credential: Option<String>,
) -> Result<Identity> {
    policy_identity(app, peer, credential, true)
        .await?
        .ok_or_else(Error::execution)
}

pub(super) async fn guard(State(a): State<App>, mut r: Request, next: Next) -> Response {
    let result: Result<()> = async {
        let peer = r
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .ok_or_else(|| Error::new(ErrorCode::Forbidden, "Peer identity unavailable"))?
            .0;
        let client_ip = forwarded_ip(r.headers(), peer.ip())?;
        authority(r.headers(), peer.ip(), a.port, r.method())?;
        let api = r.uri().path().starts_with("/api/v2/");
        let pairing = r.method() == axum::http::Method::POST
            && matches!(
                r.uri().path(),
                "/api/v2/pairing/request" | "/api/v2/pairing/claim"
            );
        let required = (api && !pairing)
            || (r.uri().path().starts_with("/socket.io")
                && r.headers().contains_key("authorization"));
        let credential = if required { token(r.headers())? } else { None };
        let identity = policy_identity(&a, client_ip, credential, required).await?;
        if api && !pairing {
            r.extensions_mut()
                .insert(identity.ok_or_else(Error::execution)?);
        }
        Ok(())
    }
    .await;
    if let Err(e) = result {
        return e.into_response();
    }
    let mut response = next.run(r).await;
    let h = response.headers_mut();
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert("referrer-policy", "no-referrer".parse().unwrap());
    h.insert("cache-control", "no-store".parse().unwrap());
    response
}

#[cfg(test)]
mod tests {
    use super::{authority, forwarded_ip, network_allowed};
    use axum::http::{HeaderMap, Method};
    use std::net::IpAddr;

    fn headers(entries: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in entries {
            headers.insert(*name, value.parse().unwrap());
        }
        headers
    }

    fn proxied_headers(origin: Option<&'static str>, forwarded_for: &'static str) -> HeaderMap {
        let mut entries = vec![
            ("host", "127.0.0.1:5000"),
            ("x-webdeck-forwarded-for", forwarded_for),
            ("x-webdeck-forwarded-host", "127.0.0.1:5173"),
        ];
        if let Some(origin) = origin {
            entries.push(("origin", origin));
        }
        headers(&entries)
    }

    #[test]
    fn proxied_loopback_client_keeps_loopback_identity_and_authority() {
        let headers = proxied_headers(Some("http://127.0.0.1:5173"), "127.0.0.1");
        let peer: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(authority(&headers, peer, 5000, &Method::POST).is_ok());
        assert_eq!(forwarded_ip(&headers, peer).unwrap(), peer);
    }

    #[test]
    fn proxied_ipv6_loopback_authority_is_accepted() {
        let headers = headers(&[
            ("host", "127.0.0.1:5000"),
            ("x-webdeck-forwarded-for", "::1"),
            ("x-webdeck-forwarded-host", "[::1]:5173"),
            ("origin", "http://[::1]:5173"),
        ]);
        let peer: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(authority(&headers, peer, 5000, &Method::POST).is_ok());
        assert!(forwarded_ip(&headers, peer).unwrap().is_loopback());
    }

    #[test]
    fn proxied_lan_client_preserves_real_identity() {
        let headers = proxied_headers(Some("http://192.168.1.10:5173"), "192.168.1.20");
        let peer: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(authority(&headers, peer, 5000, &Method::POST).is_err());
        let mut forwarded = headers.clone();
        forwarded.insert(
            "x-webdeck-forwarded-host",
            "192.168.1.10:5173".parse().unwrap(),
        );
        assert!(authority(&forwarded, peer, 5000, &Method::POST).is_ok());
        assert_eq!(
            forwarded_ip(&forwarded, peer).unwrap(),
            "192.168.1.20".parse::<IpAddr>().unwrap()
        );
    }

    #[test]
    fn proxied_mutations_require_matching_browser_origin() {
        let peer: IpAddr = "127.0.0.1".parse().unwrap();
        for origin in [
            None,
            Some("http://evil.example:5173"),
            Some("http://127.0.0.1:5174"),
        ] {
            let headers = proxied_headers(origin, "127.0.0.1");
            assert!(authority(&headers, peer, 5000, &Method::POST).is_err());
        }
        let get_headers = proxied_headers(None, "127.0.0.1");
        assert!(authority(&get_headers, peer, 5000, &Method::GET).is_ok());
    }

    #[test]
    fn malformed_forwarded_metadata_fails_closed() {
        let peer: IpAddr = "127.0.0.1".parse().unwrap();
        for forwarded_for in ["127.0.0.1, 192.168.1.20", "", "not-an-ip"] {
            let headers = proxied_headers(Some("http://127.0.0.1:5173"), forwarded_for);
            assert!(authority(&headers, peer, 5000, &Method::POST).is_err());
            assert!(forwarded_ip(&headers, peer).is_err());
        }
        let mut headers = proxied_headers(Some("http://127.0.0.1:5173"), "127.0.0.1");
        headers.insert(
            "x-webdeck-forwarded-host",
            "rebinding.example:5173".parse().unwrap(),
        );
        assert!(authority(&headers, peer, 5000, &Method::POST).is_err());
    }

    #[test]
    fn malformed_network_prefixes_fail_closed() {
        for (ip, network) in [
            ("192.168.1.12", "192.168.1.0/33"),
            ("192.168.1.12", "192.168.1.12/nope"),
            ("2001:db8::1", "2001:db8::/129"),
            ("2001:db8::1", "2001:db8::1/nope"),
            ("192.168.1.12", "192.168.1.0/-1"),
            ("192.168.1.12", "192.168.1.0/4294967296"),
            ("192.168.1.12", "192.168.1.0/24/0"),
            ("192.168.1.12", "192.168.1.0/"),
            ("2001:db8::1", "2001:db8::/-1"),
            ("2001:db8::1", "2001:db8::/4294967296"),
            ("2001:db8::1", "not-an-address/0"),
        ] {
            assert!(!network_allowed(ip.parse().unwrap(), &[network.into()]));
        }
    }
    #[test]
    fn valid_network_boundaries_are_exact() {
        for (ip, network, expected) in [
            ("192.168.1.12", "192.168.1.0/24", true),
            ("192.168.2.12", "192.168.1.0/24", false),
            ("192.168.1.12", "192.168.1.12/32", true),
            ("192.168.1.13", "192.168.1.12/32", false),
            ("2001:db8::1", "2001:db8::/64", true),
            ("2001:db9::1", "2001:db8::/64", false),
            ("192.168.1.12", "0.0.0.0/0", true),
            ("2001:db8::1", "::/0", true),
        ] {
            assert_eq!(
                network_allowed(ip.parse().unwrap(), &[network.into()]),
                expected
            );
        }
    }
}
