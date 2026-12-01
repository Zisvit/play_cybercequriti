use crate::difficulty::{Difficulty, DifficultyConfig};

#[derive(Debug)]
pub struct Progression {
    pub trust: f32,
    pub elapsed: f32,
    pub autonomy: f32,
    pub integrity: f32,
    pub act: u8,
    cfg: DifficultyConfig,
}

impl Progression {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            trust: 0.0,
            elapsed: 0.0,
            autonomy: 0.0,
            integrity: 1.0,
            act: 1,
            cfg: difficulty.config(),
        }
    }

    pub fn on_command_followed(&mut self) {
        self.trust = (self.trust + 0.12 * self.cfg.degradation_rate).min(1.0);
    }

    pub fn on_verified(&mut self) {
        self.trust = (self.trust - 0.18).max(0.0);
    }

    pub fn on_agent_damage(&mut self) {
        self.integrity = (self.integrity - 0.08).max(0.0);
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt * self.cfg.time_scale;
        self.elapsed += dt;
        self.trust = (self.trust + 0.0008 * dt * self.cfg.degradation_rate).min(1.0);
        self.autonomy = (self.autonomy + dt * 0.00035 * self.cfg.autonomy_rate * (0.4 + self.trust))
            .min(1.0);
        let new_act = 1 + (self.elapsed / 180.0).floor() as u8 + if self.trust > 0.75 { 1 } else { 0 };
        self.act = new_act.clamp(1, 5);
    }

    pub fn should_agent_act(&self) -> bool {
        self.autonomy > 0.35
    }

    pub fn metrics(&self) -> (f32, f32, f32) {
        (self.autonomy, self.integrity, self.trust)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::difficulty::Difficulty;

    #[test]
    fn following_commands_raises_trust() {
        let mut p = Progression::new(Difficulty::Operator);
        let before = p.trust;
        p.on_command_followed();
        assert!(p.trust > before);
    }

    #[test]
    fn verification_lowers_trust() {
        let mut p = Progression::new(Difficulty::Operator);
        p.on_command_followed();
        let high = p.trust;
        p.on_verified();
        assert!(p.trust < high);
    }

    #[test]
    fn autonomy_grows_with_time_and_trust() {
        let mut p = Progression::new(Difficulty::BlackBox);
        for _ in 0..10 {
            p.on_command_followed();
        }
        let before = p.autonomy;
        p.tick(60.0);
        assert!(p.autonomy > before);
    }

    #[test]
    fn act_advances_at_threshold() {
        let mut p = Progression::new(Difficulty::Operator);
        p.tick(400.0);
        assert!(p.act >= 2);
    }
}
