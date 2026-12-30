<div align="center">

# tayori

**Send clean Telegram notifications, alerts, and interactive approval requests straight from your terminal or scripts.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/tayori/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=telegram&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/tayori/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/tayori?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/monitor.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.png" alt="tayori showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/check-circle.svg?color=%23a6e3a1" width="16" height="16" /> | **Phone Approvals** | Pause scripts or AI tasks until you tap Approve or Reject in Telegram. |
| <img src="https://api.iconify.design/lucide/bell-ring.svg?color=%2389b4fa" width="16" height="16" /> | **Clean Alert Cards** | Send completion notices, warnings, and piped logs without formatting breaks. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23f9e2af" width="16" height="16" /> | **Token Protection** | Hides bot tokens and credentials from errors, logs, and debug output. |
| <img src="https://api.iconify.design/lucide/battery-charging.svg?color=%23cba6f7" width="16" height="16" /> | **System Events** | Optional boot, SSH login, battery alerts, and a local webhook listener. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/tayori/main/install.sh | bash
```

Configure and update anytime:

```bash
tayori config
tayori update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/tayori.git
cd tayori && cargo build --release
install -Dm 755 target/release/tayori ~/.local/bin/tayori
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
tayori ask -i "Deploy update?"               # Wait for Approve/Reject tap
tayori done "Backup finished cleanly."       # Send completion card
tayori alert "Disk usage at 90%" --level warn# Send warning card
cargo test 2>&1 | tayori pipe --title "Tests"# Forward command output
tayori serve --port 9119                     # Start local webhook listener
```

Interactive `ask -i` exits `0` on Approve, `1` on Reject, and `2` on timeout.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
