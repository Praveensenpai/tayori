use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "tayori",
    about = "便り (tayori) — Aesthetic Telegram notifications and agent alert CLI",
    version
)]
pub struct Cli {
    #[arg(long, global = true, help = "Override Telegram bot token")]
    pub token: Option<String>,

    #[arg(long, global = true, help = "Override Telegram target chat ID")]
    pub chat_id: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

impl std::fmt::Debug for Cli {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let token_repr = self.token.as_ref().map(|_| "[REDACTED]");
        f.debug_struct("Cli")
            .field("token", &token_repr)
            .field("chat_id", &self.chat_id)
            .field("command", &self.command)
            .finish()
    }
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Send an AI approval request card (e.g. "Should I proceed?")
    Ask(AskArgs),
    /// Send an AI task completion or milestone card
    Done {
        /// Summary of completed task
        summary: String,
        /// Optional category or title header
        #[arg(short, long)]
        title: Option<String>,
    },
    /// Send a high-priority warning or error alert
    Alert {
        /// Alert message body
        message: String,
        /// Optional category or title header
        #[arg(short, long)]
        title: Option<String>,
        /// Alert level: info, success, warn, error
        #[arg(short, long, default_value = "error")]
        level: String,
    },
    /// Send a custom notification message
    Send {
        /// Message text to dispatch
        message: String,
        /// Optional category or title header
        #[arg(short, long)]
        title: Option<String>,
        /// Alert level: info, success, warn, error
        #[arg(short, long, default_value = "info")]
        level: String,
    },
    /// Read piped logs from stdin and send as code block
    Pipe {
        /// Optional category or title header
        #[arg(short, long)]
        title: Option<String>,
        /// Alert level: info, success, warn, error
        #[arg(short, long, default_value = "info")]
        level: String,
    },
    /// Send system boot notification
    Boot,
    /// Send SSH or PAM user login security alert
    Login(LoginArgs),
    /// Send AC power plug/unplug event (udev trigger)
    Power {
        /// Power state: "plugged" or "unplugged"
        #[arg(long)]
        status: String,
    },
    /// Start daemon monitoring battery discharge thresholds
    BatteryWatch,
    /// Start local HTTP webhook server on port 9119
    Serve {
        /// Port to bind webhook server
        #[arg(short, long, default_value_t = 9119)]
        port: u16,
    },
    /// Install systemd boot units and PAM login hooks
    InstallHooks,
    /// Send audio dub stripping event notification
    AudioStrip(AudioStripArgs),
    /// Interactively or automatically configure Telegram bot credentials
    Config(ConfigArgs),
    /// Check GitHub Releases and update tayori to the latest version
    Update {
        /// Skip confirmation prompt and install immediately
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

#[derive(Args, Debug, Clone)]
pub struct AskArgs {
    /// Approval question or decision details
    pub question: String,

    /// Optional category or title header
    #[arg(short, long)]
    pub title: Option<String>,

    /// Wait for interactive mobile approval via Telegram inline buttons
    #[arg(short, long)]
    pub interactive: bool,

    /// Timeout in seconds to wait for mobile approval in interactive mode
    #[arg(long, default_value_t = 300)]
    pub timeout: u64,
}

#[derive(Args, Clone, Default)]
pub struct ConfigArgs {
    /// Telegram bot token (skips prompt if provided)
    #[arg(long)]
    pub token: Option<String>,

    /// Telegram target chat ID (skips detection if provided)
    #[arg(long)]
    pub chat_id: Option<String>,

    /// Skip dispatching test verification message
    #[arg(long)]
    pub no_test: bool,
}

impl std::fmt::Debug for ConfigArgs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let token_repr = self.token.as_ref().map(|_| "[REDACTED]");
        f.debug_struct("ConfigArgs")
            .field("token", &token_repr)
            .field("chat_id", &self.chat_id)
            .field("no_test", &self.no_test)
            .finish()
    }
}

#[derive(Args, Debug, Clone)]
pub struct LoginArgs {
    /// Logged in username
    #[arg(long)]
    pub user: Option<String>,
    /// Client remote IP
    #[arg(long)]
    pub ip: Option<String>,
    /// Service name (e.g. sshd)
    #[arg(long)]
    pub service: Option<String>,
    /// TTY name (e.g. pts/0)
    #[arg(long)]
    pub tty: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct AudioStripArgs {
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub origin: String,
    #[arg(long)]
    pub kept: String,
    #[arg(long)]
    pub stripped: String,
    #[arg(long)]
    pub prev_size: String,
    #[arg(long)]
    pub new_size: String,
    #[arg(long)]
    pub reclaimed: String,
}
