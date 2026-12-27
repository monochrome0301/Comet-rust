//! ReverseStep's pure settings and bed check.

use crate::core::settings::Settings;
use crate::modules::movement::is_bed_block;

pub const MODULE: &str = "reverse_step";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReverseStepSettings {
    pub fall_speed: f64,
    pub fall_distance: f64,
    pub vehicles: bool,
}

impl Default for ReverseStepSettings {
    fn default() -> Self {
        Self {
            fall_speed: 3.0,
            fall_distance: 3.0,
            vehicles: false,
        }
    }
}

impl ReverseStepSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            fall_speed: settings.number("fall-speed").unwrap_or(d.fall_speed),
            fall_distance: settings.number("fall-distance").unwrap_or(d.fall_distance),
            vehicles: settings.toggle("vehicles").unwrap_or(d.vehicles),
        }
    }
}

/// Checks the player's block and the neighbouring columns under the box edges for a bed.
pub fn is_on_bed(
    pos: [f64; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> bool {
    let bx = pos[0].floor() as i32;
    let by = pos[1].floor() as i32;
    let bz = pos[2].floor() as i32;
    let check = |x: i32, z: i32| {
        block_at([x, by, z]).is_some_and(|id| is_bed_block(&id))
    };
    if check(bx, bz) {
        return true;
    }
    let xa = pos[0] - f64::from(bx);
    let za = pos[2] - f64::from(bz);
    if xa <= 0.3 && check(bx - 1, bz) {
        return true;
    }
    if xa >= 0.7 && check(bx + 1, bz) {
        return true;
    }
    if za <= 0.3 && check(bx, bz - 1) {
        return true;
    }
    if za >= 0.7 && check(bx, bz + 1) {
        return true;
    }
    if xa <= 0.3 && za <= 0.3 && check(bx - 1, bz - 1) {
        return true;
    }
    if xa <= 0.3 && za >= 0.7 && check(bx - 1, bz + 1) {
        return true;
    }
    if xa >= 0.7 && za <= 0.3 && check(bx + 1, bz - 1) {
        return true;
    }
    xa >= 0.7 && za >= 0.7 && check(bx + 1, bz + 1)
}

/// `canSnap`: grounded, out of fluids, not holding jump, and a collision within fall distance.
pub fn can_snap(
    settings: &ReverseStepSettings,
    on_ground: bool,
    in_water: bool,
    in_lava: bool,
    jump_held: bool,
    no_physics: bool,
    collision_within_fall_distance: bool,
) -> bool {
    on_ground
        && !in_water
        && !in_lava
        && !jump_held
        && !no_physics
        && collision_within_fall_distance
        && settings.fall_distance >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ReverseStepSettings::from_settings(settings),
            ReverseStepSettings::default()
        );
    }

    #[test]
    fn detects_beds_under_edges() {
        let bed = |p: [i32; 3]| {
            Some(if p == [-1, 64, 0] {
                "minecraft:red_bed".into()
            } else {
                "minecraft:stone".into()
            })
        };
        assert!(is_on_bed([0.1, 64.0, 0.5], bed));
        assert!(!is_on_bed([0.5, 64.0, 0.5], |p| {
            Some(if p == [-1, 64, 0] {
                "minecraft:red_bed".into()
            } else {
                "minecraft:stone".into()
            })
        }));
    }

    #[test]
    fn snap_requires_ground_and_collision() {
        let settings = ReverseStepSettings::default();
        assert!(can_snap(&settings, true, false, false, false, false, true));
        assert!(!can_snap(&settings, false, false, false, false, false, true));
        assert!(!can_snap(&settings, true, true, false, false, false, true));
        assert!(!can_snap(&settings, true, false, false, true, false, true));
        assert!(!can_snap(&settings, true, false, false, false, false, false));
    }
}
