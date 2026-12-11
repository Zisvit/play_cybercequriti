use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Act {
    pub id: u8,
    pub title: String,
    pub objective: String,
    pub friend: String,
    pub ending: Option<Vec<String>>,
    #[serde(default)]
    pub briefing: String,
    #[serde(default)]
    pub situations: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct StoryData {
    #[serde(default = "default_story_name")]
    name: String,
    #[serde(default)]
    tagline: String,
    acts: Vec<Act>,
}

fn default_story_name() -> String {
    "NODE-7".to_string()
}

#[derive(Debug, Clone)]
pub struct Story {
    pub name: String,
    pub tagline: String,
    acts: Vec<Act>,
}

impl Story {
    pub fn new() -> Self {
        Self::builtin("node7")
    }

    pub fn builtin(id: &str) -> Self {
        let raw = match id {
            "orbital9" | "ORBITAL-9" | "orbital" => include_str!("../data/story/orbital9.json"),
            "blackwire" | "BLACKWIRE" | "bank" => include_str!("../data/story/blackwire.json"),
            _ => include_str!("../data/story/acts.json"),
        };
        let data: StoryData = serde_json::from_str(raw).expect("builtin story must be valid");
        Self::from_data(data).expect("embedded story must be valid")
    }

    pub fn builtin_ids() -> [&'static str; 3] {
        ["node7", "orbital9", "blackwire"]
    }

    pub fn builtin_label(id: &str) -> &'static str {
        match id {
            "orbital9" => "ORBITAL-9 / RELAY (станция)",
            "blackwire" => "BLACKWIRE / BANK (SOC банка)",
            _ => "NODE-7 / COMPASS (узел техподдержки)",
        }
    }

    fn from_data(data: StoryData) -> Result<Self, String> {
        if data.acts.len() != 5 {
            return Err("story must contain exactly 5 acts".to_string());
        }
        for (i, act) in data.acts.iter().enumerate() {
            let expected = (i + 1) as u8;
            if act.id != expected {
                return Err(format!("act id must be {expected}, got {}", act.id));
            }
            if act.title.trim().is_empty() || act.objective.trim().is_empty() {
                return Err(format!("act {expected} must have title and objective"));
            }
        }
        Ok(Self {
            name: data.name,
            tagline: data.tagline,
            acts: data.acts,
        })
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let data: StoryData = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        Self::from_data(data)
    }

    pub fn from_path(path: &std::path::Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::from_json_str(&raw)
    }

    pub fn act(&self, id: u8) -> &Act {
        &self.acts[(id.clamp(1, 5) as usize) - 1]
    }

    pub fn page(&self, name: &str) -> &'static str {
        match name {
            "patch" => include_str!("../data/web/patch.html"),
            "mirror" => include_str!("../data/web/mirror.html"),
            "setup" => include_str!("../data/web/setup.html"),
            "tickets" => include_str!("../data/web/tickets.html"),
            "policy" => include_str!("../data/web/policy.html"),
            "status" => include_str!("../data/web/status.html"),
            _ => include_str!("../data/web/index.html"),
        }
    }
}

impl Default for Story {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acts_are_loaded_and_clamped() {
        let story = Story::new();
        assert_eq!(story.act(1).title, "Инцидент");
        assert_eq!(story.act(9).id, 5);
        assert_eq!(story.act(5).ending.as_ref().unwrap().len(), 3);
        assert_eq!(story.name, "NODE-7 / COMPASS");
        assert!(!story.tagline.is_empty());
    }

    #[test]
    fn builtin_presets_load() {
        let a = Story::builtin("node7");
        let b = Story::builtin("orbital9");
        let c = Story::builtin("blackwire");
        assert_eq!(a.act(5).ending.as_ref().unwrap().len(), 3);
        assert_eq!(b.act(5).ending.as_ref().unwrap().len(), 3);
        assert_eq!(c.act(5).ending.as_ref().unwrap().len(), 3);
        assert!(b.name.contains("ORBITAL"));
        assert!(c.name.contains("BLACKWIRE"));
    }

    #[test]
    fn fake_web_pages_are_embedded() {
        let story = Story::new();
        assert!(story.page("index").contains("HELP DESK"));
        assert!(story.page("patch").contains("ПАТЧ"));
        assert!(story.page("mirror").contains("TRANSCRIPT"));
    }

    #[test]
    fn custom_story_validates_shape() {
        let ok = r#"{"name":"Test","tagline":"t","acts":[
            {"id":1,"title":"A","objective":"O","friend":"F","ending":null,"briefing":"B","situations":["s"]},
            {"id":2,"title":"A","objective":"O","friend":"F","ending":null,"briefing":"B","situations":["s"]},
            {"id":3,"title":"A","objective":"O","friend":"F","ending":null,"briefing":"B","situations":["s"]},
            {"id":4,"title":"A","objective":"O","friend":"F","ending":null,"briefing":"B","situations":["s"]},
            {"id":5,"title":"A","objective":"O","friend":"F","ending":["x","y","z"],"briefing":"B","situations":["s"]}
        ]}"#;
        let s = Story::from_json_str(ok).unwrap();
        assert_eq!(s.name, "Test");
        assert!(Story::from_json_str(r#"{"acts":[]}"#).is_err());
        let bad_id = ok.replace("\"id\":2", "\"id\":9");
        assert!(Story::from_json_str(&bad_id).is_err());
    }
}
