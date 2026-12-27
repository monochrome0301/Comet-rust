//! ItemPhysics' pure state: deterministic per-item rest rotation.

use crate::core::settings::Settings;

pub const MODULE: &str = "item_physics";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemPhysicsSettings {
    pub random_rotation: bool,
}

impl Default for ItemPhysicsSettings {
    fn default() -> Self {
        Self {
            random_rotation: true,
        }
    }
}

impl ItemPhysicsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            random_rotation: settings
                .toggle("random-rotation")
                .unwrap_or(defaults.random_rotation),
        }
    }
}

/// The item's rotation in degrees, `-90..90`, fixed for an entity id like
/// Meteor's `RandomSource` seeded with `id * 89748956`.
pub fn rotation_degrees(entity_id: i32, random_rotation: bool) -> f32 {
    if !random_rotation {
        return 0.0;
    }
    let seed = (entity_id as i64).wrapping_mul(89_748_956) as u64;
    let value = splitmix64(seed);
    let unit = (value >> 40) as f32 / (1u32 << 24) as f32;
    (unit * 2.0 - 1.0) * 90.0
}

fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9E3779B97F4A7C15);
    state = (state ^ (state >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94D049BB133111EB);
    state ^ (state >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ItemPhysicsSettings::from_settings(settings),
            ItemPhysicsSettings::default()
        );
    }

    #[test]
    fn rotations_are_deterministic_and_in_range() {
        for id in [0, 1, 42, -7, 100_000] {
            let angle = rotation_degrees(id, true);
            assert_eq!(angle, rotation_degrees(id, true));
            assert!((-90.0..=90.0).contains(&angle));
        }
        assert_eq!(rotation_degrees(42, false), 0.0);
        assert_ne!(rotation_degrees(1, true), rotation_degrees(2, true));
    }
}
