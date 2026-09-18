use crate::domain::{AlertLevel, CardPayload, TayoriConfig};
use crate::error::Result;
use crate::infra::telegram::send_card;
use std::io::Read;

/// Sends an AI agent approval request card.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn ask(config: &TayoriConfig, question: &str, title: Option<&str>) -> Result<()> {
    let host = get_host_label();
    let card = CardPayload {
        category: title.unwrap_or("Agent Approval").to_string(),
        badge: AlertLevel::Ask.badge().to_string(),
        fields: vec![
            ("🖥 Host:".into(), host),
            ("Action:".into(), "Confirmation Requested".into()),
        ],
        body: Some(question.to_string()),
    };
    send_card(config, &card)
}

/// Sends an AI agent task completion card.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn done(config: &TayoriConfig, summary: &str, title: Option<&str>) -> Result<()> {
    let host = get_host_label();
    let card = CardPayload {
        category: title.unwrap_or("Agent Task").to_string(),
        badge: AlertLevel::Done.badge().to_string(),
        fields: vec![
            ("🖥 Host:".into(), host),
            ("Status:".into(), "Finished Successfully".into()),
        ],
        body: Some(summary.to_string()),
    };
    send_card(config, &card)
}

/// Sends a custom alert card at the specified alert level.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn alert(
    config: &TayoriConfig,
    message: &str,
    title: Option<&str>,
    level: AlertLevel,
) -> Result<()> {
    let host = get_host_label();
    let card = CardPayload {
        category: title
            .unwrap_or_else(|| level.default_category())
            .to_string(),
        badge: level.badge().to_string(),
        fields: vec![("🖥 Host:".into(), host)],
        body: Some(message.to_string()),
    };
    send_card(config, &card)
}

/// Reads stdin until EOF and dispatches formatted code block card.
///
/// # Errors
/// Returns `TayoriError` if stdin reading or message dispatch fails.
pub fn pipe(config: &TayoriConfig, title: Option<&str>, level: AlertLevel) -> Result<()> {
    let mut buffer = String::new();
    std::io::stdin().read_to_string(&mut buffer)?;

    let trimmed = buffer.trim();
    if trimmed.is_empty() {
        return Ok(());
    }

    // Telegram maximum message length is 4096; truncate code block if necessary
    let display_text = if trimmed.len() > 3000 {
        format!("{}\n... (truncated)", &trimmed[..3000])
    } else {
        trimmed.to_string()
    };

    let host = get_host_label();
    let card = CardPayload {
        category: title.unwrap_or("Piped Output").to_string(),
        badge: level.badge().to_string(),
        fields: vec![("🖥 Host:".into(), host)],
        body: Some(format!("<pre><code>{display_text}</code></pre>")),
    };
    send_card(config, &card)
}

fn get_host_label() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map_or_else(|_| "localhost".to_string(), |s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_host_label_not_empty() {
        assert!(!get_host_label().is_empty());
    }
}
