#![forbid(unsafe_code)]

//! Helpers for keeping credentials, tokens and session identifiers out of
//! logs. The crate is deliberately dependency-light: URL redaction, a
//! `tracing` formatter wrapper, and a small size/count log rotator.
//!
//! Redaction is defensive, not a guarantee. Callers must still avoid logging
//! request/response bodies in the first place.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tracing::{Event, Subscriber};
use tracing_subscriber::fmt::FmtContext;
use tracing_subscriber::fmt::format::{FormatEvent, FormatFields, Writer};
use tracing_subscriber::registry::LookupSpan;
use url::Url;

pub const REDACTED: &str = "REDACTED";

/// Keys whose values must never reach a log line.
///
/// Longer keys come first so `sessionid` wins over `session` and `username`
/// wins over `user`. The matcher still requires a separator after the key, so
/// `passed` does not match `pass`.
const SENSITIVE_KEYS: &[&str] = &[
    "proxy-authorization",
    "x-auth-token",
    "authorization",
    "access_token",
    "refresh_token",
    "set-cookie",
    "x-api-key",
    "sessionid",
    "username",
    "password",
    "apikey",
    "api_key",
    "cookie",
    "session",
    "secret",
    "token",
    "csrf",
    "xsrf",
    "passwd",
    "pass",
    "user",
    "pwd",
];

/// Values that must be replaced wherever they appear.
#[derive(Clone, Debug, Default)]
pub struct RedactionConfig {
    pub sentinels: Vec<String>,
}

impl RedactionConfig {
    /// Read optional `KONNEVA_SENTINEL_USER` / `KONNEVA_SENTINEL_PASS` values.
    ///
    /// These are test/diagnostic values, not the real credentials; the app can
    /// also add the loaded username here without ever formatting it directly.
    pub fn from_env() -> Self {
        let mut sentinels = Vec::new();
        for key in ["KONNEVA_SENTINEL_USER", "KONNEVA_SENTINEL_PASS"] {
            if let Ok(value) = std::env::var(key)
                && value.len() >= 3
            {
                sentinels.push(value);
            }
        }
        Self { sentinels }
    }

    pub fn redact(&self, line: &str) -> String {
        let mut sentinels: Vec<&str> = self
            .sentinels
            .iter()
            .map(String::as_str)
            .filter(|value| value.len() >= 3)
            .collect();
        // Longest first so a sentinel that contains another is fully replaced.
        sentinels.sort_by_key(|value| std::cmp::Reverse(value.len()));

        let mut redacted = line.to_string();
        for sentinel in sentinels {
            redacted = redacted.replace(sentinel, REDACTED);
        }

        redacted = redact_urls(&redacted);
        redacted = redact_pairs(&redacted);
        redact_emails(&redacted)
    }
}

/// Redact one formatted log line using the process sentinel environment.
pub fn redact_log_line(line: &str) -> String {
    RedactionConfig::from_env().redact(line)
}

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

fn redact_urls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;

    while let Some(start) = find_url_start(rest) {
        out.push_str(&rest[..start]);
        let candidate = &rest[start..];
        let end = candidate
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`' | ')' | ']')
            })
            .unwrap_or(candidate.len());
        let raw = &candidate[..end];

        match Url::parse(raw) {
            Ok(url) => out.push_str(&redact_url(&url)),
            Err(_) => out.push_str(raw),
        }

        rest = &candidate[end..];
    }

    out.push_str(rest);
    out
}

fn find_url_start(value: &str) -> Option<usize> {
    let lower = value.to_ascii_lowercase();
    [lower.find("https://"), lower.find("http://")]
        .into_iter()
        .flatten()
        .min()
}

fn redact_pairs(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;

    while index < line.len() {
        if let Some((value_start, value_end)) = sensitive_pair_at(line, &lower, index) {
            out.push_str(&line[index..value_start]);
            out.push_str(REDACTED);
            index = value_end;
        } else {
            let ch = line[index..]
                .chars()
                .next()
                .expect("index is on a boundary");
            out.push(ch);
            index += ch.len_utf8();
        }
    }

    out
}

fn sensitive_pair_at(line: &str, lower: &str, start: usize) -> Option<(usize, usize)> {
    if start > 0 {
        let previous = line[..start].chars().next_back()?;
        if previous.is_alphanumeric() || matches!(previous, '_' | '-') {
            return None;
        }
    }

    for key in SENSITIVE_KEYS {
        if !lower[start..].starts_with(key) {
            continue;
        }

        let mut cursor = start + key.len();
        cursor = skip_spaces(line, cursor);
        cursor = skip_quotes(line, cursor);
        cursor = skip_spaces(line, cursor);

        let separator = line[cursor..].chars().next()?;
        if !matches!(separator, '=' | ':') {
            continue;
        }

        let value_start = skip_quotes(line, skip_spaces(line, cursor + 1));
        if value_start >= line.len() {
            return None;
        }

        let value_end = if separator == ':' {
            // Header-style values (`Authorization: Bearer ...`) run to EOL.
            line.len()
        } else {
            value_start
                + line[value_start..]
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '&' | ';' | ',' | '"' | '\'' | '}' | ']')
                    })
                    .unwrap_or(line.len() - value_start)
        };

        if value_end <= value_start {
            return None;
        }

        return Some((value_start, value_end));
    }

    None
}

fn skip_spaces(line: &str, mut cursor: usize) -> usize {
    while let Some(ch) = line[cursor..].chars().next() {
        if ch.is_whitespace() {
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    cursor
}

fn skip_quotes(line: &str, mut cursor: usize) -> usize {
    while let Some(ch) = line[cursor..].chars().next() {
        if matches!(ch, '"' | '\'') {
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    cursor
}

fn redact_emails(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut index = 0;

    while index < line.len() {
        let ch = line[index..]
            .chars()
            .next()
            .expect("index is on a boundary");
        if ch.is_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-') {
            let token_start = index;
            let mut token_end = index;
            while let Some(next) = line[token_end..].chars().next() {
                if next.is_alphanumeric() || matches!(next, '.' | '_' | '%' | '+' | '-' | '@') {
                    token_end += next.len_utf8();
                } else {
                    break;
                }
            }

            let token = &line[token_start..token_end];
            if let Some((local, domain)) = token.split_once('@')
                && !local.is_empty()
                && domain.contains('.')
            {
                out.push_str(REDACTED);
                index = token_end;
                continue;
            }

            out.push_str(token);
            index = token_end;
        } else {
            out.push(ch);
            index += ch.len_utf8();
        }
    }

    out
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

/// Wrap a `tracing_subscriber` formatter so every finished event is redacted
/// before it reaches the writer.
#[derive(Clone, Debug)]
pub struct RedactingFormat<F> {
    inner: F,
    config: RedactionConfig,
}

impl<F> RedactingFormat<F> {
    pub fn new(inner: F) -> Self {
        Self {
            inner,
            config: RedactionConfig::from_env(),
        }
    }

    pub fn with_config(inner: F, config: RedactionConfig) -> Self {
        Self { inner, config }
    }
}

impl<S, N, F> FormatEvent<S, N> for RedactingFormat<F>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
    F: FormatEvent<S, N>,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut buffer = String::new();
        self.inner
            .format_event(ctx, Writer::new(&mut buffer), event)?;
        writer.write_str(&self.config.redact(&buffer))
    }
}

/// Size- and count-bounded log rotation.
///
/// `app.log` becomes `app.log.1`, older files shift up, and `app.log.<N>` is
/// removed. This is intentionally small; the app only has one log file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogRotation {
    pub max_bytes: u64,
    pub max_files: usize,
}

impl LogRotation {
    pub fn new(max_bytes: u64, max_files: usize) -> Self {
        Self {
            max_bytes,
            max_files,
        }
    }

    pub fn should_rotate(&self, path: &Path) -> bool {
        fs::metadata(path)
            .map(|meta| meta.len() >= self.max_bytes)
            .unwrap_or(false)
    }

    pub fn rotate(&self, path: &Path) -> io::Result<()> {
        if self.max_files == 0 {
            return match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            };
        }

        let oldest = rotated_path(path, self.max_files);
        match fs::remove_file(&oldest) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        for index in (1..self.max_files).rev() {
            let from = rotated_path(path, index);
            if from.exists() {
                fs::rename(from, rotated_path(path, index + 1))?;
            }
        }

        match fs::rename(path, rotated_path(path, 1)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

fn rotated_path(path: &Path, index: usize) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(format!(".{index}"));
    PathBuf::from(name)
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

    #[test]
    fn sentinel_user_and_password_never_appear() {
        let config = RedactionConfig {
            sentinels: vec![
                "SENTINEL_STUDENT_42".to_string(),
                "SENTINEL_HORSE_BATTERY".to_string(),
            ],
        };

        let line = "login user=SENTINEL_STUDENT_42 password=SENTINEL_HORSE_BATTERY";
        let redacted = config.redact(line);

        assert!(!redacted.contains("SENTINEL_STUDENT_42"));
        assert!(!redacted.contains("SENTINEL_HORSE_BATTERY"));
        assert!(redacted.contains(REDACTED));
    }

    #[test]
    fn headers_query_strings_and_emails_are_redacted() {
        let config = RedactionConfig::default();
        let line = "POST http://192.0.2.1:8090/login.xml?token=abc Authorization: Bearer sekrit Cookie: sid=xyz; theme=dark student@college.example password=hunter2&username=student";
        let redacted = config.redact(line);

        assert!(!redacted.contains("token=abc"), "{redacted}");
        assert!(!redacted.contains("sekrit"), "{redacted}");
        assert!(!redacted.contains("sid=xyz"), "{redacted}");
        assert!(!redacted.contains("student@college.example"), "{redacted}");
        assert!(!redacted.contains("hunter2"), "{redacted}");
        assert!(!redacted.contains("username=student"), "{redacted}");
        assert!(redacted.contains("http://192.0.2.1:8090/login.xml"));
    }

    #[test]
    fn ordinary_words_are_not_mangled() {
        let config = RedactionConfig::default();
        let line = "the user passed the password policy check";
        assert_eq!(config.redact(line), line);
    }

    #[test]
    fn rotation_moves_and_caps_files() {
        let dir = unique_temp_dir("rotation");
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("konneva.log");
        fs::write(&path, b"first").expect("write first log");

        let rotation = LogRotation::new(1, 2);
        assert!(rotation.should_rotate(&path));
        rotation.rotate(&path).expect("rotate first");
        assert!(!path.exists());
        assert!(rotated_path(&path, 1).exists());

        fs::write(&path, b"second").expect("write second log");
        rotation.rotate(&path).expect("rotate second");
        assert!(rotated_path(&path, 1).exists());
        assert!(rotated_path(&path, 2).exists());

        fs::write(&path, b"third").expect("write third log");
        rotation.rotate(&path).expect("rotate third");
        assert!(rotated_path(&path, 2).exists());
        assert!(!rotated_path(&path, 3).exists());

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    fn unique_temp_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "konneva-redact-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos()
        ))
    }
}
