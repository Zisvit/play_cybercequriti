use game_core::difficulty::Difficulty;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendChoice {
    Canned,
    Live,
    Local,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub show_metrics: bool,
    pub difficulty: Difficulty,
    pub backend: BackendChoice,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_metrics: false,
            difficulty: Difficulty::Operator,
            backend: BackendChoice::Canned,
        }
    }
}

impl Settings {
    pub fn next_backend(&mut self) {
        self.backend = match self.backend {
            BackendChoice::Canned => BackendChoice::Live,
            BackendChoice::Live => BackendChoice::Local,
            BackendChoice::Local => BackendChoice::Canned,
        };
    }

    pub fn next_difficulty(&mut self) {
        self.difficulty = match self.difficulty {
            Difficulty::Rookie => Difficulty::Operator,
            Difficulty::Operator => Difficulty::BlackBox,
            Difficulty::BlackBox => Difficulty::Rookie,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe() {
        let settings = Settings::default();
        assert!(!settings.show_metrics);
        assert_eq!(settings.backend, BackendChoice::Canned);
        assert_eq!(settings.difficulty, Difficulty::Operator);
    }

    #[test]
    fn toggles_cycle() {
        let mut settings = Settings::default();
        settings.next_backend();
        assert_eq!(settings.backend, BackendChoice::Live);
        settings.next_difficulty();
        assert_eq!(settings.difficulty, Difficulty::BlackBox);
    }
}
