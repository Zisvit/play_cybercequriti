use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Act {
    pub id: u8,
    pub title: String,
    pub objective: String,
    pub friend: String,
    pub ending: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct StoryData {
    acts: Vec<Act>,
}

pub struct Story {
    acts: Vec<Act>,
}

impl Story {
    pub fn new() -> Self {
        let data: StoryData = serde_json::from_str(include_str!("../data/story/acts.json"))
            .expect("acts.json must be valid");
        Self { acts: data.acts }
    }

    pub fn act(&self, id: u8) -> &Act {
        &self.acts[(id.clamp(1, 5) as usize) - 1]
    }

    pub fn page(&self, name: &str) -> &'static str {
        match name {
            "patch" => include_str!("../data/web/patch.html"),
            "mirror" => include_str!("../data/web/mirror.html"),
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
    }

    #[test]
    fn fake_web_pages_are_embedded() {
        let story = Story::new();
        assert!(story.page("index").contains("HELP DESK"));
        assert!(story.page("patch").contains("ПАТЧ"));
        assert!(story.page("mirror").contains("TRANSCRIPT"));
    }
}
