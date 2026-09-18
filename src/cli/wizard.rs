use crate::cli::args::ConfigArgs;
use crate::domain::TayoriConfig;
use crate::infra::telegram::{
    fetch_latest_chat, send_verification_card, verify_bot_token, BotInfo,
};
use colored::Colorize;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// Runs the interactive or CLI-flagged configuration wizard.
///
/// # Errors
/// Returns error if validation, input reading, or saving fails.
pub fn run_wizard(args: ConfigArgs) -> Result<(), Box<dyn std::error::Error>> {
    print_banner();

    let existing = TayoriConfig::load().ok();
    let (token, bot) = resolve_bot(args.token, existing.as_ref())?;
    let bot_user = bot.username.unwrap_or_else(|| bot.first_name.clone());

    let chat_id = resolve_chat_id(args.chat_id, &token, &bot_user, existing.as_ref())?;

    let new_config = TayoriConfig {
        bot_token: token,
        chat_id,
        session_cooldown_mins: existing.map_or(30, |c| c.session_cooldown_mins),
    };

    verify_and_save(&new_config, &bot_user, args.no_test)?;
    Ok(())
}

fn print_banner() {
    println!(
        "\n  {}",
        "✉️ 便り (Tayori) Configuration Setup".bold().cyan()
    );
    println!(
        "  {}\n",
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".dimmed()
    );
}

fn resolve_bot(
    token_arg: Option<String>,
    existing: Option<&TayoriConfig>,
) -> Result<(String, BotInfo), Box<dyn std::error::Error>> {
    let mut candidate = token_arg;

    loop {
        let token = match candidate.take() {
            Some(t) if !t.trim().is_empty() => t.trim().to_string(),
            _ => prompt_token(existing)?,
        };

        print!("  {} Validating token with Telegram API… ", "⚡".yellow());
        let _ = io::stdout().flush();

        match verify_bot_token(&token) {
            Ok(bot) => {
                let display_name = bot.username.as_deref().unwrap_or(&bot.first_name);
                println!("{} (@{})", "✔ Bot verified:".green().bold(), display_name);
                return Ok((token, bot));
            }
            Err(e) => {
                println!("{}", "✖ Invalid token".red().bold());
                eprintln!("    Error: {e}");
                print!("  Would you like to try entering the token again? [Y/n] ");
                let _ = io::stdout().flush();
                let retry = read_stdin_line()?.to_lowercase();
                if retry == "n" || retry == "no" {
                    return Err("Configuration cancelled by user".into());
                }
            }
        }
    }
}

fn prompt_token(existing: Option<&TayoriConfig>) -> Result<String, io::Error> {
    println!("  {}", "Step 1: Telegram Bot Token".bold());
    println!(
        "  {}",
        "Create a bot via @BotFather on Telegram to obtain an HTTP API token.".dimmed()
    );

    let prompt_label = existing.map_or_else(
        || "  Enter Bot Token: ".to_string(),
        |c| {
            format!(
                "  Enter Bot Token [current: {}…]: ",
                c.bot_token.chars().take(8).collect::<String>()
            )
        },
    );

    print!("{prompt_label}");
    let _ = io::stdout().flush();
    let line = read_stdin_line()?;
    if line.trim().is_empty() {
        if let Some(c) = existing {
            return Ok(c.bot_token.clone());
        }
    }
    Ok(line.trim().to_string())
}

fn resolve_chat_id(
    chat_id_arg: Option<String>,
    token: &str,
    bot_user: &str,
    existing: Option<&TayoriConfig>,
) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(cid) = chat_id_arg {
        if !cid.trim().is_empty() {
            return Ok(cid.trim().to_string());
        }
    }

    println!("\n  {}", "Step 2: Connect Chat & Target Chat ID".bold());
    println!(
        "  {}",
        "Telegram requires you to initiate a chat before the bot can message you.".dimmed()
    );
    println!(
        "  {} Open Telegram, search for {} and send ANY message (e.g. /start)",
        "👉".cyan(),
        format!("@{bot_user}").bold()
    );

    let manual_hint = existing.map_or_else(
        || "Press [Enter] to auto-detect incoming message, or type Chat ID directly: ".to_string(),
        |c| {
            format!(
                "Press [Enter] to auto-detect, or type Chat ID [current: {}]: ",
                c.chat_id
            )
        },
    );

    print!("\n  {manual_hint}");
    let _ = io::stdout().flush();
    let line = read_stdin_line()?;
    let trimmed = line.trim();

    if !trimmed.is_empty() {
        return Ok(trimmed.to_string());
    }

    if let Some(detected) = poll_for_chat_id(token, bot_user) {
        return Ok(detected);
    }

    if let Some(c) = existing {
        println!("  {} Keeping existing Chat ID: {}", "ℹ".blue(), c.chat_id);
        return Ok(c.chat_id.clone());
    }

    print!("  Enter your Telegram Chat ID manually: ");
    let _ = io::stdout().flush();
    let manual = read_stdin_line()?.trim().to_string();
    if manual.is_empty() {
        return Err("Chat ID cannot be empty".into());
    }
    Ok(manual)
}

fn poll_for_chat_id(token: &str, bot_user: &str) -> Option<String> {
    println!(
        "\n  {} Waiting for a message to @{bot_user} (up to 30s)…",
        "⏳".yellow().bold()
    );

    for i in 1..=15 {
        thread::sleep(Duration::from_secs(2));
        match fetch_latest_chat(token) {
            Ok(Some(chat)) => {
                println!(
                    "  {} Detected message from {} (Chat ID: {})",
                    "✔".green().bold(),
                    chat.display_name.cyan(),
                    chat.id.to_string().bold()
                );
                return Some(chat.id.to_string());
            }
            Ok(None) => {
                print!("\r  {} Polling Telegram API… ({}/15)", "•".dimmed(), i);
                let _ = io::stdout().flush();
            }
            Err(_) => {}
        }
    }

    println!("\n  {} No incoming message detected.", "⚠".yellow().bold());
    None
}

fn verify_and_save(
    config: &TayoriConfig,
    bot_user: &str,
    no_test: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !no_test {
        println!("\n  {}", "Step 3: Verification Test".bold());
        print!(
            "  {} Sending test card to chat {}… ",
            "📤".cyan(),
            config.chat_id
        );
        let _ = io::stdout().flush();

        match send_verification_card(config, bot_user) {
            Ok(()) => {
                println!("{}", "✔ Delivered successfully!".green().bold());
            }
            Err(e) => {
                println!("{}", "✖ Delivery failed".red().bold());
                eprintln!("    {e}");
                print!("  Save configuration anyway? [y/N] ");
                let _ = io::stdout().flush();
                let ans = read_stdin_line()?.to_lowercase();
                if ans != "y" && ans != "yes" {
                    return Err("Setup aborted".into());
                }
            }
        }
    }

    println!("\n  {}", "Step 4: Save Configuration".bold());
    config.save()?;
    println!(
        "  {} Saved to ~/.config/tayori/config.toml\n",
        "✔".green().bold()
    );
    println!(
        "  {} 便り (Tayori) is fully configured and ready!\n",
        "✨".green().bold()
    );
    Ok(())
}

fn read_stdin_line() -> Result<String, io::Error> {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer)?;
    Ok(buffer)
}
