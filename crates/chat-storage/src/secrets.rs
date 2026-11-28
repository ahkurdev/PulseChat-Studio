use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("keyring error: {0}")]
    Keyring(String),
}

pub trait SecretStore: Send + Sync {
    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn delete_secret(&self, key: &str) -> Result<(), SecretError>;
}

pub struct KeyringSecretStore {
    service: String,
}

impl KeyringSecretStore {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }
}

impl SecretStore for KeyringSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError> {
        let entry =
            keyring::Entry::new(&self.service, key).map_err(|e| SecretError::Keyring(e.to_string()))?;
        match entry.get_password() {
            Ok(val) => Ok(Some(val)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(SecretError::Keyring(e.to_string())),
        }
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let entry =
            keyring::Entry::new(&self.service, key).map_err(|e| SecretError::Keyring(e.to_string()))?;
        if value.trim().is_empty() {
            return self.delete_secret(key);
        }
        entry
            .set_password(value)
            .map_err(|e| SecretError::Keyring(e.to_string()))
    }

    fn delete_secret(&self, key: &str) -> Result<(), SecretError> {
        let entry =
            keyring::Entry::new(&self.service, key).map_err(|e| SecretError::Keyring(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(SecretError::Keyring(e.to_string())),
        }
    }
}

#[derive(Default, Clone)]
pub struct MemorySecretStore {
    map: Arc<Mutex<HashMap<String, String>>>,
}

impl SecretStore for MemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self.map.lock().unwrap().get(key).cloned())
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let mut guard = self.map.lock().unwrap();
        if value.trim().is_empty() {
            guard.remove(key);
        } else {
            guard.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }

    fn delete_secret(&self, key: &str) -> Result<(), SecretError> {
        self.map.lock().unwrap().remove(key);
        Ok(())
    }
}
