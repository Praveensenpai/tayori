use crate::domain::{AudioStripPayload, CardPayload, TayoriConfig};
use crate::error::Result;
use crate::infra::session;
use crate::infra::telegram::send_card;
use std::fs;
use std::mem::MaybeUninit;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Default, Clone)]
pub struct LoginOptions {
    pub user: Option<String>,
    pub ip: Option<String>,
    pub service: Option<String>,
    pub tty: Option<String>,
}

/// Dispatches a system boot alert to Telegram, retrying up to 5 times for network readiness.
///
/// # Errors
/// Returns `TayoriError` if all retry attempts fail.
pub fn send_boot_notification(config: &TayoriConfig) -> Result<()> {
    let mut last_err = None;
    for attempt in 1..=5 {
        let card = build_boot_card();
        match send_card(config, &card) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                if attempt < 5 {
                    std::thread::sleep(Duration::from_secs(4));
                }
            }
        }
    }
    last_err.map_or(Ok(()), Err)
}

/// Dispatches an SSH/PAM session login notification with deduplication.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn send_login_notification(config: &TayoriConfig, opts: &LoginOptions) -> Result<()> {
    if std::env::var("PAM_TYPE").as_deref() == Ok("close_session") {
        return Ok(());
    }

    let resolved_user = resolve_user(opts.user.as_deref());
    let resolved_ip = resolve_ip(opts.ip.as_deref());

    if session::is_session_suppressed(&resolved_ip, config.session_cooldown_mins) {
        return Ok(());
    }

    let resolved_srv = opts.service.as_deref().unwrap_or("sshd");
    let resolved_tty = opts.tty.as_deref().unwrap_or("pts/0");
    let host = get_hostname();
    let srv_label = format!("{resolved_srv} ({resolved_tty})");

    let card = CardPayload {
        category: "Security Alert".into(),
        badge: "🔐 <b>NEW SESSION OPENED</b>".into(),
        fields: vec![
            ("👤 User:".into(), resolved_user),
            ("🌐 Client IP:".into(), resolved_ip.clone()),
            ("🖥 Host:".into(), host),
            ("🛠 Service:".into(), srv_label),
        ],
        body: None,
    };

    send_card(config, &card)?;
    session::record_session_login(&resolved_ip);
    Ok(())
}

/// Dispatches an audio dub stripping notification.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn send_audio_strip_notification(
    config: &TayoriConfig,
    payload: &AudioStripPayload,
) -> Result<()> {
    let host = get_hostname();
    let ts_ip = get_tailscale_ip();
    let host_info = if ts_ip.is_empty() {
        host
    } else {
        format!("{host} ({ts_ip})")
    };

    let card = CardPayload {
        category: "DubStrip".into(),
        badge: "🗡️ <b>AUDIO DUB TRACKS STRIPPED</b>".into(),
        fields: vec![
            ("🎬 Title:".into(), payload.title.clone()),
            ("🧠 Origin:".into(), payload.origin.clone()),
            ("🛡 Kept:".into(), payload.kept.clone()),
            ("🗑 Stripped:".into(), payload.stripped.clone()),
            ("📦 Previous:".into(), payload.prev_size.clone()),
            ("📦 New Size:".into(), payload.new_size.clone()),
            ("💾 Reclaimed:".into(), payload.reclaimed.clone()),
            ("🖥 Host:".into(), host_info),
        ],
        body: None,
    };

    send_card(config, &card)
}

fn build_boot_card() -> CardPayload {
    let host = get_hostname();
    let uptime = get_uptime();
    let pub_ip = get_public_ip();
    let ts_ip = get_tailscale_ip();
    let kernel = get_kernel();

    let mem_str = get_memory_stats().map_or_else(|| "N/A".to_string(), |(u, t)| format_usage(u, t));
    let disk_str = get_disk_stats().map_or_else(|| "N/A".to_string(), |(u, t)| format_usage(u, t));

    CardPayload {
        category: "System Boot".into(),
        badge: "✨ <b>SYSTEM ONLINE</b>".into(),
        fields: vec![
            ("🚀 Host:".into(), host),
            ("⏱ Uptime:".into(), uptime),
            ("🌐 Public IP:".into(), pub_ip),
            (
                "🦎 Tailscale:".into(),
                if ts_ip.is_empty() {
                    "none".into()
                } else {
                    ts_ip
                },
            ),
            ("🧠 Memory:".into(), mem_str),
            ("💾 Root Disk:".into(), disk_str),
            ("🐧 Kernel:".into(), kernel),
        ],
        body: None,
    }
}

fn resolve_user(arg: Option<&str>) -> String {
    if let Some(u) = arg {
        if !u.is_empty() {
            return u.to_string();
        }
    }
    std::env::var("PAM_USER")
        .or_else(|_| std::env::var("USER"))
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "unknown".to_string())
}

fn resolve_ip(arg: Option<&str>) -> String {
    if let Some(ip) = arg {
        if !ip.is_empty() {
            return ip.to_string();
        }
    }
    if let Ok(ip) = std::env::var("PAM_RHOST") {
        if !ip.is_empty() {
            return ip;
        }
    }
    if let Ok(client) = std::env::var("SSH_CLIENT").or_else(|_| std::env::var("SSH_CONNECTION")) {
        if let Some(first) = client.split_whitespace().next() {
            return first.to_string();
        }
    }
    "Local Console".to_string()
}

fn get_hostname() -> String {
    Command::new("hostname").output().map_or_else(
        |_| "localhost".to_string(),
        |o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() {
                "localhost".to_string()
            } else {
                s
            }
        },
    )
}

fn get_public_ip() -> String {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(2))
        .build();
    if let Ok(c) = client {
        if let Ok(resp) = c.get("https://api64.ipify.org").send() {
            if let Ok(ip) = resp.text() {
                let trimmed = ip.trim();
                if !trimmed.is_empty() && trimmed.len() < 45 {
                    return trimmed.to_string();
                }
            }
        }
    }
    "unavailable".to_string()
}

fn get_tailscale_ip() -> String {
    Command::new("tailscale")
        .args(["ip", "-4"])
        .output()
        .map_or_else(
            |_| String::new(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        )
}

fn get_kernel() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map_or_else(|_| "Linux".to_string(), |s| s.trim().to_string())
}

fn get_uptime() -> String {
    if let Ok(content) = fs::read_to_string("/proc/uptime") {
        if let Some(sec_str) = content.split_whitespace().next() {
            let int_part = sec_str.split('.').next().unwrap_or(sec_str);
            if let Ok(s) = int_part.parse::<u64>() {
                let days = s / 86400;
                let hours = (s % 86400) / 3600;
                let mins = (s % 3600) / 60;
                if days > 0 {
                    return format!("{days}d {hours}h {mins}m");
                }
                if hours > 0 {
                    return format!("{hours}h {mins}m");
                }
                return format!("{mins}m {}s", s % 60);
            }
        }
    }
    "unknown".to_string()
}

fn get_memory_stats() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kb: Option<u64> = None;
    let mut avail_kb: Option<u64> = None;
    for line in content.lines() {
        if line.starts_with("MemTotal:") {
            total_kb = line.split_whitespace().nth(1).and_then(|v| v.parse().ok());
        } else if line.starts_with("MemAvailable:") {
            avail_kb = line.split_whitespace().nth(1).and_then(|v| v.parse().ok());
        }
    }
    let total = total_kb?.saturating_mul(1024);
    let avail = avail_kb?.saturating_mul(1024);
    let used = total.saturating_sub(avail);
    Some((used, total))
}

fn get_disk_stats() -> Option<(u64, u64)> {
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    let path = std::ffi::CString::new("/").ok()?;
    let res = unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) };
    if res != 0 {
        return None;
    }
    let stat = unsafe { stat.assume_init() };
    let total = stat.f_blocks.saturating_mul(stat.f_frsize);
    let avail = stat.f_bavail.saturating_mul(stat.f_frsize);
    let used = total.saturating_sub(avail);
    Some((used, total))
}

fn format_usage(used: u64, total: u64) -> String {
    if total == 0 {
        return "N/A".to_string();
    }
    let one_gb = 1024 * 1024 * 1024;
    let u_gb = used / one_gb;
    let u_dec = (used % one_gb) * 10 / one_gb;
    let t_gb = total / one_gb;
    let t_dec = (total % one_gb) * 10 / one_gb;
    let pct = (used * 100) / total;
    let pct_dec = ((used * 1000) / total) % 10;
    format!("{u_gb}.{u_dec} / {t_gb}.{t_dec} GB ({pct}.{pct_dec}%)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_usage() {
        let one_gb = 1024 * 1024 * 1024;
        let s = format_usage(one_gb * 2, one_gb * 10);
        assert!(s.contains("2.0 / 10.0 GB (20.0%)"));
    }

    #[test]
    fn test_resolve_user() {
        assert_eq!(resolve_user(Some("neko")), "neko");
    }
}
