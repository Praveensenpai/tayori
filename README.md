<div align="center">

# ✉️ 便り (tayori) ✨
### *Aesthetic Telegram notifications and agent alert CLI & crate*

[![Latest Release](https://img.shields.io/github/v/release/Praveensenpai/tayori?style=for-the-badge&color=89b4fa)](https://github.com/Praveensenpai/tayori/releases)
[![Rust Edition](https://img.shields.io/badge/Rust-2021-DEA584?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/Praveensenpai/tayori)
[![License](https://img.shields.io/badge/License-MIT-a6e3a1?style=for-the-badge)](LICENSE)

**便り (tayori)** — *"Tidings, news, letters, or a message from afar."*  
An ultra-lightweight, zero-dependency, pure-Rust Telegram notification utility and agent alert dispatch engine. Designed for AI coding assistants (Antigravity, Claude Code, Cursor) to ping your phone for human-in-the-loop approvals, task milestones, and server monitoring.

<br>

[⚡ Quick Install](#-quick-start) • [✨ Features](#-key-features) • [🔄 Architecture](#-system-architecture) • [🤖 AI Agent Usage](#-ai-agent-workflows) • [💻 CLI Commands](#-cli-reference) • [🦀 Rust Crate](#-rust-crate-integration)

</div>

---

> [!TIP]
> **Zero Daemons Required · Standalone Single Binary · Instant Execution**  
> `tayori` runs everywhere with no runtime dependencies. From local laptops and cloud VMs to CI pipelines and headless servers, your phone buzzes immediately whenever your agents or servers need your attention.

---

## 🔄 System Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│  AI Coding Agents · CI Pipelines · Terminal Scripts · OS    │
│  (Antigravity / Claude Code / Cursor / udev / PAM / Cron)   │
└──────────────────────────────┬──────────────────────────────┘
                               │
            ┌──────────────────┼──────────────────┐
            │                  │                  │
            ▼                  ▼                  ▼
    tayori ask "..."   tayori done "..."   tayori alert "..."
    (Awaiting Review)  (Task Completed)    (Severity Warnings)
            │                  │                  │
            └──────────────────┼──────────────────┘
                               │
                               ▼
            ┌─────────────────────────────────────┐
            │      ✉️ 便り (Tayori) Engine        │
            │   · HTML Sanitization & Escaping    │
            │   · Aesthetic Card Formatter        │
            │   · Cascade Credential Resolver     │
            │   · Anti-Spam Session Deduplicator  │
            └──────────────────┬──────────────────┘
                               │
                               ▼
                💬 Telegram Bot API (HTML Cards)
                               │
                               ▼
                     📱 Your Phone / Watch
```

---

## 🚀 Quick Start

### 🪄 One-Liner Magic (Recommended)

Install `tayori` in seconds. The installer automatically detects your architecture (`x86_64` & `aarch64`), installs optional agent skills, and launches the interactive Telegram setup wizard to verify bot connectivity:

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/tayori/main/install.sh | bash
```

To configure, re-authenticate, or test your bot credentials anytime, run:

```bash
tayori config
```

<br>

### 🛠️ Building From Source

```bash
git clone https://github.com/Praveensenpai/tayori.git
cd tayori
cargo build --release
install -Dm 755 target/release/tayori ~/.local/bin/tayori
```

---

## ✨ Key Features

| Feature | Description |
|---|---|
| **🤖 AI Agent Approval Alerts** | Special `tayori ask` cards for AI agents pausing at critical decision points, ensuring you never miss a review while away. |
| **✨ Milestone & Task Notices** | Clean `tayori done` cards highlighting completion status, execution time, and summary logs. |
| **🛡️ Safe HTML Sanitization** | Automatic escaping of raw characters (`&`, `<`, `>`, `"`) to guarantee zero `HTTP 400 Bad Request` Telegram drops. |
| **📟 Stdin Log Pipe Stream** | Pipe compiler outputs or CI logs directly to Telegram with `... \| tayori pipe --title "Build Status"`. |
| **🔐 Security & Login Hooks** | Automated SSH / PAM session alerts with intelligent IP deduplication to prevent alert storms. |
| **🔋 Battery & Power Watcher** | Low-battery threshold alerts and AC plug/unplug hardware events via Linux sysfs and udev. |
| **🌐 Embedded Webhook Server** | Built-in HTTP listener (`:9119`) accepting standard JSON payloads (`/notify`, `/alert`) from scripts and `curl`. |
| **🦀 First-Class Rust Crate** | Import `tayori` directly into your Rust projects as a lightweight library dependency. |

---

## 🤖 AI Agent Workflows

When pairing with AI agents (Antigravity, Claude Code, Cursor, Aider):

### 1. Two-Way Interactive Approval via Mobile (`-i` / `--interactive`)

Blocks execution and awaits operator confirmation via Telegram inline buttons (`[✅ Approve]`, `[❌ Reject]`).
- **Exit 0**: Operator tapped `[✅ Approve]`
- **Exit 1**: Operator tapped `[❌ Reject]`
- **Exit 2**: Request timed out (`--timeout <SECS>`, default: 300s)

```bash
# Synchronously pause for human-in-the-loop mobile authorization:
if tayori ask -i "I have prepared the schema migration. Should I proceed with deploying?"; then
    cargo run -- --migrate
else
    echo "Action rejected or timed out by operator."
fi
```

### 2. Standard One-Way Approval Notice
```bash
tayori ask "I have staged the production database migration. Should I proceed?"
```

### 2. Declaring Milestones & Task Completion
```bash
tayori done "Refactoring complete! All 68 test targets are green." --title "Ryoiki CI"
```

### 3. Broadcasting Errors
```bash
tayori alert "Cargo build failed with exit code 101" --level error
```

### 4. Streaming Pipe Logs
```bash
cargo test 2>&1 | tayori pipe --title "Test Suite"
```

---

## 💻 CLI Reference

```bash
# General alerts
tayori send "Server disk usage reached 85%" --title "Disk Alert" --level warn

# System boot notification (retries up to 5 times until network is online)
tayori boot

# PAM / SSH security alert
tayori login --user "neko" --ip "192.168.1.50" --service "sshd" --tty "pts/1"

# Power event from udev
tayori power --status plugged

# Continuous battery watcher daemon
tayori battery-watch

# Local webhook HTTP listener
tayori serve --port 9119

# Install systemd boot units and PAM hooks
tayori install-hooks

# Interactive Telegram setup wizard
tayori config

# Non-interactive configuration with test dispatch
tayori config --token "BOT_TOKEN" --chat-id "CHAT_ID"
```

---

## ⚙️ Configuration

`tayori` provides an interactive setup wizard (`tayori config`) that validates your token with Telegram, auto-detects your Chat ID when you send a message, and delivers a verification card.

Configuration cascade order:

1. **CLI Flags**: `--token <TOKEN>` and `--chat-id <ID>`
2. **Environment Variables**:
   - `TAYORI_BOT_TOKEN` (or `TELEGRAM_BOT_TOKEN`)
   - `TAYORI_CHAT_ID` (or `TELEGRAM_CHAT_ID`)
3. **Config File (`~/.config/tayori/config.toml`)**:
   ```toml
   [telegram]
   bot_token = "123456789:ABCdefGhIJKlmNoPQRsTUVwxyZ"
   chat_id = "987654321"
   session_cooldown_mins = 30
   ```
4. **Interactive Setup Wizard**: Run `tayori config` to auto-generate this file.
5. **Fallback Config**: Automatically inspects `~/.config/ryoiki/config.toml` for seamless plug-and-play migration.

---

## 🦀 Rust Crate Integration

`tayori` can be included as a library dependency in your Rust codebases:

```toml
[dependencies]
tayori = { git = "https://github.com/Praveensenpai/tayori.git" }
```

```rust
use tayori::{TayoriClient, AlertLevel};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TayoriClient::load()?;

    // Ask for human-in-the-loop approval
    client.ask("Ready to publish release tag v0.1.0?", Some("Release Manager"))?;

    // Notify task completion
    client.done("Build & testing succeeded!", None)?;

    Ok(())
}
```

---

## 📜 License

Licensed under the [MIT License](LICENSE).  
Crafted with 🦀 by Praveen Senpai ([@Praveensenpai](https://github.com/Praveensenpai)).
