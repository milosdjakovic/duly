use crate::config::AppConfig;

/// This computer's app settings: recent vaults, history, agents, appearance (decision 0032).
/// Adapter: `config.toml` in the app's data folder (`ConfigStore`); the server keeps its own.
pub trait Settings: Send {
    /// Never fails: startup must go on. A message says what went wrong, if anything did.
    fn load(&self) -> (AppConfig, Option<String>);
    fn save(&self, config: &AppConfig) -> Result<(), String>;
}
