//! API keys in the OS keyring (Windows Credential Manager / macOS Keychain).
use chartlens_core::secrets::SecretStore;

pub const SERVICE: &str = "ChartLensAI";

pub struct KeyringSecrets;

impl SecretStore for KeyringSecrets {
    fn get(&self, name: &str) -> Option<String> {
        keyring::Entry::new(SERVICE, name).ok()?.get_password().ok().filter(|s| !s.is_empty())
    }
    fn set(&self, name: &str, value: &str) -> Result<(), String> {
        keyring::Entry::new(SERVICE, name).and_then(|e| e.set_password(value)).map_err(|e| chartlens_core::redact::redact(&e.to_string()))
    }
    fn delete(&self, name: &str) -> Result<(), String> {
        match keyring::Entry::new(SERVICE, name).and_then(|e| e.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}
