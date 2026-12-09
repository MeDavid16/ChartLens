//! Secret storage interface. The app uses the OS keyring; tests use memory.
use std::collections::HashMap;
use std::sync::Mutex;

pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Option<String>;
    fn set(&self, name: &str, value: &str) -> Result<(), String>;
    fn delete(&self, name: &str) -> Result<(), String>;
}

#[derive(Default)]
pub struct MemorySecrets(Mutex<HashMap<String, String>>);

impl SecretStore for MemorySecrets {
    fn get(&self, name: &str) -> Option<String> { self.0.lock().unwrap().get(name).cloned() }
    fn set(&self, name: &str, value: &str) -> Result<(), String> { self.0.lock().unwrap().insert(name.into(), value.into()); Ok(()) }
    fn delete(&self, name: &str) -> Result<(), String> { self.0.lock().unwrap().remove(name); Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_secrets_roundtrip() {
        let s = MemorySecrets::default();
        assert_eq!(s.get("provider:gemini"), None);
        s.set("provider:gemini", "k1").unwrap();
        assert_eq!(s.get("provider:gemini").as_deref(), Some("k1"));
        s.delete("provider:gemini").unwrap();
        assert_eq!(s.get("provider:gemini"), None);
    }
}
