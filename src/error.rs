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

impl fmt::Display for TayoriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "Configuration error: {msg}"),
            Self::Network(msg) => write!(f, "Network error: {msg}"),
            Self::Telegram { status, message } => {
                write!(f, "Telegram API error (HTTP {status}): {message}")
            }
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Server(msg) => write!(f, "Webhook server error: {msg}"),
            Self::Custom(msg) => write!(f, "{msg}"),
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
        Self::Network(err.to_string())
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
