#![forbid(unsafe_code)]

//! Small, dependency-light helpers for keeping credentials and tokens out of
//! logs. The logging layer will use these; they do not store secrets.

use url::Url;

pub const REDACTED: &str = "REDACTED";

/// Return a URL safe for logs: scheme, host, port and path only.
///
/// Query values, fragments and userinfo are removed because portals often put
/// session IDs or usernames there.
pub fn redact_url(url: &Url) -> String {
    let mut safe = url.clone();
    safe.set_query(None);
    safe.set_fragment(None);
    let _ = safe.set_username("");
    let _ = safe.set_password(None);
    safe.to_string()
}

pub fn is_sensitive_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "authorization"
            | "proxy-authorization"
            | "cookie"
            | "set-cookie"
            | "x-api-key"
            | "x-auth-token"
            | "x-csrf-token"
            | "x-xsrf-token"
    )
}

/// Return a header value only when it is safe to log.
pub fn redact_header<'a>(name: &str, value: &'a str) -> &'a str {
    if is_sensitive_header(name) {
        REDACTED
    } else {
        value
    }
}

/// A constant-time-ish placeholder for any secret value.
pub fn redacted_secret() -> &'static str {
    "<redacted>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_query_and_userinfo_are_removed() {
        let url =
            Url::parse("http://user:pass@192.0.2.1:8090/login?session=abc#x").expect("valid URL");
        let safe = redact_url(&url);
        assert_eq!(safe, "http://192.0.2.1:8090/login");
        assert!(!safe.contains("session"));
        assert!(!safe.contains("pass"));
    }

    #[test]
    fn sensitive_headers_are_redacted() {
        for name in [
            "Authorization",
            "Cookie",
            "Set-Cookie",
            "Proxy-Authorization",
            "X-Api-Key",
            "X-CSRF-Token",
        ] {
            assert!(is_sensitive_header(name), "{name} should be sensitive");
            assert_eq!(redact_header(name, "secret"), REDACTED);
        }
        assert_eq!(
            redact_header("Content-Type", "application/xml"),
            "application/xml"
        );
    }
}
