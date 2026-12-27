//! ElytraBoost's pure settings and boost gating.

use crate::core::settings::Settings;

pub const MODULE: &str = "elytra_boost";
pub const BOOST_KEY: &str = "elytra_boost";
pub const BOOST_DEFAULT_KEY: &str = "key.keyboard.unknown";
pub const BOOST_KEY_LABEL: &str = "key.comet_rs.elytra_boost";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElytraBoostSettings {
    pub anti_consume: bool,
    pub firework_duration: i32,
    pub play_sound: bool,
}

impl Default for ElytraBoostSettings {
    fn default() -> Self {
        Self {
            anti_consume: true,
            firework_duration: 0,
            play_sound: true,
        }
    }
}

impl ElytraBoostSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            anti_consume: settings.toggle("anti-consume").unwrap_or(d.anti_consume),
            firework_duration: settings
                .number("firework-duration")
                .unwrap_or(d.firework_duration as f64) as i32,
            play_sound: settings.toggle("play-sound").unwrap_or(d.play_sound),
        }
    }
}

/// A boost only starts while gliding with no screen open.
pub fn can_boost(fall_flying: bool, screen_open: bool) -> bool {
    fall_flying && !screen_open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ElytraBoostSettings::from_settings(settings),
            ElytraBoostSettings::default()
        );
    }

    #[test]
    fn boost_requires_gliding_without_screen() {
        assert!(can_boost(true, false));
        assert!(!can_boost(false, false));
        assert!(!can_boost(true, true));
    }
}
