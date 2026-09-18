use crate::domain::{CardPayload, TayoriConfig};
use crate::error::{Result, TayoriError};
use reqwest::blocking::Client;
use std::fmt::Write as _;
use std::time::Duration;

#[must_use]
pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[must_use]
pub fn format_card(card: &CardPayload) -> String {
    let mut fields_str = String::new();
    for (key, val) in &card.fields {
        let clean_key = escape_html(key);
        let clean_val = escape_html(val);
        let _ = writeln!(fields_str, "{clean_key} <code>{clean_val}</code>");
    }

    let body_str = card
        .body
        .as_ref()
        .map_or_else(String::new, |b| format!("\n{}\n", escape_html(b)));

    let clean_category = escape_html(&card.category);
    format!(
        "✉️ <b>便り TAYORI</b> • <i>{clean_category}</i>\n\
        ━━━━━━━━━━━━━━━━━━━━━━━\n\
        {}\n\n\
        {fields_str}\
        {body_str}\
        ━━━━━━━━━━━━━━━━━━━━━━━",
        card.badge
    )
}

/// Sends a raw text message to Telegram Bot API.
///
/// # Errors
/// Returns `TayoriError` if HTTP request fails or Telegram API rejects the payload.
pub fn send_telegram_raw(client: &Client, token: &str, chat_id: &str, text: &str) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let params = [
        ("chat_id", chat_id),
        ("parse_mode", "HTML"),
        ("text", text),
        ("disable_web_page_preview", "true"),
    ];

    let resp = client.post(&url).form(&params).send()?;
    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let body = resp.text().unwrap_or_default();
        return Err(TayoriError::Telegram {
            status,
            message: body,
        });
    }
    Ok(())
}

/// Dispatches an alert message using the provided configuration.
///
/// # Errors
/// Returns `TayoriError` if HTTP client fails or Telegram API returns an error.
pub fn send_alert(config: &TayoriConfig, text: &str) -> Result<()> {
    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
    send_telegram_raw(&client, &config.bot_token, &config.chat_id, text)
}

/// Formats and dispatches a structured card to Telegram.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn send_card(config: &TayoriConfig, card: &CardPayload) -> Result<()> {
    let text = format_card(card);
    send_alert(config, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_html() {
        assert_eq!(
            escape_html("foo & bar <baz> \"qux\""),
            "foo &amp; bar &lt;baz&gt; &quot;qux&quot;"
        );
    }

    #[test]
    fn test_format_card() {
        let card = CardPayload {
            category: "Agent Decision".into(),
            badge: "❓ <b>AWAITING APPROVAL</b>".into(),
            fields: vec![("Action:".into(), "Deploy v1.0".into())],
            body: Some("Should I proceed?".into()),
        };
        let formatted = format_card(&card);
        assert!(formatted.contains("便り TAYORI"));
        assert!(formatted.contains("AWAITING APPROVAL"));
        assert!(formatted.contains("Deploy v1.0"));
        assert!(formatted.contains("Should I proceed?"));
    }
}
