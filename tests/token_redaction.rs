use std::process::Command;
use tayori::domain::TayoriConfig;
use tayori::error::{redact_secrets, redact_token, TayoriError};

const FAKE_TOKEN: &str = "123456789:FAKE_TOKEN_FOR_TESTS_ONLY";

#[test]
fn redacts_bot_token_urls_and_echoed_values() {
    let raw = format!(
        "error sending request for url (https://api.telegram.org/bot{FAKE_TOKEN}/sendMessage): connection refused"
    );
    let clean = redact_secrets(&raw);
    assert!(!clean.contains(FAKE_TOKEN));
    assert!(clean.contains("/bot[REDACTED]/sendMessage"));
    assert!(clean.contains("connection refused"));

    let echoed = format!("Unauthorized: invalid bot token {FAKE_TOKEN} in body");
    let masked = redact_token(&echoed, FAKE_TOKEN);
    assert!(!masked.contains(FAKE_TOKEN));
    assert!(masked.contains("[REDACTED]"));
    assert!(masked.contains("Unauthorized"));
}

#[test]
fn config_debug_redacts_bot_token() {
    let cfg = TayoriConfig::new(FAKE_TOKEN, "42");
    let dbg = format!("{cfg:?}");
    assert!(!dbg.contains(FAKE_TOKEN));
    assert!(dbg.contains("[REDACTED]"));
    assert!(dbg.contains("42"));
}

#[test]
fn reqwest_error_conversion_strips_token_and_keeps_diagnostic() {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
        .unwrap_or_else(|e| panic!("client build failed: {e}"));
    let url = format!("http://127.0.0.1:1/bot{FAKE_TOKEN}/sendMessage");
    let Err(err) = client.get(&url).send() else {
        panic!("expected local port 1 connection error");
    };
    let wrapped = TayoriError::from(err).to_string();
    assert!(!wrapped.contains(FAKE_TOKEN), "leaked token: {wrapped}");
    assert!(!wrapped.contains("123456789:"), "leaked bot id: {wrapped}");
    assert!(
        wrapped.contains("Network error:"),
        "missing diagnostic prefix: {wrapped}"
    );
}

#[test]
fn binary_never_leaks_fake_token_on_network_failure() {
    let out = Command::new(env!("CARGO_BIN_EXE_tayori"))
        .env("TAYORI_NO_UPDATE_CHECK", "1")
        .env("TAYORI_BOT_TOKEN", FAKE_TOKEN)
        .env("TAYORI_CHAT_ID", "999")
        .env("HTTPS_PROXY", "http://127.0.0.1:1")
        .args(["alert", "test"])
        .output()
        .unwrap_or_else(|e| panic!("failed to run tayori: {e}"));
    assert!(!out.status.success());
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!combined.contains(FAKE_TOKEN), "leaked token: {combined}");
    assert!(
        combined.contains("Network error:"),
        "missing diagnostic: {combined}"
    );
}
