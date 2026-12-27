//! HandView's pure state: hand animation and swing options.
//!
//! Meteor's per-hand scale, position and rotation vector settings have no
//! setting type here, so only the scalar and enum options are kept.

use crate::core::settings::Settings;

pub const MODULE: &str = "hand_view";
pub const SWING_MODES: [&str; 3] = ["offhand", "mainhand", "none"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandSide {
    Main,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandViewSettings {
    pub server_rotations: bool,
    pub old_animations: bool,
    pub skip_swapping_animation: bool,
    pub disable_food_animation: bool,
    pub sword_slash: bool,
    pub swing_mode: usize,
    pub swing_speed: f64,
    pub main_hand_progress: u32,
    pub off_hand_progress: u32,
}

impl Default for HandViewSettings {
    fn default() -> Self {
        Self {
            server_rotations: false,
            old_animations: false,
            skip_swapping_animation: false,
            disable_food_animation: false,
            sword_slash: false,
            swing_mode: 2,
            swing_speed: 6.0,
            main_hand_progress: 0,
            off_hand_progress: 0,
        }
    }
}

impl HandViewSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            server_rotations: settings
                .toggle("server-rotations")
                .unwrap_or(defaults.server_rotations),
            old_animations: settings
                .toggle("old-animations")
                .unwrap_or(defaults.old_animations),
            skip_swapping_animation: settings
                .toggle("skip-swapping-animation")
                .unwrap_or(defaults.skip_swapping_animation),
            disable_food_animation: settings
                .toggle("disable-food-animation")
                .unwrap_or(defaults.disable_food_animation),
            sword_slash: settings.toggle("sword-slash").unwrap_or(defaults.sword_slash),
            swing_mode: settings
                .choice("swing-mode")
                .unwrap_or(defaults.swing_mode),
            swing_speed: settings
                .number("swing-speed")
                .unwrap_or(defaults.swing_speed),
            main_hand_progress: settings
                .number("main-hand-progress")
                .unwrap_or(defaults.main_hand_progress.into())
                as u32,
            off_hand_progress: settings
                .number("off-hand-progress")
                .unwrap_or(defaults.off_hand_progress.into())
                as u32,
        }
    }

    /// Which hand the extra swing animation plays on.
    pub fn swing_hand(&self) -> Option<HandSide> {
        match self.swing_mode {
            0 => Some(HandSide::Off),
            1 => Some(HandSide::Main),
            _ => None,
        }
    }

    pub fn progress(&self, hand: HandSide) -> u32 {
        match hand {
            HandSide::Main => self.main_hand_progress,
            HandSide::Off => self.off_hand_progress,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            HandViewSettings::from_settings(settings),
            HandViewSettings::default()
        );
        assert_eq!(HandViewSettings::default().swing_hand(), None);
    }

    #[test]
    fn swing_mode_and_progress_follow_settings() {
        let settings = HandViewSettings {
            swing_mode: 0,
            main_hand_progress: 3,
            off_hand_progress: 5,
            ..HandViewSettings::default()
        };
        assert_eq!(settings.swing_hand(), Some(HandSide::Off));
        assert_eq!(settings.progress(HandSide::Main), 3);
        assert_eq!(settings.progress(HandSide::Off), 5);
    }
}
