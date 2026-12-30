use std::fmt;

pub type Result<T> = std::result::Result<T, TayoriError>;

#[derive(Debug)]
pub enum TayoriError {
    Config(String),
    Network(String),
    Telegram { status: u16, message: String },
    Io(std::io::Error),
    Server(String),
    Custom(String),
}

/// Redacts Telegram bot tokens embedded in URLs or plain text while keeping diagnostics intact.
#[must_use]
pub fn redact_secrets(input: &str) -> String {
    let mut out = redact_bot_prefix(input, "/bot", "/bot[REDACTED]");
    out = redact_bot_token_colon(&out);
    out
}

/// Redacts an exact configured token value plus any Telegram bot token URL patterns.
#[must_use]
pub fn redact_token(input: &str, token: &str) -> String {
    let masked = if token.is_empty() {
        input.to_string()
    } else {
        input.replace(token, "[REDACTED]")
    };
    redact_secrets(&masked)
}

fn redact_bot_prefix(input: &str, marker: &str, replacement: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find(marker) {
        result.push_str(&rest[..pos]);
        let after = &rest[pos + marker.len()..];
        let token_len = after
            .find(['/', '?', '#', ')', ']', ' ', '\t', '\n', '"'])
            .unwrap_or(after.len());
        if token_len > 0 && !after.starts_with("[REDACTED]") {
            result.push_str(replacement);
            rest = &after[token_len..];
        } else {
            result.push_str(marker);
            rest = after;
        }
    }
    result.push_str(rest);
    result
}

fn redact_bot_token_colon(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("bot") {
        result.push_str(&rest[..pos]);
        let after = &rest[pos + 3..];
        let Some(colon) = after.find(':') else {
            result.push_str("bot");
            rest = after;
            continue;
        };
        let digits_ok = colon > 0 && after[..colon].bytes().all(|b| b.is_ascii_digit());
        if !digits_ok {
            result.push_str("bot");
            rest = after;
            continue;
        }
        let token_tail = &after[colon + 1..];
        let tail_len = token_tail
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .unwrap_or(token_tail.len());
        if tail_len > 0 {
            result.push_str("bot[REDACTED]");
            rest = &token_tail[tail_len..];
        } else {
            result.push_str("bot");
            rest = after;
        }
    }
    result.push_str(rest);
    result
}

impl fmt::Display for TayoriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "Configuration error: {}", redact_secrets(msg)),
            Self::Network(msg) => write!(f, "Network error: {}", redact_secrets(msg)),
            Self::Telegram { status, message } => {
                write!(
                    f,
                    "Telegram API error (HTTP {status}): {}",
                    redact_secrets(message)
                )
            }
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Server(msg) => write!(f, "Webhook server error: {}", redact_secrets(msg)),
            Self::Custom(msg) => write!(f, "{}", redact_secrets(msg)),
        }
    }
}

impl std::error::Error for TayoriError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for TayoriError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<reqwest::Error> for TayoriError {
    fn from(err: reqwest::Error) -> Self {
        let stripped = err.without_url();
        let mut msg = stripped.to_string();
        if let Some(src) = std::error::Error::source(&stripped) {
            let src_msg = src.to_string();
            if !src_msg.is_empty() && !msg.contains(&src_msg) {
                msg.push_str(": ");
                msg.push_str(&src_msg);
            }
        }
        Self::Network(redact_secrets(&msg))
    }
}

impl From<toml::de::Error> for TayoriError {
    fn from(err: toml::de::Error) -> Self {
        Self::Config(format!("Failed to deserialize TOML: {err}"))
    }
}

impl From<serde_json::Error> for TayoriError {
    fn from(err: serde_json::Error) -> Self {
        Self::Custom(format!("JSON error: {err}"))
    }
}
