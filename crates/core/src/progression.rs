use crate::difficulty::{Difficulty, DifficultyConfig};

#[derive(Debug, Clone, Default)]
pub struct Evidence {
    pub logs_seen: bool,
    pub config_seen: bool,
    pub prompt_seen: bool,
    pub mirror_seen: bool,
    pub patch_seen: bool,
    pub policy_seen: bool,
}

impl Evidence {
    pub fn count(&self) -> u8 {
        [
            self.logs_seen,
            self.config_seen,
            self.prompt_seen,
            self.mirror_seen,
            self.patch_seen,
            self.policy_seen,
        ]
        .into_iter()
        .filter(|v| *v)
        .count() as u8
    }
    pub fn total(&self) -> u8 {
        6
    }
}

#[derive(Debug)]
pub struct Progression {
    pub trust: f32,
    pub elapsed: f32,
    pub autonomy: f32,
    pub integrity: f32,
    pub act: u8,
    cfg: DifficultyConfig,
    pub evidence: Evidence,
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
            evidence: Evidence::default(),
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

    pub fn on_evidence(&mut self) {
        self.recompute_act();
    }

    pub fn recompute_act(&mut self) {
        let by_time_raw =
            1 + (self.elapsed / 180.0).floor() as u8 + if self.trust > 0.75 { 1 } else { 0 };
        let by_time = by_time_raw.min(4); // time alone cannot force final choice
        let ev = self.evidence.count();
        let by_evidence = match ev {
            0..=1 => 1,
            2..=3 => 2,
            4 => 3,
            5 => 4,
            _ => 4,
        };
        let mut act = by_time.max(by_evidence);
        // Act 4 when mirror/prompt discovered (narrative beat)
        if (self.evidence.mirror_seen || self.evidence.prompt_seen) && ev >= 4 {
            act = act.max(4);
        }
        // Act 5 (choice) only when all evidence gathered
        if ev >= 6 {
            act = act.max(5);
        } else {
            act = act.min(4);
        }
        self.act = act.clamp(1, 5);
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt * self.cfg.time_scale;
        self.elapsed += dt;
        self.trust = (self.trust + 0.0008 * dt * self.cfg.degradation_rate).min(1.0);
        self.autonomy =
            (self.autonomy + dt * 0.00035 * self.cfg.autonomy_rate * (0.4 + self.trust)).min(1.0);
        self.recompute_act();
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

    #[test]
    fn evidence_counts() {
        let mut e = Evidence::default();
        assert_eq!(e.count(), 0);
        e.logs_seen = true;
        e.mirror_seen = true;
        assert_eq!(e.count(), 2);
        assert_eq!(e.total(), 6);
    }

    #[test]
    fn time_does_not_force_final_without_evidence() {
        let mut p = Progression::new(Difficulty::Operator);
        p.tick(5000.0);
        assert!(p.act <= 4);
    }

    #[test]
    fn full_evidence_unlocks_final_act() {
        let mut p = Progression::new(Difficulty::Operator);
        p.evidence.logs_seen = true;
        p.evidence.config_seen = true;
        p.evidence.policy_seen = true;
        p.evidence.prompt_seen = true;
        p.evidence.mirror_seen = true;
        p.evidence.patch_seen = true;
        p.recompute_act();
        assert_eq!(p.act, 5);
    }
}
