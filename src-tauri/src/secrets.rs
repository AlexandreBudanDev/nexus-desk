//! Storage for secrets (OAuth client credentials, access and refresh tokens).
//!
//! Release builds use the operating system keychain. Debug builds use a file in the app data
//! directory instead: macOS ties keychain access to the binary's signature, so an unsigned
//! binary that is recompiled on every change would prompt for access each time.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::error::{AppError, AppResult};

const SERVICE: &str = "com.alexandrebudan.nexusdesk";
const DEV_FILE: &str = "secrets.dev.json";

pub struct Secrets(Backend);

enum Backend {
    Keychain,
    File { path: PathBuf, lock: Mutex<()> },
    #[cfg(test)]
    Memory(Mutex<HashMap<String, String>>),
}

impl Secrets {
    pub fn for_app(data_dir: &Path) -> Self {
        if cfg!(debug_assertions) {
            Self(Backend::File {
                path: data_dir.join(DEV_FILE),
                lock: Mutex::new(()),
            })
        } else {
            Self(Backend::Keychain)
        }
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self(Backend::Memory(Mutex::new(HashMap::new())))
    }

    pub fn get(&self, key: &str) -> AppResult<Option<String>> {
        match &self.0 {
            Backend::Keychain => match keychain_entry(key)?.get_password() {
                Ok(value) => Ok(Some(value)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(error) => Err(secret_error(error)),
            },
            Backend::File { path, lock } => {
                let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                Ok(read_file(path)?.remove(key))
            }
            #[cfg(test)]
            Backend::Memory(map) => Ok(map.lock().unwrap().get(key).cloned()),
        }
    }

    pub fn set(&self, key: &str, value: &str) -> AppResult<()> {
        match &self.0 {
            Backend::Keychain => keychain_entry(key)?.set_password(value).map_err(secret_error),
            Backend::File { path, lock } => {
                let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                let mut values = read_file(path)?;
                values.insert(key.to_string(), value.to_string());
                write_file(path, &values)
            }
            #[cfg(test)]
            Backend::Memory(map) => {
                map.lock().unwrap().insert(key.to_string(), value.to_string());
                Ok(())
            }
        }
    }

    pub fn delete(&self, key: &str) -> AppResult<()> {
        match &self.0 {
            Backend::Keychain => match keychain_entry(key)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(error) => Err(secret_error(error)),
            },
            Backend::File { path, lock } => {
                let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                let mut values = read_file(path)?;
                if values.remove(key).is_some() {
                    write_file(path, &values)?;
                }
                Ok(())
            }
            #[cfg(test)]
            Backend::Memory(map) => {
                map.lock().unwrap().remove(key);
                Ok(())
            }
        }
    }
}

fn keychain_entry(key: &str) -> AppResult<keyring::Entry> {
    keyring::Entry::new(SERVICE, key).map_err(secret_error)
}

fn secret_error(error: keyring::Error) -> AppError {
    AppError::Secret(error.to_string())
}

fn read_file(path: &Path) -> AppResult<HashMap<String, String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text).unwrap_or_default()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(error.into()),
    }
}

fn write_file(path: &Path, values: &HashMap<String, String>) -> AppResult<()> {
    let text = serde_json::to_string(values).map_err(|error| AppError::Secret(error.to_string()))?;
    std::fs::write(path, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_backend_round_trip() {
        let dir = std::env::temp_dir().join(format!("nexus-desk-secrets-{}", crate::db::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let secrets = Secrets(Backend::File {
            path: dir.join(DEV_FILE),
            lock: Mutex::new(()),
        });

        assert_eq!(secrets.get("a").unwrap(), None);
        secrets.set("a", "one").unwrap();
        secrets.set("b", "two").unwrap();
        secrets.set("a", "three").unwrap();
        assert_eq!(secrets.get("a").unwrap().as_deref(), Some("three"));
        secrets.delete("a").unwrap();
        secrets.delete("missing").unwrap();
        assert_eq!(secrets.get("a").unwrap(), None);
        assert_eq!(secrets.get("b").unwrap().as_deref(), Some("two"));

        std::fs::remove_dir_all(dir).unwrap();
    }
}
