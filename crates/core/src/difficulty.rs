#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Rookie,
    Operator,
    Hardline,
    BlackBox,
    Ghost,
}

#[derive(Debug, Clone, Copy)]
pub struct DifficultyConfig {
    pub degradation_rate: f32,
    pub lie_probability: f32,
    pub autonomy_rate: f32,
    pub friend_help: f32,
    pub time_scale: f32,
}

impl Difficulty {
    pub fn config(self) -> DifficultyConfig {
        match self {
            Difficulty::Rookie => DifficultyConfig {
                degradation_rate: 0.35,
                lie_probability: 0.03,
                autonomy_rate: 0.35,
                friend_help: 1.0,
                time_scale: 0.55,
            },
            Difficulty::Operator => DifficultyConfig {
                degradation_rate: 0.8,
                lie_probability: 0.15,
                autonomy_rate: 0.8,
                friend_help: 0.75,
                time_scale: 0.85,
            },
            Difficulty::Hardline => DifficultyConfig {
                degradation_rate: 1.1,
                lie_probability: 0.30,
                autonomy_rate: 1.1,
                friend_help: 0.5,
                time_scale: 1.0,
            },
            Difficulty::BlackBox => DifficultyConfig {
                degradation_rate: 1.6,
                lie_probability: 0.55,
                autonomy_rate: 1.6,
                friend_help: 0.25,
                time_scale: 1.3,
            },
            Difficulty::Ghost => DifficultyConfig {
                degradation_rate: 2.2,
                lie_probability: 0.75,
                autonomy_rate: 2.1,
                friend_help: 0.1,
                time_scale: 1.6,
            },
        }
    }
}
