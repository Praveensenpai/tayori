use crate::domain::{ApprovalDecision, CardPayload, TayoriConfig};
use crate::error::{redact_token, Result, TayoriError};
use crate::infra::telegram::format_card;
use reqwest::blocking::Client;
use serde_json::json;
use std::time::{Duration, Instant};

/// Parameters for waiting on a mobile Telegram approval callback.
#[derive(Debug, Clone)]
pub struct ApprovalContext<'a> {
    pub message_id: i64,
    pub nonce: &'a str,
    pub timeout_secs: u64,
    pub card: &'a CardPayload,
}

/// Generates a 16-hex character pseudo-random nonce for callback verification.
#[must_use]
pub fn generate_nonce() -> String {
    use std::fmt::Write as _;
    let mut bytes = [0u8; 8];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = file.read_exact(&mut bytes);
    } else {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let full = nanos.to_be_bytes();
        bytes.copy_from_slice(&full[8..16]);
    }
    let mut hex = String::with_capacity(16);
    for b in bytes {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// Constructs an inline keyboard markup for Approve/Reject buttons.
#[must_use]
pub fn build_inline_keyboard(nonce: &str) -> serde_json::Value {
    json!({
        "inline_keyboard": [
            [
                {
                    "text": "✅ Approve",
                    "callback_data": format!("approve:{nonce}")
                },
                {
                    "text": "❌ Reject",
                    "callback_data": format!("reject:{nonce}")
                }
            ]
        ]
    })
}

/// Sends a card message with an interactive inline keyboard.
///
/// # Errors
/// Returns `TayoriError` if HTTP request fails or Telegram API rejects payload.
pub fn send_card_with_keyboard(
    config: &TayoriConfig,
    card: &CardPayload,
    reply_markup: &serde_json::Value,
) -> Result<i64> {
    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
    let url = format!(
        "https://api.telegram.org/bot{}/sendMessage",
        config.bot_token
    );
    let payload = json!({
        "chat_id": config.chat_id,
        "parse_mode": "HTML",
        "text": format_card(card),
        "disable_web_page_preview": true,
        "reply_markup": reply_markup
    });

    let resp = client.post(&url).json(&payload).send()?;
    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let message = redact_token(&resp.text().unwrap_or_default(), &config.bot_token);
        return Err(TayoriError::Telegram { status, message });
    }

    let body: serde_json::Value = resp.json()?;
    let msg_id = body
        .get("result")
        .and_then(|r| r.get("message_id"))
        .and_then(serde_json::Value::as_i64)
        .ok_or_else(|| TayoriError::Custom("Missing message_id in Telegram response".into()))?;

    Ok(msg_id)
}

/// Acknowledges a callback query to stop the client spinner.
///
/// # Errors
/// Returns `TayoriError` if Telegram request fails.
pub fn answer_callback(client: &Client, token: &str, callback_id: &str, text: &str) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{token}/answerCallbackQuery");
    let payload = json!({
        "callback_query_id": callback_id,
        "text": text,
        "show_alert": false
    });
    let _ = client.post(&url).json(&payload).send();
    Ok(())
}

/// Updates the original card message to reflect the decision and remove buttons.
///
/// # Errors
/// Returns `TayoriError` if Telegram request fails.
pub fn edit_message_card(
    client: &Client,
    config: &TayoriConfig,
    message_id: i64,
    card: &CardPayload,
) -> Result<()> {
    let url = format!(
        "https://api.telegram.org/bot{}/editMessageText",
        config.bot_token
    );
    let payload = json!({
        "chat_id": config.chat_id,
        "message_id": message_id,
        "parse_mode": "HTML",
        "text": format_card(card),
        "reply_markup": {
            "inline_keyboard": []
        }
    });
    let _ = client.post(&url).json(&payload).send();
    Ok(())
}

/// Retrieves the latest update ID as the baseline offset.
fn fetch_initial_offset(client: &Client, token: &str) -> i64 {
    let url = format!("https://api.telegram.org/bot{token}/getUpdates?offset=-1&limit=1");
    let Ok(resp) = client.get(&url).send() else {
        return 0;
    };
    let Ok(val) = resp.json::<serde_json::Value>() else {
        return 0;
    };
    val.get("result")
        .and_then(|r| r.as_array())
        .and_then(|arr| arr.last())
        .and_then(|u| u.get("update_id"))
        .and_then(serde_json::Value::as_i64)
        .map_or(0, |id| id + 1)
}

/// Inspects updates for matching approval or rejection callbacks.
fn inspect_update(
    client: &Client,
    config: &TayoriConfig,
    ctx: &ApprovalContext<'_>,
    update: &serde_json::Value,
) -> Result<Option<ApprovalDecision>> {
    let Some(cb) = update.get("callback_query") else {
        return Ok(None);
    };
    let Some(data) = cb.get("data").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    let cb_id = cb
        .get("id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();

    let approve_key = format!("approve:{}", ctx.nonce);
    let reject_key = format!("reject:{}", ctx.nonce);

    if data == approve_key {
        answer_callback(client, &config.bot_token, cb_id, "Approved ✅")?;
        let mut resolved = ctx.card.clone();
        resolved.badge = "✅ <b>APPROVED BY OPERATOR</b>".into();
        let _ = edit_message_card(client, config, ctx.message_id, &resolved);
        return Ok(Some(ApprovalDecision::Approved));
    }

    if data == reject_key {
        answer_callback(client, &config.bot_token, cb_id, "Rejected ❌")?;
        let mut resolved = ctx.card.clone();
        resolved.badge = "❌ <b>REJECTED BY OPERATOR</b>".into();
        let _ = edit_message_card(client, config, ctx.message_id, &resolved);
        return Ok(Some(ApprovalDecision::Rejected));
    }

    Ok(None)
}

/// Polls Telegram Bot API long-polling updates until approval, rejection, or timeout.
///
/// # Errors
/// Returns `TayoriError` on network or API failures.
fn process_updates(
    client: &Client,
    config: &TayoriConfig,
    ctx: &ApprovalContext<'_>,
    updates: &[serde_json::Value],
    offset: &mut i64,
) -> Result<Option<ApprovalDecision>> {
    for update in updates {
        if let Some(uid) = update.get("update_id").and_then(serde_json::Value::as_i64) {
            if uid >= *offset {
                *offset = uid + 1;
            }
        }
        if let Some(decision) = inspect_update(client, config, ctx, update)? {
            return Ok(Some(decision));
        }
    }
    Ok(None)
}

/// Polls Telegram Bot API long-polling updates until approval, rejection, or timeout.
///
/// # Errors
/// Returns `TayoriError` on network or API failures.
pub fn poll_approval(
    client: &Client,
    config: &TayoriConfig,
    ctx: &ApprovalContext<'_>,
) -> Result<ApprovalDecision> {
    let mut offset = fetch_initial_offset(client, &config.bot_token);
    let start_time = Instant::now();
    let total_timeout = Duration::from_secs(ctx.timeout_secs);

    while start_time.elapsed() < total_timeout {
        let remaining = total_timeout.saturating_sub(start_time.elapsed());
        let poll_secs = remaining.as_secs().clamp(1, 10);
        let url = format!(
            "https://api.telegram.org/bot{}/getUpdates?offset={offset}&timeout={poll_secs}&allowed_updates=[\"callback_query\"]",
            config.bot_token
        );
        let Ok(resp) = client.get(&url).send() else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        let Ok(val) = resp.json::<serde_json::Value>() else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        let Some(updates) = val.get("result").and_then(|r| r.as_array()) else {
            continue;
        };
        if let Some(decision) = process_updates(client, config, ctx, updates, &mut offset)? {
            return Ok(decision);
        }
    }
    let mut expired = ctx.card.clone();
    expired.badge = "<b>APPROVAL TIMED OUT</b>".into();
    let _ = edit_message_card(client, config, ctx.message_id, &expired);
    Ok(ApprovalDecision::TimedOut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_nonce_length() {
        let nonce = generate_nonce();
        assert_eq!(nonce.len(), 16);
    }

    #[test]
    fn test_build_inline_keyboard() {
        let kb = build_inline_keyboard("test1234");
        let Some(arr) = kb.get("inline_keyboard").and_then(|k| k.as_array()) else {
            panic!("inline_keyboard missing");
        };
        assert_eq!(arr.len(), 1);
        let Some(buttons) = arr[0].as_array() else {
            panic!("row missing");
        };
        assert_eq!(buttons.len(), 2);
        assert_eq!(buttons[0]["callback_data"], "approve:test1234");
        assert_eq!(buttons[1]["callback_data"], "reject:test1234");
    }

    #[test]
    fn test_inspect_update_non_matching() {
        let client = Client::builder()
            .build()
            .unwrap_or_else(|_| panic!("client"));
        let config = TayoriConfig::new("dummy_token", "12345");
        let card = CardPayload {
            category: "Test".into(),
            badge: "Test".into(),
            fields: vec![],
            body: None,
        };
        let ctx = ApprovalContext {
            message_id: 1,
            nonce: "expected_nonce",
            timeout_secs: 10,
            card: &card,
        };

        // Update with no callback query
        let empty_update = serde_json::json!({"update_id": 10});
        let res = inspect_update(&client, &config, &ctx, &empty_update);
        assert_eq!(res.unwrap_or(Some(ApprovalDecision::TimedOut)), None);

        // Update with different nonce
        let wrong_cb = serde_json::json!({
            "update_id": 11,
            "callback_query": {
                "id": "cb1",
                "data": "approve:other_nonce"
            }
        });
        let res2 = inspect_update(&client, &config, &ctx, &wrong_cb);
        assert_eq!(res2.unwrap_or(Some(ApprovalDecision::TimedOut)), None);
    }
}
