use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertLevel {
    Info,
    Success,
    Warn,
    Error,
    Ask,
    Done,
}

impl AlertLevel {
    #[must_use]
    pub fn badge(&self) -> &'static str {
        match self {
            Self::Info => "ℹ <b>INFO</b>",
            Self::Success => "✨ <b>SUCCESS</b>",
            Self::Warn => "⚠️ <b>WARNING</b>",
            Self::Error => "❌ <b>ERROR</b>",
            Self::Ask => "❓ <b>AWAITING APPROVAL</b>",
            Self::Done => "✨ <b>TASK COMPLETED</b>",
        }
    }

    #[must_use]
    pub fn default_category(&self) -> &'static str {
        match self {
            Self::Ask => "Agent Decision",
            Self::Done => "Agent Task",
            Self::Error => "System Alert",
            Self::Warn => "System Warning",
            Self::Success => "System Notice",
            Self::Info => "System Notification",
        }
    }
}

impl std::str::FromStr for AlertLevel {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(match s.to_lowercase().as_str() {
            "success" | "ok" => Self::Success,
            "warn" | "warning" => Self::Warn,
            "error" | "err" | "fatal" => Self::Error,
            "ask" | "question" | "approval" => Self::Ask,
            "done" | "complete" | "finished" => Self::Done,
            _ => Self::Info,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardPayload {
    pub category: String,
    pub badge: String,
    pub fields: Vec<(String, String)>,
    #[serde(default)]
    pub body: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalDecision {
    Approved,
    Rejected,
    TimedOut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioStripPayload {
    pub title: String,
    pub origin: String,
    pub kept: String,
    pub stripped: String,
    pub prev_size: String,
    pub new_size: String,
    pub reclaimed: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_alert_level_from_str() {
        assert_eq!(
            AlertLevel::from_str("ask").unwrap_or(AlertLevel::Info),
            AlertLevel::Ask
        );
        assert_eq!(
            AlertLevel::from_str("DONE").unwrap_or(AlertLevel::Info),
            AlertLevel::Done
        );
        assert_eq!(
            AlertLevel::from_str("error").unwrap_or(AlertLevel::Info),
            AlertLevel::Error
        );
        assert_eq!(
            AlertLevel::from_str("unknown").unwrap_or(AlertLevel::Error),
            AlertLevel::Info
        );
    }

    #[test]
    fn test_alert_level_badges() {
        assert!(AlertLevel::Ask.badge().contains("AWAITING APPROVAL"));
        assert!(AlertLevel::Done.badge().contains("TASK COMPLETED"));
    }
}
