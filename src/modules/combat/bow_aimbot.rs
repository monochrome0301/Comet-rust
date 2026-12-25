//! BowAimbot's pure decision: pick a target and compute the ballistic aim angles.

use crate::core::settings::Settings;

pub const MODULE: &str = "bow_aimbot";
pub const PRIORITIES: [&str; 3] = ["lowest_health", "closest", "closest_angle"];
pub const GRAVITY: f64 = 0.006;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowAimbotSettings {
    pub range: f64,
    pub priority: usize,
    pub babies: bool,
    pub nametagged: bool,
}

impl Default for BowAimbotSettings {
    fn default() -> Self {
        Self {
            range: 20.0,
            priority: 0,
            babies: true,
            nametagged: false,
        }
    }
}

impl BowAimbotSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            range: settings.number("range").unwrap_or(d.range),
            priority: settings.choice("priority").unwrap_or(d.priority),
            babies: settings.toggle("babies").unwrap_or(d.babies),
            nametagged: settings.toggle("nametagged").unwrap_or(d.nametagged),
        }
    }
}

/// Vanilla bow arrow speed for `ticks` of charge (0..=20), as `BowItem.getPowerForTime`.
pub fn bow_power(ticks: i32) -> f64 {
    let mut power = (ticks.clamp(0, 20) as f64 / 20.0).min(1.0);
    power = (power * power + power * 2.0) / 3.0;
    if power > 1.0 { 1.0 } else { power }
}

/// Yaw and pitch (degrees) to hit `target` from `eye`, given the charged arrow speed.
pub fn aim_angles(eye: [f64; 3], target: [f64; 3], charge_ticks: i32) -> [f32; 2] {
    let dx = target[0] - eye[0];
    let dy = target[1] - eye[1];
    let dz = target[2] - eye[2];
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let h = dx.hypot(dz);
    let velocity = bow_power(charge_ticks) * 3.0;
    let pitch = if h < 1e-6 || velocity <= 1e-6 {
        -dy.atan2(h).to_degrees()
    } else {
        let v2 = velocity * velocity;
        let root = v2 * v2 - GRAVITY * (GRAVITY * h * h + 2.0 * dy * v2);
        if root < 0.0 {
            -dy.atan2(h).to_degrees()
        } else {
            -((v2 - root.sqrt()) / (GRAVITY * h)).atan().to_degrees()
        }
    };
    [yaw, pitch.clamp(-90.0, 90.0) as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BowAimbotSettings::from_settings(settings),
            BowAimbotSettings::default()
        );
    }

    #[test]
    fn power_grows_with_charge() {
        assert_eq!(bow_power(0), 0.0);
        assert!((bow_power(20) - 1.0).abs() < 1e-9);
        assert!(bow_power(10) > bow_power(5));
    }

    #[test]
    fn aims_level_and_slightly_up() {
        let eye = [0.5, 65.62, 0.5];
        let level = aim_angles(eye, [10.5, 65.62, 0.5], 20);
        assert!((level[0] + 90.0).abs() < 0.01, "yaw {}", level[0]);
        assert!(level[1] < 0.0 && level[1] > -1.0, "pitch {}", level[1]);
        let up = aim_angles(eye, [10.5, 70.0, 0.5], 20);
        assert!(up[1] < 0.0);
    }

    #[test]
    fn a_horizon_target_returns_finite_angles() {
        let angles = aim_angles([0.0, 64.0, 0.0], [100.0, 64.0, 0.0], 5);
        assert!(angles[0].is_finite() && angles[1].is_finite());
    }
}
