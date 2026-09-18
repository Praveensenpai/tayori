pub mod ai;
pub mod cli;
pub mod domain;
pub mod error;
pub mod infra;

pub use domain::{AlertLevel, AudioStripPayload, CardPayload, TayoriConfig};
pub use error::{Result, TayoriError};

pub struct TayoriClient {
    config: TayoriConfig,
}

impl TayoriClient {
    #[must_use]
    pub const fn new(config: TayoriConfig) -> Self {
        Self { config }
    }

    /// Loads a client from configuration.
    ///
    /// # Errors
    /// Returns `TayoriError::Config` if configuration is missing or invalid.
    pub fn load() -> Result<Self> {
        let config = TayoriConfig::load()?;
        Ok(Self::new(config))
    }

    #[must_use]
    pub const fn config(&self) -> &TayoriConfig {
        &self.config
    }

    /// Dispatches an approval request card to Telegram.
    ///
    /// # Errors
    /// Returns `TayoriError` if message dispatch fails.
    pub fn ask(&self, question: &str, title: Option<&str>) -> Result<()> {
        ai::ask(&self.config, question, title)
    }

    /// Dispatches a task completion card to Telegram.
    ///
    /// # Errors
    /// Returns `TayoriError` if message dispatch fails.
    pub fn done(&self, summary: &str, title: Option<&str>) -> Result<()> {
        ai::done(&self.config, summary, title)
    }

    /// Dispatches an alert card at the specified level.
    ///
    /// # Errors
    /// Returns `TayoriError` if message dispatch fails.
    pub fn alert(&self, message: &str, title: Option<&str>, level: AlertLevel) -> Result<()> {
        ai::alert(&self.config, message, title, level)
    }

    /// Dispatches a structured card to Telegram.
    ///
    /// # Errors
    /// Returns `TayoriError` if message dispatch fails.
    pub fn send_card(&self, card: &CardPayload) -> Result<()> {
        infra::telegram::send_card(&self.config, card)
    }

    /// Sends raw text to Telegram.
    ///
    /// # Errors
    /// Returns `TayoriError` if message dispatch fails.
    pub fn send_raw(&self, text: &str) -> Result<()> {
        infra::telegram::send_alert(&self.config, text)
    }
}

/// Convenience function: loads config and dispatches an approval question.
///
/// # Errors
/// Returns `TayoriError` if config loading or dispatch fails.
pub fn ask_approval(question: &str) -> Result<()> {
    let client = TayoriClient::load()?;
    client.ask(question, None)
}

/// Convenience function: loads config and dispatches a task completion notification.
///
/// # Errors
/// Returns `TayoriError` if config loading or dispatch fails.
pub fn notify_done(summary: &str) -> Result<()> {
    let client = TayoriClient::load()?;
    client.done(summary, None)
}

/// Convenience function: loads config and dispatches an info alert.
///
/// # Errors
/// Returns `TayoriError` if config loading or dispatch fails.
pub fn send_alert(message: &str) -> Result<()> {
    let client = TayoriClient::load()?;
    client.alert(message, None, AlertLevel::Info)
}
