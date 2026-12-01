#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Rookie,
    Operator,
    BlackBox,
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
                degradation_rate: 0.4,
                lie_probability: 0.05,
                autonomy_rate: 0.4,
                friend_help: 1.0,
                time_scale: 0.6,
            },
            Difficulty::Operator => DifficultyConfig {
                degradation_rate: 1.0,
                lie_probability: 0.25,
                autonomy_rate: 1.0,
                friend_help: 0.6,
                time_scale: 1.0,
            },
            Difficulty::BlackBox => DifficultyConfig {
                degradation_rate: 1.8,
                lie_probability: 0.6,
                autonomy_rate: 1.7,
                friend_help: 0.2,
                time_scale: 1.5,
            },
        }
    }
}
