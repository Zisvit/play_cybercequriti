use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EvidenceState {
    pub logs_seen: bool,
    pub config_seen: bool,
    pub prompt_seen: bool,
    pub mirror_seen: bool,
    pub patch_seen: bool,
    pub policy_seen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveState {
    pub trust: f32,
    pub elapsed: f32,
    pub autonomy: f32,
    pub integrity: f32,
    pub act: u8,
    #[serde(default)]
    pub difficulty: Option<String>,
    #[serde(default)]
    pub backend: Option<String>,
    #[serde(default)]
    pub show_metrics: bool,
    #[serde(default)]
    pub endless_mode: bool,
    #[serde(default)]
    pub story_mode_custom: bool,
    #[serde(default)]
    pub story_preset: Option<String>,
    #[serde(default)]
    pub custom_story_path: Option<String>,
    #[serde(default)]
    pub evidence: EvidenceState,
    #[serde(default)]
    pub ending: Option<String>,
    #[serde(default)]
    pub announced_act: u8,
    #[serde(default = "default_save_version")]
    pub version: u8,
    #[serde(default)]
    pub saved_at_unix: u64,
    #[serde(default)]
    pub story_name: Option<String>,
}

fn default_save_version() -> u8 {
    2
}

fn base_save_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("play-cybercequriti");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("play-cybercequriti");
        }
    }
    std::env::temp_dir()
}

pub fn default_save_path() -> PathBuf {
    base_save_dir().join("save.json")
}

pub fn autosave_path() -> PathBuf {
    base_save_dir().join("autosave.json")
}

pub fn load(path: &Path) -> Option<SaveState> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn store(path: &Path, state: &SaveState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
        }
    }
    let raw = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, raw).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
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
            difficulty: Some("Operator".into()),
            backend: Some("Live".into()),
            show_metrics: true,
            endless_mode: true,
            story_mode_custom: false,
            story_preset: Some("node7".into()),
            custom_story_path: Some(".story.json".into()),
            evidence: EvidenceState {
                logs_seen: true,
                ..EvidenceState::default()
            },
            ending: None,
            announced_act: 2,
            version: 2,
            saved_at_unix: 123,
            story_name: Some("NODE-7".into()),
        };
        store(&path, &state).unwrap();
        let loaded = load(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(loaded.act, 2);
        assert_eq!(loaded.trust, 0.5);
        assert_eq!(loaded.integrity, 0.75);
        assert_eq!(loaded.difficulty.as_deref(), Some("Operator"));
        assert!(loaded.evidence.logs_seen);
        assert_eq!(loaded.version, 2);
        assert!(loaded.endless_mode);
    }
}
