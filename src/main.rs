use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;
use tayori::cli::args::{AudioStripArgs, Commands, LoginArgs};
use tayori::cli::Cli;
use tayori::domain::{AlertLevel, AudioStripPayload, TayoriConfig};
use tayori::infra::system::LoginOptions;
use tayori::{ai, infra};

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("  {} {e}", "✖".red().bold());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let mut config = TayoriConfig::load().unwrap_or_else(|_| TayoriConfig::new("", ""));

    if let Some(t) = cli.token {
        config.bot_token = t;
    }
    if let Some(c) = cli.chat_id {
        config.chat_id = c;
    }

    if let Commands::Config(args) = cli.command {
        return tayori::cli::wizard::run_wizard(args);
    }

    if let Commands::InstallHooks = cli.command {
        let exe = std::env::current_exe()?;
        infra::hooks::install_hooks(&exe);
        return Ok(());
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
        }
        Commands::BatteryWatch => {
            println!("  {} Starting Tayori battery watcher…", "▶".cyan().bold());
            infra::power::run_battery_watch(&config)?;
        }
        cmd => handle_message_command(cmd, &config)?,
    }
    Ok(())
}

fn handle_message_command(
    cmd: Commands,
    config: &TayoriConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Commands::Ask { question, title } => {
            ai::ask(config, &question, title.as_deref())?;
            println!("  {} Approval request sent to Telegram", "✔".green().bold());
        }
        Commands::Done { summary, title } => {
            ai::done(config, &summary, title.as_deref())?;
            println!(
                "  {} Completion notice sent to Telegram",
                "✔".green().bold()
            );
        }
        Commands::Alert {
            message,
            title,
            level,
        } => {
            let lvl = level.parse::<AlertLevel>().unwrap_or(AlertLevel::Error);
            ai::alert(config, &message, title.as_deref(), lvl)?;
            println!("  {} Alert sent to Telegram", "✔".green().bold());
        }
        Commands::Send {
            message,
            title,
            level,
        } => {
            let lvl = level.parse::<AlertLevel>().unwrap_or(AlertLevel::Info);
            ai::alert(config, &message, title.as_deref(), lvl)?;
            println!("  {} Notification sent to Telegram", "✔".green().bold());
        }
        Commands::Pipe { title, level } => {
            let lvl = level.parse::<AlertLevel>().unwrap_or(AlertLevel::Info);
            ai::pipe(config, title.as_deref(), lvl)?;
            println!("  {} Piped input sent to Telegram", "✔".green().bold());
        }
        Commands::Boot => {
            infra::system::send_boot_notification(config)?;
            println!("  {} Boot alert sent to Telegram", "✔".green().bold());
        }
        Commands::Login(args) => {
            handle_login(config, args)?;
        }
        Commands::Power { status } => {
            infra::power::send_power_event(config, &status)?;
            println!(
                "  {} Power event ({status}) sent to Telegram",
                "✔".green().bold()
            );
        }
        Commands::AudioStrip(args) => {
            handle_audio_strip(config, args)?;
        }
        Commands::InstallHooks
        | Commands::Serve { .. }
        | Commands::BatteryWatch
        | Commands::Config(_) => {}
    }
    Ok(())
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
