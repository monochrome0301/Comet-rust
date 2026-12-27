//! FastClimb's pure settings and climbing test.

use crate::core::settings::Settings;

pub const MODULE: &str = "fast_climb";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FastClimbSettings {
    pub timer_mode: bool,
    pub climb_speed: f64,
    pub timer: f64,
}

impl Default for FastClimbSettings {
    fn default() -> Self {
        Self {
            timer_mode: false,
            climb_speed: 0.2872,
            timer: 1.436,
        }
    }
}

impl FastClimbSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            timer_mode: settings.toggle("timer-mode").unwrap_or(d.timer_mode),
            climb_speed: settings.number("climb-speed").unwrap_or(d.climb_speed),
            timer: settings.number("timer").unwrap_or(d.timer),
        }
    }
}

/// Mirrors Meteor's `climbing()` condition.
pub fn is_climbing(
    horizontal_collision: bool,
    jumping: bool,
    on_climbable: bool,
    in_powder_snow: bool,
) -> bool {
    (horizontal_collision || jumping) && (on_climbable || in_powder_snow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            FastClimbSettings::from_settings(settings),
            FastClimbSettings::default()
        );
    }

    #[test]
    fn climbing_needs_movement_and_climbable() {
        assert!(is_climbing(true, false, true, false));
        assert!(is_climbing(false, true, false, true));
        assert!(!is_climbing(false, false, true, true));
        assert!(!is_climbing(true, true, false, false));
    }
}
