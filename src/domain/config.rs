use crate::error::{Result, TayoriError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TayoriConfig {
    pub bot_token: String,
    pub chat_id: String,
    #[serde(default = "default_cooldown")]
    pub session_cooldown_mins: u64,
}

impl std::fmt::Debug for TayoriConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TayoriConfig")
            .field("bot_token", &"[REDACTED]")
            .field("chat_id", &self.chat_id)
            .field("session_cooldown_mins", &self.session_cooldown_mins)
            .finish()
    }
}

const fn default_cooldown() -> u64 {
    30
}

#[derive(Debug, Deserialize)]
struct WrapperConfig {
    telegram: Option<TayoriConfig>,
}

impl TayoriConfig {
    #[must_use]
    pub fn new(bot_token: impl Into<String>, chat_id: impl Into<String>) -> Self {
        Self {
            bot_token: bot_token.into(),
            chat_id: chat_id.into(),
            session_cooldown_mins: default_cooldown(),
        }
    }

    /// Loads configuration from environment variables or config files.
    ///
    /// # Errors
    /// Returns `TayoriError::Config` if required credentials are missing.
    pub fn load() -> Result<Self> {
        // 1. Check environment variables
        if let (Ok(token), Ok(chat)) = (get_env_token(), get_env_chat_id()) {
            return Ok(Self {
                bot_token: token,
                chat_id: chat,
                session_cooldown_mins: get_env_cooldown().unwrap_or_else(default_cooldown),
            });
        }

        // 2. Check ~/.config/tayori/config.toml
        if let Some(cfg) = load_from_dir("tayori")? {
            return Ok(cfg);
        }

        // 3. Fallback to ~/.config/ryoiki
        if let Some(cfg) = load_from_dir("ryoiki")? {
            return Ok(cfg);
        }

        // 4. Fallback to ~/.config/qbittorrent
        if let Some(cfg) = load_from_dir("qbittorrent")? {
            return Ok(cfg);
        }

        Err(TayoriError::Config(
            "Telegram credentials not configured. Please set TAYORI_BOT_TOKEN and TAYORI_CHAT_ID \
             environment variables or configure ~/.config/tayori/config.toml"
                .to_string(),
        ))
    }

    /// Saves configuration to `~/.config/tayori/config.toml`.
    ///
    /// # Errors
    /// Returns `TayoriError` if filesystem operations fail.
    pub fn save(&self) -> Result<()> {
        let home = std::env::var("HOME")
            .map_err(|_| TayoriError::Config("HOME environment variable not set".to_string()))?;
        let dir = PathBuf::from(home).join(".config/tayori");
        std::fs::create_dir_all(&dir)?;

        let toml_str = format!(
            "[telegram]\nbot_token = \"{}\"\nchat_id = \"{}\"\nsession_cooldown_mins = {}\n",
            self.bot_token, self.chat_id, self.session_cooldown_mins
        );
        std::fs::write(dir.join("config.toml"), toml_str)?;
        Ok(())
    }
}

fn get_env_token() -> std::result::Result<String, std::env::VarError> {
    std::env::var("TAYORI_BOT_TOKEN").or_else(|_| std::env::var("TELEGRAM_BOT_TOKEN"))
}

fn get_env_chat_id() -> std::result::Result<String, std::env::VarError> {
    std::env::var("TAYORI_CHAT_ID").or_else(|_| std::env::var("TELEGRAM_CHAT_ID"))
}

fn get_env_cooldown() -> Option<u64> {
    std::env::var("TAYORI_SESSION_COOLDOWN_MINS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
}

fn load_from_dir(app_name: &str) -> Result<Option<TayoriConfig>> {
    let Ok(home) = std::env::var("HOME") else {
        return Ok(None);
    };
    let dir = Path::new(&home).join(".config").join(app_name);

    let toml_path = dir.join("config.toml");
    if toml_path.exists() {
        let contents = std::fs::read_to_string(&toml_path)?;
        if let Ok(wrapper) = toml::from_str::<WrapperConfig>(&contents) {
            if let Some(cfg) = wrapper.telegram {
                return Ok(Some(cfg));
            }
        }
        if let Ok(direct) = toml::from_str::<TayoriConfig>(&contents) {
            return Ok(Some(direct));
        }
    }

    let json_path = dir.join("telegram.json");
    if json_path.exists() {
        let contents = std::fs::read_to_string(&json_path)?;
        if let Ok(direct) = serde_json::from_str::<TayoriConfig>(&contents) {
            return Ok(Some(direct));
        }
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tayori_config_defaults() {
        let cfg = TayoriConfig::new("token123", "chat456");
        assert_eq!(cfg.bot_token, "token123");
        assert_eq!(cfg.chat_id, "chat456");
        assert_eq!(cfg.session_cooldown_mins, 30);
    }
}
