use url::Url;
use zar_storage::{ProviderKind, Settings};

pub use crate::error::AppError;

pub const DEEPSEEK_URL: &str = "https://api.deepseek.com";
pub const ANTHROPIC_URL: &str = "https://api.anthropic.com";
const SERVICE: &str = "zar-masasi";

pub trait KeyVault: Send + Sync {
    fn get(&self, account: &str) -> Result<Option<String>, AppError>;
    fn set(&self, account: &str, key: &str) -> Result<(), AppError>;
}

/// The vault entry of a connection. It names the server, so a key saved for
/// one address is never sent to another.
pub fn account(s: &Settings) -> Result<String, AppError> {
    let (kind, address) = match s.provider {
        ProviderKind::Deepseek => ("deepseek", DEEPSEEK_URL),
        ProviderKind::Anthropic => ("anthropic", ANTHROPIC_URL),
        ProviderKind::OpenaiCompat => ("openai_compat", s.base_url.trim()),
    };
    let url = Url::parse(address).map_err(|_| AppError::new("insecure_url"))?;
    Ok(format!("{kind}:{}", url.origin().ascii_serialization()))
}

/// Credential store of the operating system.
pub struct SystemVault;

const VAULT: AppError = AppError::new("vault");

impl KeyVault for SystemVault {
    fn get(&self, account: &str) -> Result<Option<String>, AppError> {
        match keyring::Entry::new(SERVICE, account).and_then(|e| e.get_password()) {
            Ok(key) => Ok(Some(key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(VAULT),
        }
    }

    fn set(&self, account: &str, key: &str) -> Result<(), AppError> {
        keyring::Entry::new(SERVICE, account).and_then(|e| e.set_password(key)).map_err(|_| VAULT)
    }
}
