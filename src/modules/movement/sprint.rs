//! Sprint's pure sprint decision logic.

use crate::core::settings::Settings;

pub const MODULE: &str = "sprint";
pub const MODES: [&str; 2] = ["strict", "rage"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SprintSettings {
    pub mode: usize,
    pub keep_sprint: bool,
    pub unsprint_on_hit: bool,
    pub unsprint_in_water: bool,
    pub perma_sprint: bool,
}

impl Default for SprintSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            keep_sprint: false,
            unsprint_on_hit: false,
            unsprint_in_water: true,
            perma_sprint: false,
        }
    }
}

impl SprintSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("sprint-mode").unwrap_or(d.mode),
            keep_sprint: settings.toggle("keep-sprint").unwrap_or(d.keep_sprint),
            unsprint_on_hit: settings
                .toggle("unsprint-on-hit")
                .unwrap_or(d.unsprint_on_hit),
            unsprint_in_water: settings
                .toggle("unsprint-in-water")
                .unwrap_or(d.unsprint_in_water),
            perma_sprint: settings
                .toggle("sprint-while-stationary")
                .unwrap_or(d.perma_sprint),
        }
    }
}

/// Meteor's `shouldSprint()` decision.
#[allow(clippy::too_many_arguments)]
pub fn should_sprint(
    settings: &SprintSettings,
    active: bool,
    screen_open: bool,
    gui_move_sprint: bool,
    forward: f32,
    strafe: f32,
    under_water: bool,
    in_shallow_water: bool,
    mobility_restricted: bool,
    is_passenger: bool,
    vehicle_can_sprint: bool,
    vehicle_local_authority: bool,
    has_enough_food: bool,
    horizontal_collision: bool,
    minor_horizontal_collision: bool,
) -> bool {
    if screen_open && !gui_move_sprint {
        return false;
    }
    let movement = if settings.mode == 1 {
        forward.abs() + strafe.abs()
    } else {
        forward
    };
    if movement <= if under_water { 1.0e-5 } else { 0.8 }
        && (settings.mode == 0 || !settings.perma_sprint)
    {
        return false;
    }
    let strict_sprint = if !in_shallow_water && !mobility_restricted && is_passenger {
        vehicle_can_sprint && vehicle_local_authority
    } else {
        has_enough_food && (!horizontal_collision || minor_horizontal_collision)
    };
    active && (settings.mode == 1 || strict_sprint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            SprintSettings::from_settings(settings),
            SprintSettings::default()
        );
    }

    #[test]
    fn strict_requires_movement_and_food() {
        let settings = SprintSettings::default();
        assert!(should_sprint(
            &settings, true, false, false, 1.0, 0.0, false, false, false, false, false, false, true,
            false, false
        ));
        assert!(!should_sprint(
            &settings, true, false, false, 0.0, 0.0, false, false, false, false, false, false, true,
            false, false
        ));
        assert!(!should_sprint(
            &settings, true, false, false, 1.0, 0.0, false, false, false, false, false, false,
            false, false, false
        ));
        assert!(should_sprint(
            &settings, true, false, false, 1.0, 0.0, false, false, false, false, false, false, true,
            true, true
        ));
    }

    #[test]
    fn rage_ignores_food_and_collision() {
        let settings = SprintSettings {
            mode: 1,
            ..SprintSettings::default()
        };
        assert!(should_sprint(
            &settings, true, false, false, 1.0, 0.0, false, false, false, false, false, false, false,
            true, false
        ));
        assert!(!should_sprint(
            &settings, false, false, false, 1.0, 0.0, false, false, false, false, false, false, true,
            false, false
        ));
        assert!(!should_sprint(
            &settings, true, true, false, 1.0, 0.0, false, false, false, false, false, false, true,
            false, false
        ));
    }
}
