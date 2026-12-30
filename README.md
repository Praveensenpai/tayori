<div align="center">

# Tayori · 便り

Get a Telegram message when a task finishes or needs your approval.

[![Download](https://img.shields.io/badge/Download-89b4fa?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/tayori/releases/latest) [![Get help](https://img.shields.io/badge/Get_help-cba6f7?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/tayori/issues)

</div>

## Get started

Create a Telegram bot with [BotFather](https://t.me/BotFather). Keep the bot token private.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/tayori/main/install.sh | bash
```

## Try it out

Run `tayori config` to connect your bot. Send yourself a test message with `tayori done "Backup finished"`.

To wait for a reply, use `tayori ask -i "Start the next backup?"`.

<details>
<summary>Commands</summary>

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

</details>

<details>
<summary>Settings</summary>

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

</details>

<details>
<summary>Use Tayori in a Rust project</summary>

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

</details>

[License](LICENSE)
