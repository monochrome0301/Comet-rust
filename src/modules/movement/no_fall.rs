//! NoFall's pure settings and fall thresholds.

use crate::core::settings::Settings;

pub const MODULE: &str = "no_fall";
pub const MODES: [&str; 4] = ["packet", "no_ground", "air_place", "place"];
pub const PLACED_ITEMS: [&str; 5] = [
    "bucket",
    "powder_snow",
    "hay_bale",
    "cobweb",
    "slime_block",
];
pub const PLACE_MODES: [&str; 2] = ["before_damage", "before_death"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoFallSettings {
    pub mode: usize,
    pub reset_on_disable: bool,
    pub placed_item: usize,
    pub air_place_mode: usize,
    pub rotate: bool,
    pub anchor: bool,
    pub anti_bounce: bool,
    pub pause_on_mace: bool,
}

impl Default for NoFallSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            reset_on_disable: true,
            placed_item: 0,
            air_place_mode: 1,
            rotate: true,
            anchor: true,
            anti_bounce: true,
            pause_on_mace: true,
        }
    }
}

impl NoFallSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            reset_on_disable: settings
                .toggle("reset-on-disable")
                .unwrap_or(d.reset_on_disable),
            placed_item: settings.choice("placed-item").unwrap_or(d.placed_item),
            air_place_mode: settings.choice("air-place-mode").unwrap_or(d.air_place_mode),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            anchor: settings.toggle("anchor").unwrap_or(d.anchor),
            anti_bounce: settings.toggle("anti-bounce").unwrap_or(d.anti_bounce),
            pause_on_mace: settings.toggle("pause-on-mace").unwrap_or(d.pause_on_mace),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoFallState {
    pub target_pos: Option<[i32; 3]>,
    pub timer: i32,
    pub settled_ticks: i32,
}

impl NoFallState {
    pub fn clear(&mut self) {
        self.target_pos = None;
        self.timer = 0;
        self.settled_ticks = 0;
    }
}

/// Item id used by a placed-item choice.
pub fn placed_item_id(choice: usize) -> &'static str {
    match choice {
        1 => "minecraft:powder_snow_bucket",
        2 => "minecraft:hay_block",
        3 => "minecraft:cobweb",
        4 => "minecraft:slime_block",
        _ => "minecraft:water_bucket",
    }
}

/// Whether AirPlace mode should act at this fall distance and health.
pub fn air_place_test(settings: &NoFallSettings, fall_distance: f32, total_health: f32) -> bool {
    if settings.air_place_mode == 0 {
        fall_distance > 2.0
    } else {
        fall_distance > total_health.max(2.0)
    }
}

/// Place mode begins when falling fast enough to hurt.
pub fn place_starts(fall_distance: f64, speed_y: f64, in_water: bool) -> bool {
    speed_y < 0.0 && !(fall_distance <= 3.0 && speed_y > -0.6) && !in_water
}

/// Packet/NoGround spoofed on-ground flag for moving down.
// shortcut: outgoing move packet bodies cannot be rewritten through Hooks.
#[allow(dead_code)]
pub fn spoof_ground(
    settings: &NoFallSettings,
    pause_mace: bool,
    fall_flying: bool,
    speed_y: f64,
    flight_active: bool,
) -> Option<bool> {
    if pause_mace {
        return None;
    }
    if settings.mode == 1 {
        return Some(false);
    }
    if settings.mode != 0 {
        return None;
    }
    if flight_active {
        return Some(true);
    }
    if fall_flying || speed_y > -0.5 {
        return None;
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            NoFallSettings::from_settings(settings),
            NoFallSettings::default()
        );
    }

    #[test]
    fn air_place_modes_use_different_thresholds() {
        let mut settings = NoFallSettings::default();
        assert!(!air_place_test(&settings, 2.5, 10.0));
        assert!(air_place_test(&settings, 11.0, 10.0));
        settings.air_place_mode = 0;
        assert!(air_place_test(&settings, 2.5, 20.0));
        assert!(!air_place_test(&settings, 1.5, 20.0));
    }

    #[test]
    fn packet_mode_spoofs_ground_only_while_falling_fast() {
        let settings = NoFallSettings::default();
        assert_eq!(spoof_ground(&settings, false, false, -0.2, false), None);
        assert_eq!(spoof_ground(&settings, false, false, -0.8, false), Some(true));
        assert_eq!(spoof_ground(&settings, false, true, -0.8, false), None);
        assert_eq!(spoof_ground(&settings, true, false, -0.8, false), None);
    }

    #[test]
    fn place_starts_when_falling() {
        assert!(place_starts(4.0, -0.8, false));
        assert!(!place_starts(2.0, -0.5, false));
        assert!(!place_starts(4.0, -0.8, true));
    }
}
