//! ArrowDodge's pure decision: pick a dodge velocity away from incoming projectiles.

use crate::core::settings::Settings;

pub const MODULE: &str = "arrow_dodge";
pub const MOVE_TYPES: [&str; 2] = ["velocity", "packet"];
const DIRECTIONS: [[f64; 3]; 8] = [
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [1.0, 0.0, -1.0],
    [0.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowDodgeSettings {
    pub packet_mode: bool,
    pub move_speed: f64,
    pub distance_check: f64,
    pub ground_check: bool,
    pub all_projectiles: bool,
    pub ignore_own: bool,
    pub simulation_steps: u32,
}

impl Default for ArrowDodgeSettings {
    fn default() -> Self {
        Self {
            packet_mode: false,
            move_speed: 1.0,
            distance_check: 1.0,
            ground_check: true,
            all_projectiles: false,
            ignore_own: true,
            simulation_steps: 500,
        }
    }
}

impl ArrowDodgeSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            packet_mode: settings.choice("move-type").unwrap_or(0) == 1,
            move_speed: settings.number("move-speed").unwrap_or(d.move_speed),
            distance_check: settings.number("distance-check").unwrap_or(d.distance_check),
            ground_check: settings.toggle("ground-check").unwrap_or(d.ground_check),
            all_projectiles: settings.toggle("all-projectiles").unwrap_or(d.all_projectiles),
            ignore_own: settings.toggle("ignore-own").unwrap_or(d.ignore_own),
            simulation_steps: settings.number("simulation-steps").unwrap_or(d.simulation_steps.into()) as u32,
        }
    }
}

/// A projectile as the module sees it: current feet position and per-tick motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
}

pub fn is_arrow_kind(kind: &str) -> bool {
    kind == "minecraft:arrow" || kind == "minecraft:spectral_arrow" || kind == "minecraft:tipped_arrow"
}

/// Simulates the projectiles and returns the velocity that keeps the player clear, if any.
pub fn dodge(
    settings: &ArrowDodgeSettings,
    player_pos: [f64; 3],
    projectiles: &[Projectile],
) -> Option<[f64; 3]> {
    let mut points = Vec::new();
    let steps = if settings.simulation_steps == 0 {
        100
    } else {
        settings.simulation_steps.min(400) as usize
    };
    for projectile in projectiles {
        let mut pos = projectile.pos;
        let mut velocity = projectile.velocity;
        for _ in 0..steps {
            points.push(pos);
            velocity[1] -= 0.05;
            pos = [pos[0] + velocity[0], pos[1] + velocity[1], pos[2] + velocity[2]];
            if pos[1] < player_pos[1] - 4.0 {
                break;
            }
        }
    }
    if points.is_empty() {
        return None;
    }
    let safe = |offset: [f64; 3]| {
        let feet = [player_pos[0] + offset[0], player_pos[1], player_pos[2] + offset[2]];
        let head = [feet[0], feet[1] + 1.0, feet[2]];
        points
            .iter()
            .all(|p| dist(*p, feet) >= settings.distance_check && dist(*p, head) >= settings.distance_check)
    };
    if safe([0.0; 3]) {
        return None;
    }
    let mut speed = settings.move_speed;
    for _ in 0..8 {
        for dir in DIRECTIONS {
            let offset = [dir[0] * speed, 0.0, dir[2] * speed];
            if safe(offset) {
                return Some(offset);
            }
        }
        speed += settings.move_speed;
    }
    None
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ArrowDodgeSettings::from_settings(settings),
            ArrowDodgeSettings::default()
        );
    }

    #[test]
    fn dodges_an_incoming_arrow() {
        let settings = ArrowDodgeSettings::default();
        let projectile = Projectile {
            pos: [2.0, 64.5, 0.0],
            velocity: [-2.0, 0.0, 0.0],
        };
        let velocity = dodge(&settings, [0.5, 64.0, 0.5], &[projectile]).unwrap();
        assert!(velocity[0].abs() > 0.0 || velocity[2].abs() > 0.0);
    }

    #[test]
    fn stays_still_when_nothing_comes_close() {
        let settings = ArrowDodgeSettings::default();
        let projectile = Projectile {
            pos: [10.0, 80.0, 10.0],
            velocity: [0.0, 0.0, 0.0],
        };
        assert_eq!(dodge(&settings, [0.5, 64.0, 0.5], &[projectile]), None);
    }
}
