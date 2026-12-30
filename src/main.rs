const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/tayori",
    "tayori",
    env!("CARGO_PKG_VERSION"),
    "TAYORI_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "tayori-x86_64-unknown-linux-gnu.tar.gz",
));

use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;
use tayori::cli::args::{AskArgs, AudioStripArgs, Commands, LoginArgs};
use tayori::cli::Cli;
use tayori::domain::{AlertLevel, ApprovalDecision, AudioStripPayload, TayoriConfig};
use tayori::infra::system::LoginOptions;
use tayori::{ai, infra};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let skip_check = matches!(
        cli.command,
        Commands::Update { .. } | Commands::Serve { .. } | Commands::BatteryWatch
    );
    let update_rx = if skip_check {
        None
    } else {
        koushin::spawn_background_check(&UPDATE)
    };
    let result = run(cli);
    koushin::report_if_ready(&UPDATE, update_rx);
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("  {} {e}", "✖".red().bold());
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut config = TayoriConfig::load().unwrap_or_else(|_| TayoriConfig::new("", ""));

    if let Some(t) = cli.token {
        config.bot_token = t;
    }
    if let Some(c) = cli.chat_id {
        config.chat_id = c;
    }

    if let Commands::Config(args) = cli.command {
        tayori::cli::wizard::run_wizard(args)?;
        return Ok(ExitCode::SUCCESS);
    }

    if let Commands::Update { yes } = cli.command {
        koushin::run_update_cli(&UPDATE, yes)
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        return Ok(ExitCode::SUCCESS);
    }

    if let Commands::InstallHooks = cli.command {
        let exe = std::env::current_exe()?;
        infra::hooks::install_hooks(&exe);
        return Ok(ExitCode::SUCCESS);
    }

    if config.bot_token.is_empty() || config.chat_id.is_empty() {
        return Err(
            "Telegram credentials not found. Please configure ~/.config/tayori/config.toml \
             or set TAYORI_BOT_TOKEN and TAYORI_CHAT_ID."
                .into(),
        );
    }

    match cli.command {
        Commands::Serve { port } => {
            infra::server::run_server(&config, port)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::BatteryWatch => {
            println!("  {} Starting Tayori battery watcher…", "▶".cyan().bold());
            infra::power::run_battery_watch(&config)?;
            Ok(ExitCode::SUCCESS)
        }
        cmd => handle_message_command(cmd, &config),
    }
}

fn handle_ask(
    config: &TayoriConfig,
    args: &AskArgs,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    if !args.interactive {
        ai::ask(config, &args.question, args.title.as_deref())?;
        println!("  {} Approval request sent to Telegram", "✔".green().bold());
        return Ok(ExitCode::SUCCESS);
    }

    println!(
        "  {} Approval card dispatched to Telegram. Awaiting mobile response…",
        "▶".cyan().bold()
    );
    let decision =
        ai::ask_interactive(config, &args.question, args.title.as_deref(), args.timeout)?;

    match decision {
        ApprovalDecision::Approved => {
            println!(
                "  {} Operator APPROVED the request on mobile",
                "✔".green().bold()
            );
            Ok(ExitCode::SUCCESS)
        }
        ApprovalDecision::Rejected => {
            eprintln!(
                "  {} Operator REJECTED the request on mobile",
                "✖".red().bold()
            );
            Ok(ExitCode::from(1))
        }
        ApprovalDecision::TimedOut => {
            eprintln!(
                "  {} Approval request timed out after {}s",
                "⏱".yellow().bold(),
                args.timeout
            );
            Ok(ExitCode::from(2))
        }
    }
}

fn send_alert_cmd(
    config: &TayoriConfig,
    message: &str,
    title: Option<&str>,
    level: &str,
    default_level: AlertLevel,
    notice: &str,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let lvl = level.parse::<AlertLevel>().unwrap_or(default_level);
    ai::alert(config, message, title, lvl)?;
    println!("  {} {notice}", "✔".green().bold());
    Ok(ExitCode::SUCCESS)
}

fn send_pipe_cmd(
    config: &TayoriConfig,
    title: Option<&str>,
    level: &str,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let lvl = level.parse::<AlertLevel>().unwrap_or(AlertLevel::Info);
    ai::pipe(config, title, lvl)?;
    println!("  {} Piped input sent to Telegram", "✔".green().bold());
    Ok(ExitCode::SUCCESS)
}

fn handle_done_cmd(
    config: &TayoriConfig,
    summary: &str,
    title: Option<&str>,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    ai::done(config, summary, title)?;
    println!(
        "  {} Completion notice sent to Telegram",
        "✔".green().bold()
    );
    Ok(ExitCode::SUCCESS)
}

fn handle_message_command(
    cmd: Commands,
    config: &TayoriConfig,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cmd {
        Commands::Ask(ref args) => handle_ask(config, args),
        Commands::Done { summary, title } => handle_done_cmd(config, &summary, title.as_deref()),
        Commands::Alert {
            message,
            title,
            level,
        } => send_alert_cmd(
            config,
            &message,
            title.as_deref(),
            &level,
            AlertLevel::Error,
            "Alert sent to Telegram",
        ),
        Commands::Send {
            message,
            title,
            level,
        } => send_alert_cmd(
            config,
            &message,
            title.as_deref(),
            &level,
            AlertLevel::Info,
            "Notification sent to Telegram",
        ),
        Commands::Pipe { title, level } => send_pipe_cmd(config, title.as_deref(), &level),
        Commands::Boot => {
            infra::system::send_boot_notification(config)?;
            println!("  {} Boot alert sent to Telegram", "✔".green().bold());
            Ok(ExitCode::SUCCESS)
        }
        Commands::Login(args) => handle_login(config, args).map(|()| ExitCode::SUCCESS),
        Commands::Power { status } => {
            infra::power::send_power_event(config, &status)?;
            println!(
                "  {} Power event ({status}) sent to Telegram",
                "✔".green().bold()
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::AudioStrip(args) => handle_audio_strip(config, args).map(|()| ExitCode::SUCCESS),
        Commands::InstallHooks
        | Commands::Serve { .. }
        | Commands::BatteryWatch
        | Commands::Config(_)
        | Commands::Update { .. } => Ok(ExitCode::SUCCESS),
    }
}

fn handle_login(config: &TayoriConfig, args: LoginArgs) -> Result<(), Box<dyn std::error::Error>> {
    let opts = LoginOptions {
        user: args.user,
        ip: args.ip,
        service: args.service,
        tty: args.tty,
    };
    infra::system::send_login_notification(config, &opts)?;
    Ok(())
}

fn handle_audio_strip(
    config: &TayoriConfig,
    args: AudioStripArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let payload = AudioStripPayload {
        title: args.title,
        origin: args.origin,
        kept: args.kept,
        stripped: args.stripped,
        prev_size: args.prev_size,
        new_size: args.new_size,
        reclaimed: args.reclaimed,
    };
    infra::system::send_audio_strip_notification(config, &payload)?;
    println!(
        "  {} Audio strip notice sent to Telegram",
        "✔".green().bold()
    );
    Ok(())
}
