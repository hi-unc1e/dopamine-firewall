use crate::state::{Config, Session};
use serde_json;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn open(dir: PathBuf) -> (Store, Vec<Session>, Config) {
        let _ = fs::create_dir_all(&dir);
        let sessions = Self::load(&dir.join("sessions.json")).unwrap_or_default();
        let config = Self::load(&dir.join("config.json")).unwrap_or_default();
        (Store { dir }, sessions, config)
    }

    fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
        let raw = fs::read_to_string(path).ok()?;
        match serde_json::from_str(&raw) {
            Ok(v) => Some(v),
            Err(_) => {
                let _ = fs::rename(path, path.with_extension("json.bak"));
                None
            }
        }
    }

    pub fn save_sessions(&self, sessions: &[Session]) -> std::io::Result<()> {
        self.save("sessions.json", sessions)
    }

    pub fn save_config(&self, config: &Config) -> std::io::Result<()> {
        self.save("config.json", config)
    }

    fn save<T: serde::Serialize + ?Sized>(&self, name: &str, value: &T) -> std::io::Result<()> {
        let path = self.dir.join(name);
        let tmp = self.dir.join(format!("{}.tmp", name));
        let json = serde_json::to_string_pretty(value)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "dfw-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn ses(id: &str) -> Session {
        Session {
            id: id.into(),
            concept: "概念".repeat(8),
            essay: String::new(),
            started_at: 1,
            completed_at: Some(2),
            abandoned: false,
            chars: 0,
            writing_ms: 0,
            released_until: None,
        }
    }

    #[test]
    fn roundtrip_sessions_and_config() {
        let dir = tmp();
        let (store, _, _) = Store::open(dir.clone());
        store.save_sessions(&[ses("a")]).unwrap();
        store
            .save_config(&Config { writing_minutes: 9, ..Default::default() })
            .unwrap();
        let (_, sessions, config) = Store::open(dir.clone());
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, "a");
        assert_eq!(config.writing_minutes, 9);
    }

    #[test]
    fn corrupt_file_backed_up_and_reset() {
        let dir = tmp();
        fs::write(dir.join("sessions.json"), "{{{ 不是 json").unwrap();
        let (_, sessions, _) = Store::open(dir.clone());
        assert!(sessions.is_empty());
        assert!(dir.join("sessions.json.bak").exists());
    }
}
