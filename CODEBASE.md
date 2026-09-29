# CODEBASE.md: Tayori (便り) Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
CLI Invocations (main.rs, cli/args.rs) / Crate Consumer (lib.rs)
   │
   ├──> AI Workflows (ai.rs: ask, done, alert, pipe)
   ├──> Hardware & Power (infra/power.rs: udev ac online/offline, battery-watch)
   ├──> Security & System (infra/system.rs: boot, login, session deduplication)
   ├──> Webhook Listener (infra/server.rs: TCP server listening on :9119)
   └──> Installation Engine (infra/hooks.rs: systemd unit, PAM hook, udev rule generators)
          │
          ▼
   Domain Models & Config (domain/models.rs: CardPayload, AlertLevel; domain/config.rs: TayoriConfig)
          │
          ▼
   Telegram Transport Layer (infra/telegram.rs: escape_html, format_card, send_telegram_raw)
          │
          ▼
   Remote Telegram Bot API (HTTPS POST /sendMessage)
```

## 2. Global Constraints & Architecture Patterns
- **Language**: Rust 2021 edition.
- **Architectural Rules**:
  - Hard Limits: <400 lines/file (soft 300), <60 lines/fn (soft 40), max 4 parameters, max 3 nesting depth.
  - Zero Tolerance: 0 warnings (`-D warnings`), no `#[allow(...)]`, zero production `unwrap()`/`expect()`.
  - Modern module structure: `name.rs` alongside `name/` directory (no `mod.rs`).
- **Target Distribution**: Standalone Linux binary (`x86_64` and `aarch64`) + reusable Rust library crate.

## 3. Module & Interface Skeleton

### Entrypoint & Public Library

#### `src/main.rs` (Role: CLI Router, Lines: ~125)
- **Responsibility**: Parses CLI arguments via Clap, resolves config overrides, and dispatches to appropriate module runners.
- **Public Functions**: `fn main() -> ExitCode`, `fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>>`.

#### `src/lib.rs` (Role: Library Root / Public API, Lines: ~95)
- **Responsibility**: Exposes reusable Rust crate client and top-level helpers.
- **Types**: `pub struct TayoriClient { config: TayoriConfig }`.
- **Public Functions**:
  - `pub fn TayoriClient::load() -> Result<Self>`
  - `pub fn TayoriClient::ask(&self, question: &str, title: Option<&str>) -> Result<()>`
  - `pub fn TayoriClient::done(&self, summary: &str, title: Option<&str>) -> Result<()>`
  - `pub fn TayoriClient::alert(&self, message: &str, title: Option<&str>, level: AlertLevel) -> Result<()>`
  - `pub fn TayoriClient::send_card(&self, card: &CardPayload) -> Result<()>`
  - `pub fn ask_approval(question: &str) -> Result<()>`
  - `pub fn notify_done(summary: &str) -> Result<()>`
  - `pub fn send_alert(message: &str) -> Result<()>`

#### `src/error.rs` (Role: Error Handling, Lines: ~65)
- **Responsibility**: Centralized typed errors.
- **Types**: `pub enum TayoriError { Config, Network, Telegram, Io, Server, Custom }`.

### Domain Layer (`src/domain/`)

#### `src/domain/models.rs` (Role: Domain Entities, Lines: ~112)
- **Responsibility**: Pure types for alert severity, approval decisions, and card payloads.
- **Types**:
  - `pub enum AlertLevel { Info, Success, Warn, Error, Ask, Done }`
  - `pub enum ApprovalDecision { Approved, Rejected, TimedOut }`
  - `pub struct CardPayload { category, badge, fields, body }`
  - `pub struct AudioStripPayload { title, origin, kept, stripped, prev_size, new_size, reclaimed }`

#### `src/domain/config.rs` (Role: Credential & Setting Resolution, Lines: ~120)
- **Responsibility**: Cascade loader inspecting env vars (`TAYORI_*`/`TELEGRAM_*`), `~/.config/tayori/config.toml`, and `~/.config/ryoiki/config.toml`.
- **Types**: `pub struct TayoriConfig { bot_token, chat_id, session_cooldown_mins }`.
- **Public Functions**: `pub fn TayoriConfig::load() -> Result<Self>`, `pub fn TayoriConfig::save(&self) -> Result<()>`.

### Infrastructure Layer (`src/infra/`)

#### `src/infra/approval.rs` (Role: Interactive Telegram Approvals, Lines: ~302)
- **Responsibility**: Nonce generation, inline keyboard markup, callback query polling, and dynamic message editing.
- **Types**: `pub struct ApprovalContext<'a> { message_id, nonce, timeout_secs, card }`
- **Public Functions**:
  - `pub fn generate_nonce() -> String`
  - `pub fn build_inline_keyboard(nonce: &str) -> serde_json::Value`
  - `pub fn send_card_with_keyboard(config: &TayoriConfig, card: &CardPayload, reply_markup: &serde_json::Value) -> Result<i64>`
  - `pub fn answer_callback(client: &Client, token: &str, callback_id: &str, text: &str) -> Result<()>`
  - `pub fn edit_message_card(client: &Client, config: &TayoriConfig, message_id: i64, card: &CardPayload) -> Result<()>`
  - `pub fn poll_approval(client: &Client, config: &TayoriConfig, ctx: &ApprovalContext<'_>) -> Result<ApprovalDecision>`

#### `src/infra/telegram.rs` (Role: Telegram API Client & Card Formatter, Lines: ~282)
- **Responsibility**: HTML entity escaping, message formatting, bot token validation (`getMe`), and chat ID auto-detection (`getUpdates`).
- **Types**: `pub struct BotInfo { id, is_bot, first_name, username }`, `pub struct DetectedChat { id, display_name, username, chat_type }`
- **Public Functions**:
  - `pub fn escape_html(input: &str) -> String`
  - `pub fn format_card(card: &CardPayload) -> String`
  - `pub fn verify_bot_token(token: &str) -> Result<BotInfo>`
  - `pub fn fetch_latest_chat(token: &str) -> Result<Option<DetectedChat>>`
  - `pub fn send_verification_card(config: &TayoriConfig, bot_username: &str) -> Result<()>`
  - `pub fn send_telegram_raw(client: &Client, token: &str, chat_id: &str, text: &str) -> Result<()>`
  - `pub fn send_alert(config: &TayoriConfig, text: &str) -> Result<()>`
  - `pub fn send_card(config: &TayoriConfig, card: &CardPayload) -> Result<()>`

#### `src/infra/server.rs` (Role: Webhook HTTP Listener, Lines: ~165)
- **Responsibility**: Embedded HTTP server listening on `:9119` for `/notify` and `/alert` requests.
- **Public Functions**: `pub fn run_server(config: &TayoriConfig, port: u16) -> Result<()>`.

#### `src/infra/power.rs` (Role: Hardware Power & Battery Monitor, Lines: ~225)
- **Responsibility**: AC power plug/unplug event sender and battery threshold poller.
- **Public Functions**:
  - `pub fn send_power_event(config: &TayoriConfig, status: &str) -> Result<()>`
  - `pub fn run_battery_watch(config: &TayoriConfig) -> Result<()>`

#### `src/infra/session.rs` (Role: Session Deduplication, Lines: ~86)
- **Responsibility**: Cooldown tracking for login security alerts.
- **Public Functions**:
  - `pub fn is_session_suppressed(ip: &str, cooldown_mins: u64) -> bool`
  - `pub fn record_session_login(ip: &str)`

#### `src/infra/system.rs` (Role: System Event Notifiers, Lines: ~295)
- **Responsibility**: System boot, SSH/PAM login security, and audio strip notifications.
- **Public Functions**:
  - `pub fn send_boot_notification(config: &TayoriConfig) -> Result<()>`
  - `pub fn send_login_notification(config: &TayoriConfig, opts: &LoginOptions) -> Result<()>`
  - `pub fn send_audio_strip_notification(config: &TayoriConfig, payload: &AudioStripPayload) -> Result<()>`

#### `src/infra/hooks.rs` (Role: OS Hook Installer, Lines: ~160)
- **Responsibility**: Generates systemd boot/battery services, PAM SSH hooks, and udev rules.
- **Public Functions**: `pub fn install_hooks(bin_path: &Path)`.

### AI & Agent Integration (`src/ai.rs`)

#### `src/ai.rs` (Role: AI Agent Formatter & Stdin Pipe, Lines: ~149)
- **Responsibility**: Formats specialized cards for agent approval (`ask`, `ask_interactive`), task completion (`done`), and piped stdin (`pipe`).
- **Public Functions**:
  - `pub fn ask(config: &TayoriConfig, question: &str, title: Option<&str>) -> Result<()>`
  - `pub fn ask_interactive(config: &TayoriConfig, question: &str, title: Option<&str>, timeout_secs: u64) -> Result<ApprovalDecision>`
  - `pub fn done(config: &TayoriConfig, summary: &str, title: Option<&str>) -> Result<()>`
  - `pub fn alert(config: &TayoriConfig, message: &str, title: Option<&str>, level: AlertLevel) -> Result<()>`
  - `pub fn pipe(config: &TayoriConfig, title: Option<&str>, level: AlertLevel) -> Result<()>`

### CLI Subsystem (`src/cli/`)

#### `src/cli/args.rs` (Role: Clap CLI Definitions, Lines: ~154)
- **Responsibility**: Declares `Cli` parser and `Commands` enum (`Ask(AskArgs)`, `Done`, `Alert`, `Send`, `Pipe`, `Boot`, `Login`, `Power`, `BatteryWatch`, `Serve`, `InstallHooks`, `AudioStrip`, `Config`).
- **Types**: `pub struct AskArgs { question, title, interactive, timeout }`, `pub struct ConfigArgs { token, chat_id, no_test }`.

#### `src/cli/wizard.rs` (Role: Interactive Setup Wizard, Lines: ~245)
- **Responsibility**: Guides user through bot token verification via `getMe`, interactive message polling for Chat ID via `getUpdates`, test card dispatch, and saving configuration.
- **Public Functions**: `pub fn run_wizard(args: ConfigArgs) -> Result<(), Box<dyn std::error::Error>>`.

## 4. Execution Lifecycle Trace
1. CLI entrypoint invokes `main()`.
2. Parses CLI flags with Clap, extracting overrides (`--token`, `--chat-id`).
3. Loads `TayoriConfig` through priority cascade.
4. Executes matching handler (`ai::*`, `infra::*`).
5. Dispatches payload to Telegram Bot API with HTML escaping.
