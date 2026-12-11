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
    pub endless_mode: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_metrics: false,
            difficulty: Difficulty::Operator,
            backend: BackendChoice::Live,
            endless_mode: false,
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
            Difficulty::Operator => Difficulty::Hardline,
            Difficulty::Hardline => Difficulty::BlackBox,
            Difficulty::BlackBox => Difficulty::Ghost,
            Difficulty::Ghost => Difficulty::Rookie,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_live() {
        let settings = Settings::default();
        assert!(!settings.show_metrics);
        assert_eq!(settings.backend, BackendChoice::Live);
        assert_eq!(settings.difficulty, Difficulty::Operator);
        assert!(!settings.endless_mode);
    }

    #[test]
    fn toggles_cycle() {
        let mut settings = Settings::default();
        settings.next_backend();
        assert_eq!(settings.backend, BackendChoice::Local);
        settings.next_difficulty();
        assert_eq!(settings.difficulty, Difficulty::Hardline);
    }
}
