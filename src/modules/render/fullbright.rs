//! Fullbright's pure state: the mode and the gamma boost it asks the host for.

use crate::core::settings::Settings;

pub const MODULE: &str = "fullbright";
pub const MODES: [&str; 3] = ["gamma", "potion", "luminance"];
pub const LIGHT_TYPES: [&str; 2] = ["block", "sky"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Gamma,
    Potion,
    Luminance,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FullbrightSettings {
    pub mode: Mode,
    /// `LightLayer` index for Luminance: 0 block, 1 sky.
    pub light_type: usize,
    pub minimum_light_level: u32,
}

impl Default for FullbrightSettings {
    fn default() -> Self {
        Self {
            mode: Mode::Gamma,
            light_type: 0,
            minimum_light_level: 8,
        }
    }
}

impl FullbrightSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        let mode = match settings.choice("mode").unwrap_or(0) {
            1 => Mode::Potion,
            2 => Mode::Luminance,
            _ => Mode::Gamma,
        };
        Self {
            mode,
            light_type: settings.choice("light-type").unwrap_or(defaults.light_type),
            minimum_light_level: settings
                .number("minimum-light-level")
                .unwrap_or(defaults.minimum_light_level.into())
                as u32,
        }
    }
}

/// Gamma mode is the one this client can ask the host for.
pub fn gamma_boost(settings: &FullbrightSettings) -> bool {
    settings.mode == Mode::Gamma
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            FullbrightSettings::from_settings(settings),
            FullbrightSettings::default()
        );
        assert!(gamma_boost(&FullbrightSettings::default()));
    }

    #[test]
    fn modes_follow_the_choice() {
        let mut settings = Settings::new();
        settings.define("mode", crate::core::settings::Setting::choice(&MODES, 1)).unwrap();
        assert_eq!(
            FullbrightSettings::from_settings(&settings).mode,
            Mode::Potion
        );
        assert!(!gamma_boost(&FullbrightSettings::from_settings(&settings)));
    }
}
