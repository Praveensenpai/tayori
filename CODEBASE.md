# CODEBASE.md: tayori Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/ai.rs` (Role: general, Lines: 149)
- **Responsibility**: Core general logic in src/ai.rs
- **Imports**: use crate :: domain :: { AlertLevel , ApprovalDecision , CardPayload , TayoriConfig } , use crate :: error :: Result , use crate :: infra :: approval :: { build_inline_keyboard , generate_nonce , poll_approval , send_card_with_keyboard , ApprovalContext , } , use crate :: infra :: telegram :: send_card , use reqwest :: blocking :: Client , use std :: io :: Read , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn ask (config : & TayoriConfig , question : & str , title : Option < & str >) -> Result < () >
  fn ask_interactive (config : & TayoriConfig , question : & str , title : Option < & str > , timeout_secs : u64 ,) -> Result < ApprovalDecision >
  fn done (config : & TayoriConfig , summary : & str , title : Option < & str >) -> Result < () >
  fn alert (config : & TayoriConfig , message : & str , title : Option < & str > , level : AlertLevel ,) -> Result < () >
  fn pipe (config : & TayoriConfig , title : Option < & str > , level : AlertLevel) -> Result < () >
  ```

### `src/cli/args.rs` (Role: cli, Lines: 160)
- **Responsibility**: Core cli logic in src/cli/args.rs
- **Imports**: use clap :: { Args , Parser , Subcommand } 
- **Types & Enums**:
  ```rust
  pub struct Cli
  pub enum Commands
  pub struct AskArgs
  pub struct ConfigArgs
  pub struct LoginArgs
  pub struct AudioStripArgs
  ```

### `src/cli/wizard.rs` (Role: cli, Lines: 245)
- **Responsibility**: Core cli logic in src/cli/wizard.rs
- **Imports**: use crate :: cli :: args :: ConfigArgs , use crate :: domain :: TayoriConfig , use crate :: infra :: telegram :: { fetch_latest_chat , send_verification_card , verify_bot_token , BotInfo , } , use colored :: Colorize , use std :: io :: { self , Write } , use std :: thread , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn run_wizard (args : ConfigArgs) -> Result < () , Box < dyn std :: error :: Error > >
  ```

### `src/cli.rs` (Role: cli, Lines: 4)
- **Responsibility**: Core cli logic in src/cli.rs
- **Imports**: pub use args :: { Cli , Commands } 

### `src/domain/config.rs` (Role: domain, Lines: 142)
- **Responsibility**: Core domain logic in src/domain/config.rs
- **Imports**: use crate :: error :: { Result , TayoriError } , use serde :: { Deserialize , Serialize } , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct TayoriConfig
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (bot_token : impl Into < String > , chat_id : impl Into < String >) -> Self
  fn load () -> Result < Self >
  fn save (& self) -> Result < () >
  ```

### `src/domain/models.rs` (Role: domain, Lines: 112)
- **Responsibility**: Core domain logic in src/domain/models.rs
- **Imports**: use serde :: { Deserialize , Serialize } 
- **Types & Enums**:
  ```rust
  pub enum AlertLevel
  pub struct CardPayload
  pub enum ApprovalDecision
  pub struct AudioStripPayload
  ```
- **Public Functions & Signatures**:
  ```rust
  fn badge (& self) -> & 'static str
  fn default_category (& self) -> & 'static str
  ```

### `src/domain.rs` (Role: domain, Lines: 5)
- **Responsibility**: Core domain logic in src/domain.rs
- **Imports**: pub use config :: TayoriConfig , pub use models :: { AlertLevel , ApprovalDecision , AudioStripPayload , CardPayload } 

### `src/error.rs` (Role: general, Lines: 61)
- **Responsibility**: Core general logic in src/error.rs
- **Imports**: use std :: fmt 
- **Types & Enums**:
  ```rust
  pub enum TayoriError
  ```

### `src/infra/approval.rs` (Role: infra, Lines: 321)
- **Responsibility**: Core infra logic in src/infra/approval.rs
- **Imports**: use crate :: domain :: { ApprovalDecision , CardPayload , TayoriConfig } , use crate :: error :: { Result , TayoriError } , use crate :: infra :: telegram :: format_card , use reqwest :: blocking :: Client , use serde_json :: json , use std :: time :: { Duration , Instant } 
- **Types & Enums**:
  ```rust
  pub struct ApprovalContext
  ```
- **Public Functions & Signatures**:
  ```rust
  fn generate_nonce () -> String
  fn build_inline_keyboard (nonce : & str) -> serde_json :: Value
  fn send_card_with_keyboard (config : & TayoriConfig , card : & CardPayload , reply_markup : & serde_json :: Value ,) -> Result < i64 >
  fn answer_callback (client : & Client , token : & str , callback_id : & str , text : & str) -> Result < () >
  fn edit_message_card (client : & Client , config : & TayoriConfig , message_id : i64 , card : & CardPayload ,) -> Result < () >
  fn poll_approval (client : & Client , config : & TayoriConfig , ctx : & ApprovalContext < '_ > ,) -> Result < ApprovalDecision >
  ```

### `src/infra/hooks.rs` (Role: infra, Lines: 191)
- **Responsibility**: Core infra logic in src/infra/hooks.rs
- **Imports**: use std :: fs , use std :: path :: Path , use std :: process :: Command 
- **Public Functions & Signatures**:
  ```rust
  fn install_hooks (bin_path : & Path)
  ```

### `src/infra/power.rs` (Role: infra, Lines: 230)
- **Responsibility**: Core infra logic in src/infra/power.rs
- **Imports**: use crate :: domain :: { CardPayload , TayoriConfig } , use crate :: error :: Result , use crate :: infra :: telegram :: send_card , use std :: fs , use std :: path :: Path , use std :: thread , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn send_power_event (config : & TayoriConfig , status : & str) -> Result < () >
  fn run_battery_watch (config : & TayoriConfig) -> Result < () >
  ```

### `src/infra/server.rs` (Role: infra, Lines: 166)
- **Responsibility**: Core infra logic in src/infra/server.rs
- **Imports**: use crate :: domain :: { AlertLevel , CardPayload , TayoriConfig } , use crate :: error :: { Result , TayoriError } , use crate :: infra :: telegram :: send_card , use serde :: Deserialize , use std :: io :: { BufRead , BufReader , Read , Write } , use std :: net :: { TcpListener , TcpStream } , use std :: sync :: Arc , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn run_server (config : & TayoriConfig , port : u16) -> Result < () >
  ```

### `src/infra/session.rs` (Role: infra, Lines: 84)
- **Responsibility**: Core infra logic in src/infra/session.rs
- **Imports**: use std :: fs , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn is_session_suppressed (ip : & str , cooldown_mins : u64) -> bool
  fn record_session_login (ip : & str)
  ```

### `src/infra/system.rs` (Role: infra, Lines: 305)
- **Responsibility**: Core infra logic in src/infra/system.rs
- **Imports**: use crate :: domain :: { AudioStripPayload , CardPayload , TayoriConfig } , use crate :: error :: Result , use crate :: infra :: session , use crate :: infra :: telegram :: send_card , use std :: fs , use std :: mem :: MaybeUninit , use std :: process :: Command , use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub struct LoginOptions
  ```
- **Public Functions & Signatures**:
  ```rust
  fn send_boot_notification (config : & TayoriConfig) -> Result < () >
  fn send_login_notification (config : & TayoriConfig , opts : & LoginOptions) -> Result < () >
  fn send_audio_strip_notification (config : & TayoriConfig , payload : & AudioStripPayload ,) -> Result < () >
  ```

### `src/infra/telegram.rs` (Role: infra, Lines: 282)
- **Responsibility**: Core infra logic in src/infra/telegram.rs
- **Imports**: use crate :: domain :: { CardPayload , TayoriConfig } , use crate :: error :: { Result , TayoriError } , use reqwest :: blocking :: Client , use std :: fmt :: Write as _ , use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub struct BotInfo
  pub struct DetectedChat
  ```
- **Public Functions & Signatures**:
  ```rust
  fn escape_html (input : & str) -> String
  fn format_card (card : & CardPayload) -> String
  fn verify_bot_token (token : & str) -> Result < BotInfo >
  fn fetch_latest_chat (token : & str) -> Result < Option < DetectedChat > >
  fn send_telegram_raw (client : & Client , token : & str , chat_id : & str , text : & str) -> Result < () >
  fn send_verification_card (config : & TayoriConfig , bot_username : & str) -> Result < () >
  fn send_alert (config : & TayoriConfig , text : & str) -> Result < () >
  fn send_card (config : & TayoriConfig , card : & CardPayload) -> Result < () >
  ```

### `src/infra.rs` (Role: infra, Lines: 7)
- **Responsibility**: Core infra logic in src/infra.rs

### `src/lib.rs` (Role: general, Lines: 100)
- **Responsibility**: Core general logic in src/lib.rs
- **Imports**: pub use domain :: { AlertLevel , AudioStripPayload , CardPayload , TayoriConfig } , pub use error :: { Result , TayoriError } 
- **Types & Enums**:
  ```rust
  pub struct TayoriClient
  ```
- **Public Functions & Signatures**:
  ```rust
  const fn new (config : TayoriConfig) -> Self
  fn load () -> Result < Self >
  const fn config (& self) -> & TayoriConfig
  fn ask (& self , question : & str , title : Option < & str >) -> Result < () >
  fn done (& self , summary : & str , title : Option < & str >) -> Result < () >
  fn alert (& self , message : & str , title : Option < & str > , level : AlertLevel) -> Result < () >
  fn send_card (& self , card : & CardPayload) -> Result < () >
  fn send_raw (& self , text : & str) -> Result < () >
  fn ask_approval (question : & str) -> Result < () >
  fn notify_done (summary : & str) -> Result < () >
  fn send_alert (message : & str) -> Result < () >
  ```

### `src/main.rs` (Role: general, Lines: 248)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use clap :: Parser , use colored :: Colorize , use std :: process :: ExitCode , use tayori :: cli :: args :: { AskArgs , AudioStripArgs , Commands , LoginArgs } , use tayori :: cli :: Cli , use tayori :: domain :: { AlertLevel , ApprovalDecision , AudioStripPayload , TayoriConfig } , use tayori :: infra :: system :: LoginOptions , use tayori :: { ai , infra } 

### `src/self_update/json.rs` (Role: general, Lines: 108)
- **Responsibility**: Core general logic in src/self_update/json.rs

### `src/self_update/tests.rs` (Role: general, Lines: 82)
- **Responsibility**: Core general logic in src/self_update/tests.rs
- **Imports**: use super :: * 

### `src/self_update.rs` (Role: general, Lines: 370)
- **Responsibility**: Core general logic in src/self_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: { self , IsTerminal , Write } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: sync :: mpsc :: { self , Receiver } , use std :: thread , use std :: time :: { SystemTime , UNIX_EPOCH } , use json :: { extract_assets , extract_json_bool , extract_json_string , extract_json_u64 } 
- **Types & Enums**:
  ```rust
  pub struct UpdateState
  pub struct ReleaseInfo
  ```
- **Public Functions & Signatures**:
  ```rust
  fn current_version () -> & 'static str
  fn parse_semver (raw : & str) -> Option < (u64 , u64 , u64) >
  fn is_newer_version (current : & str , candidate : & str) -> bool
  fn update_state_path () -> PathBuf
  fn load_update_state (path : & Path) -> UpdateState
  fn save_update_state (path : & Path , state : & UpdateState) -> Result < () , String >
  fn should_check_for_update (state : & UpdateState , now : u64) -> bool
  fn parse_release_json (raw : & str , os : & str , arch : & str) -> Result < ReleaseInfo , String >
  fn fetch_latest_release () -> Result < ReleaseInfo , String >
  fn check_update_if_due () -> Option < ReleaseInfo >
  fn spawn_background_check () -> Option < Receiver < ReleaseInfo > >
  fn report_if_ready (rx : Option < Receiver < ReleaseInfo > >)
  fn install_release_to (release : & ReleaseInfo , target_exe : & Path) -> Result < () , String >
  fn run_update_cli (auto_yes : bool) -> Result < () , String >
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
