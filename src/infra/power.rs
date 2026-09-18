use crate::domain::{CardPayload, TayoriConfig};
use crate::error::Result;
use crate::infra::telegram::send_card;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

const LOW_BATTERY_THRESHOLDS: &[u8] = &[50, 40, 30, 25, 15, 5, 1];
const POLL_INTERVAL_SECS: u64 = 60;

/// Dispatches a power plug/unplug event card to Telegram.
///
/// # Errors
/// Returns `TayoriError` if message dispatch fails.
pub fn send_power_event(config: &TayoriConfig, status: &str) -> Result<()> {
    let card = build_power_card(status);
    send_card(config, &card)
}

/// Runs the continuous battery watcher daemon.
///
/// # Errors
/// Returns `TayoriError` if notification dispatch encounters an error.
pub fn run_battery_watch(config: &TayoriConfig) -> Result<()> {
    let mut fired_low: Vec<u8> = Vec::new();

    loop {
        if let Some(pct) = read_battery_percent() {
            let ac_online = is_ac_online();

            if ac_online {
                fired_low.retain(|&t| pct <= t);
            } else {
                for &threshold in LOW_BATTERY_THRESHOLDS {
                    if pct <= threshold && !fired_low.contains(&threshold) {
                        fired_low.push(threshold);
                        let card = build_battery_alert_card(pct, threshold);
                        let _ = send_card(config, &card);
                    }
                }
            }
        }
        thread::sleep(Duration::from_secs(POLL_INTERVAL_SECS));
    }
}

fn build_power_card(status: &str) -> CardPayload {
    let (badge, icon) = if status == "plugged" {
        ("🔌 <b>AC POWER CONNECTED</b>", "🔌")
    } else {
        ("🔋 <b>AC POWER DISCONNECTED</b>", "🔋")
    };

    let host = get_hostname();
    let batt = read_battery_percent().map_or_else(|| "N/A".to_string(), |p| format!("{p}%"));
    let batt_status = read_battery_status().unwrap_or_else(|| "unknown".to_string());
    let cpu_temp = read_cpu_temp().map_or_else(|| "N/A".to_string(), |t| format!("{t:.1} °C"));
    let cpu_usage = read_cpu_usage().map_or_else(|| "N/A".to_string(), |u| format!("{u:.1}%"));

    CardPayload {
        category: "Power Event".into(),
        badge: badge.into(),
        fields: vec![
            ("🖥 Host:".into(), host),
            ("⚡ Event:".into(), format!("{icon} Power {status}")),
            ("🔋 Battery:".into(), batt),
            ("📊 Batt Status:".into(), batt_status),
            ("🌡 CPU Temp:".into(), cpu_temp),
            ("⚙ CPU Usage:".into(), cpu_usage),
        ],
        body: None,
    }
}

fn build_battery_alert_card(pct: u8, threshold: u8) -> CardPayload {
    let badge = if threshold <= 5 {
        "🚨 <b>CRITICAL BATTERY</b>"
    } else if threshold <= 15 {
        "⚠️ <b>LOW BATTERY</b>"
    } else {
        "🔋 <b>BATTERY ALERT</b>"
    };

    let host = get_hostname();
    let cpu_temp = read_cpu_temp().map_or_else(|| "N/A".to_string(), |t| format!("{t:.1} °C"));
    let cpu_usage = read_cpu_usage().map_or_else(|| "N/A".to_string(), |u| format!("{u:.1}%"));
    let batt_status = read_battery_status().unwrap_or_else(|| "unknown".to_string());

    CardPayload {
        category: "Battery Warning".into(),
        badge: badge.into(),
        fields: vec![
            ("🖥 Host:".into(), host),
            ("🔋 Battery:".into(), format!("{pct}%")),
            ("🎯 Threshold:".into(), format!("{threshold}%")),
            ("📊 Batt Status:".into(), batt_status),
            ("🌡 CPU Temp:".into(), cpu_temp),
            ("⚙ CPU Usage:".into(), cpu_usage),
        ],
        body: None,
    }
}

fn is_ac_online() -> bool {
    let base = Path::new("/sys/class/power_supply");
    let Ok(entries) = fs::read_dir(base) else {
        return true;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_mains = fs::read_to_string(path.join("type"))
            .is_ok_and(|k| k.trim().eq_ignore_ascii_case("mains"));
        if is_mains {
            return fs::read_to_string(path.join("online")).is_ok_and(|o| o.trim() == "1");
        }
    }
    false
}

fn read_battery_percent() -> Option<u8> {
    let base = "/sys/class/power_supply";
    for entry in fs::read_dir(base).ok()?.flatten() {
        let path = entry.path();
        let kind = fs::read_to_string(path.join("type"))
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_default();
        if kind != "battery" {
            continue;
        }
        let cap = fs::read_to_string(path.join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok());
        return cap;
    }
    None
}

fn read_battery_status() -> Option<String> {
    let base = "/sys/class/power_supply";
    for entry in fs::read_dir(base).ok()?.flatten() {
        let path = entry.path();
        let kind = fs::read_to_string(path.join("type"))
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_default();
        if kind != "battery" {
            continue;
        }
        return fs::read_to_string(path.join("status"))
            .map(|s| s.trim().to_string())
            .ok();
    }
    None
}

fn read_cpu_temp() -> Option<f64> {
    let base = "/sys/class/hwmon";
    if let Ok(entries) = fs::read_dir(base) {
        for entry in entries.flatten() {
            let temp_path = entry.path().join("temp1_input");
            if let Ok(s) = fs::read_to_string(&temp_path) {
                if let Ok(millic) = s.trim().parse::<u32>() {
                    let t = f64::from(millic) / 1000.0;
                    if (0.0..150.0).contains(&t) {
                        return Some(t);
                    }
                }
            }
        }
    }
    None
}

fn read_cpu_usage() -> Option<f64> {
    let (idle1, total1) = parse_cpu_stat()?;
    thread::sleep(Duration::from_millis(150));
    let (idle2, total2) = parse_cpu_stat()?;

    let delta_total = total2.saturating_sub(total1);
    let delta_idle = idle2.saturating_sub(idle1);

    if delta_total == 0 {
        return Some(0.0);
    }
    let total_u32 = u32::try_from(delta_total).unwrap_or(u32::MAX);
    let idle_u32 = u32::try_from(delta_idle).unwrap_or(u32::MAX);
    let total_f = f64::from(total_u32).max(1.0);
    let idle_f = f64::from(idle_u32);
    let ratio = (idle_f / total_f).clamp(0.0, 1.0);
    Some(((1.0 - ratio) * 100.0).clamp(0.0, 100.0))
}

fn parse_cpu_stat() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let line = content.lines().next()?;
    let mut parts = line.split_whitespace();
    parts.next();
    let values: Vec<u64> = parts.filter_map(|v| v.parse().ok()).collect();
    if values.len() < 4 {
        return None;
    }
    let idle = values[3];
    let total: u64 = values.iter().sum();
    Some((idle, total))
}

fn get_hostname() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .map_or_else(|_| "localhost".to_string(), |s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_low_battery_thresholds_descending() {
        let mut prev = 255u8;
        for &t in LOW_BATTERY_THRESHOLDS {
            assert!(t < prev);
            prev = t;
        }
    }

    #[test]
    fn test_parse_cpu_stat_reads_proc() {
        let result = parse_cpu_stat();
        assert!(result.is_some());
    }
}
