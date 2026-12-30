use crate::domain::{CardPayload, TayoriConfig};
use crate::error::{redact_token, Result, TayoriError};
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

/// Information about a verified Telegram Bot.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct BotInfo {
    pub id: i64,
    pub is_bot: bool,
    pub first_name: String,
    pub username: Option<String>,
}

/// Information about a detected Telegram chat from incoming updates.
#[derive(Debug, Clone)]
pub struct DetectedChat {
    pub id: i64,
    pub display_name: String,
    pub username: Option<String>,
    pub chat_type: String,
}

#[derive(serde::Deserialize)]
struct GetMeResponse {
    ok: bool,
    result: Option<BotInfo>,
    description: Option<String>,
}

/// Validates a Telegram bot token against the `getMe` API.
///
/// # Errors
/// Returns `TayoriError` if HTTP request fails or token is rejected.
pub fn verify_bot_token(token: &str) -> Result<BotInfo> {
    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
    let url = format!("https://api.telegram.org/bot{token}/getMe");
    let resp = client.get(&url).send()?;
    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let body = redact_token(&resp.text().unwrap_or_default(), token);
        return Err(TayoriError::Telegram {
            status,
            message: format!("Token validation failed: {body}"),
        });
    }

    let payload: GetMeResponse = resp.json()?;
    if !payload.ok {
        let desc = payload
            .description
            .unwrap_or_else(|| "Unknown Telegram error".to_string());
        return Err(TayoriError::Config(desc));
    }

    payload
        .result
        .ok_or_else(|| TayoriError::Config("No bot information returned from Telegram".to_string()))
}

/// Polls recent updates to find the latest active chat that messaged the bot.
///
/// # Errors
/// Returns `TayoriError` if HTTP fails.
pub fn fetch_latest_chat(token: &str) -> Result<Option<DetectedChat>> {
    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
    let url = format!("https://api.telegram.org/bot{token}/getUpdates?offset=-5&limit=5");
    let resp = client.get(&url).send()?;
    if !resp.status().is_success() {
        return Ok(None);
    }

    let val: serde_json::Value = resp.json().unwrap_or_default();
    let updates = val.get("result").and_then(|r| r.as_array());
    let Some(updates) = updates else {
        return Ok(None);
    };

    for update in updates.iter().rev() {
        if let Some(chat) = extract_chat_from_update(update) {
            return Ok(Some(chat));
        }
    }

    Ok(None)
}

fn extract_chat_from_update(update: &serde_json::Value) -> Option<DetectedChat> {
    let msg = update
        .get("message")
        .or_else(|| update.get("channel_post"))
        .or_else(|| update.get("my_chat_member"))?;
    let chat = msg.get("chat")?;
    let chat_id = chat.get("id")?.as_i64()?;

    let first_name = chat
        .get("first_name")
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let title = chat.get("title").and_then(|s| s.as_str()).unwrap_or("");
    let username = chat
        .get("username")
        .and_then(|s| s.as_str())
        .map(ToString::to_string);
    let ctype = chat
        .get("type")
        .and_then(|s| s.as_str())
        .unwrap_or("private");

    let display_name = if title.is_empty() {
        if first_name.is_empty() {
            format!("Chat {chat_id}")
        } else {
            first_name.to_string()
        }
    } else {
        title.to_string()
    };

    Some(DetectedChat {
        id: chat_id,
        display_name,
        username,
        chat_type: ctype.to_string(),
    })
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
        let body = redact_token(&resp.text().unwrap_or_default(), token);
        return Err(TayoriError::Telegram {
            status,
            message: body,
        });
    }
    Ok(())
}

/// Sends a setup confirmation card to verify bot communication.
///
/// # Errors
/// Returns `TayoriError` if sending fails.
pub fn send_verification_card(config: &TayoriConfig, bot_username: &str) -> Result<()> {
    let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map_or_else(|_| "localhost".to_string(), |s| s.trim().to_string());
    let card = CardPayload {
        category: "System Setup".to_string(),
        badge: "🎉 <b>TAYORI CONNECTED</b>".to_string(),
        fields: vec![
            ("🤖 Bot:".into(), format!("@{bot_username}")),
            ("💬 Chat ID:".into(), config.chat_id.clone()),
            ("🖥 Host:".into(), host),
        ],
        body: Some(
            "便り (Tayori) is successfully configured! You will receive AI notifications, approval requests, and system alerts here."
                .to_string(),
        ),
    };
    send_card(config, &card)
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

    #[test]
    fn test_extract_chat_from_update() {
        let update_json = serde_json::json!({
            "update_id": 100,
            "message": {
                "message_id": 1,
                "chat": {
                    "id": 123_456_789,
                    "first_name": "Praveen",
                    "username": "praveen",
                    "type": "private"
                },
                "text": "hello bot"
            }
        });

        let detected = extract_chat_from_update(&update_json);
        assert!(detected.is_some());
        if let Some(chat) = detected {
            assert_eq!(chat.id, 123_456_789);
            assert_eq!(chat.display_name, "Praveen");
            assert_eq!(chat.username.as_deref(), Some("praveen"));
            assert_eq!(chat.chat_type, "private");
        }
    }
}
