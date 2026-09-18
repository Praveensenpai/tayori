use std::fs;
use std::path::Path;
use std::process::Command;

pub fn install_hooks(bin_path: &Path) {
    install_boot_service(bin_path);
    install_pam_hook(bin_path);
    install_profile_hook(bin_path);
    install_power_hooks(bin_path);
}

fn render_system_unit(bin: &str) -> String {
    format!(
        "[Unit]\n\
        Description=Tayori System Boot Telegram Notification\n\
        After=network-online.target\n\
        Wants=network-online.target\n\n\
        [Service]\n\
        Type=oneshot\n\
        ExecStart={bin} boot\n\
        RemainAfterExit=yes\n\n\
        [Install]\n\
        WantedBy=multi-user.target\n"
    )
}

fn render_user_unit(bin: &str) -> String {
    format!(
        "[Unit]\n\
        Description=Tayori System Boot Telegram Notification\n\
        After=network.target network-online.target\n\
        Wants=network-online.target\n\n\
        [Service]\n\
        Type=oneshot\n\
        ExecStart={bin} boot\n\
        RemainAfterExit=yes\n\n\
        [Install]\n\
        WantedBy=default.target\n"
    )
}

fn render_battery_watch_service(bin: &str) -> String {
    format!(
        "[Unit]\n\
        Description=Tayori Low Battery Notification Daemon\n\
        After=network-online.target\n\
        Wants=network-online.target\n\n\
        [Service]\n\
        Type=simple\n\
        ExecStart={bin} battery-watch\n\
        Restart=always\n\
        RestartSec=30\n\n\
        [Install]\n\
        WantedBy=default.target\n"
    )
}

fn render_udev_power_rule(bin: &str) -> String {
    format!(
        "# Tayori AC Power Plug/Unplug notification rule\n\
        SUBSYSTEM==\"power_supply\", ATTR{{online}}==\"1\", RUN+=\"{bin} power --status plugged\"\n\
        SUBSYSTEM==\"power_supply\", ATTR{{online}}==\"0\", RUN+=\"{bin} power --status unplugged\"\n"
    )
}

fn render_bashrc_hook(bin: &str) -> String {
    format!(
        "\n# Tayori SSH login alert hook\n\
        if [ -n \"$SSH_CLIENT\" ] && [ -z \"$TAYORI_LOGIN_NOTIFIED\" ]; then\n\
            export TAYORI_LOGIN_NOTIFIED=1\n\
            ({bin} login >/dev/null 2>&1 &)\n\
        fi\n"
    )
}

fn install_boot_service(bin_path: &Path) {
    let path = Path::new("/etc/systemd/system/tayori-boot-notify.service");
    let bin = bin_path.display().to_string();
    let unit = render_system_unit(&bin);

    if fs::write(path, unit).is_ok() {
        let _ = Command::new("systemctl").args(["daemon-reload"]).output();
        let _ = Command::new("systemctl")
            .args(["enable", "tayori-boot-notify.service"])
            .output();
        println!("  ✔ Installed and enabled system tayori-boot-notify.service");
        return;
    }

    install_user_boot_service(bin_path);
}

fn install_user_boot_service(bin_path: &Path) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let user_dir = Path::new(&home).join(".config/systemd/user");
    let user_path = user_dir.join("tayori-boot-notify.service");
    let bin = bin_path.display().to_string();
    let user_unit = render_user_unit(&bin);

    if fs::create_dir_all(&user_dir).is_ok() && fs::write(&user_path, user_unit).is_ok() {
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        let _ = Command::new("systemctl")
            .args(["--user", "enable", "tayori-boot-notify.service"])
            .output();
        println!("  ✔ Installed and enabled user tayori-boot-notify.service");
    }
}

fn install_pam_hook(bin_path: &Path) {
    let pam_sshd = Path::new("/etc/pam.d/sshd");
    if pam_sshd.exists() {
        let script = format!(
            "#!/bin/sh\n\
            if [ \"$PAM_TYPE\" = \"open_session\" ] && [ -n \"$PAM_RHOST\" ]; then\n\
                {} login --user \"$PAM_USER\" --ip \"$PAM_RHOST\" --service \"$PAM_SERVICE\" --tty \"$PAM_TTY\" >/dev/null 2>&1 &\n\
            fi\n\
            exit 0\n",
            bin_path.display()
        );
        let hook_path = Path::new("/usr/local/bin/tayori-pam-login.sh");
        if fs::write(hook_path, script).is_ok() {
            let _ = Command::new("chmod")
                .args(["755", hook_path.to_str().unwrap_or_default()])
                .output();
            println!("  ✔ Installed PAM SSH login hook");
        }
    }
}

fn install_profile_hook(bin_path: &Path) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let bashrc = Path::new(&home).join(".bashrc");
    if bashrc.exists() {
        if let Ok(content) = fs::read_to_string(&bashrc) {
            if !content.contains("TAYORI_LOGIN_NOTIFIED") {
                let bin = bin_path.display().to_string();
                let hook = render_bashrc_hook(&bin);
                if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&bashrc) {
                    use std::io::Write;
                    let _ = file.write_all(hook.as_bytes());
                    println!("  ✔ Appended login notification hook to ~/.bashrc");
                }
            }
        }
    }
}

fn install_power_hooks(bin_path: &Path) {
    let bin = bin_path.display().to_string();
    let rule_content = render_udev_power_rule(&bin);
    let udev_path = Path::new("/etc/udev/rules.d/99-tayori-power.rules");
    if fs::write(udev_path, rule_content).is_ok() {
        let _ = Command::new("udevadm")
            .args(["control", "--reload"])
            .output();
        println!("  ✔ Installed udev AC power plug/unplug rule");
    }

    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let user_dir = Path::new(&home).join(".config/systemd/user");
    let service_path = user_dir.join("tayori-battery-watch.service");
    let service_content = render_battery_watch_service(&bin);

    if fs::create_dir_all(&user_dir).is_ok() && fs::write(&service_path, service_content).is_ok() {
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        let _ = Command::new("systemctl")
            .args(["--user", "enable", "--now", "tayori-battery-watch.service"])
            .output();
        println!("  ✔ Installed and started user tayori-battery-watch.service");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_system_unit() {
        let unit = render_system_unit("/usr/bin/tayori");
        assert!(unit.contains("ExecStart=/usr/bin/tayori boot"));
    }

    #[test]
    fn test_render_battery_watch_service() {
        let unit = render_battery_watch_service("/usr/bin/tayori");
        assert!(unit.contains("ExecStart=/usr/bin/tayori battery-watch"));
    }
}
