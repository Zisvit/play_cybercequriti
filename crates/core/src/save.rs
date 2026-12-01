use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveState {
    pub trust: f32,
    pub elapsed: f32,
    pub autonomy: f32,
    pub integrity: f32,
    pub act: u8,
}

pub fn load(path: &Path) -> Option<SaveState> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn store(path: &Path, state: &SaveState) -> Result<(), String> {
    let raw = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    std::fs::write(path, raw).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_roundtrip() {
        let path = std::env::temp_dir().join("play-cybercequriti-save-test.json");
        let state = SaveState {
            trust: 0.5,
            elapsed: 42.0,
            autonomy: 0.25,
            integrity: 0.75,
            act: 2,
        };
        store(&path, &state).unwrap();
        let loaded = load(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(loaded.act, 2);
        assert_eq!(loaded.trust, 0.5);
        assert_eq!(loaded.integrity, 0.75);
    }
}
