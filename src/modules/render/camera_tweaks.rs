//! CameraTweaks' pure state: third-person distance and wheel scrolling.

use crate::core::settings::Settings;

pub const MODULE: &str = "camera_tweaks";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraTweaksSettings {
    pub clip: bool,
    pub camera_distance: f64,
    pub scrolling: bool,
    pub scroll_sensitivity: f64,
}

impl Default for CameraTweaksSettings {
    fn default() -> Self {
        Self {
            clip: true,
            camera_distance: 4.0,
            scrolling: true,
            scroll_sensitivity: 1.0,
        }
    }
}

impl CameraTweaksSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            clip: settings.toggle("clip").unwrap_or(defaults.clip),
            camera_distance: settings
                .number("camera-distance")
                .unwrap_or(defaults.camera_distance),
            scrolling: settings.toggle("scrolling").unwrap_or(defaults.scrolling),
            scroll_sensitivity: settings
                .number("sensitivity")
                .unwrap_or(defaults.scroll_sensitivity),
        }
    }

    /// Meteor's wheel step: `distance -= scroll * 0.25 * sensitivity * distance`.
    pub fn scroll(&self, distance: &mut f64, steps: f32) -> bool {
        if !self.scrolling || self.scroll_sensitivity <= 0.0 {
            return false;
        }
        *distance -= steps as f64 * 0.25 * self.scroll_sensitivity * *distance;
        *distance = distance.max(0.0);
        true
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
            CameraTweaksSettings::from_settings(settings),
            CameraTweaksSettings::default()
        );
    }

    #[test]
    fn scroll_scales_the_distance() {
        let settings = CameraTweaksSettings::default();
        let mut distance = 4.0;
        assert!(settings.scroll(&mut distance, -1.0));
        assert!((distance - 5.0).abs() < 1e-9);
        let off = CameraTweaksSettings {
            scrolling: false,
            ..settings
        };
        assert!(!off.scroll(&mut distance, 1.0));
        assert_eq!(distance, 5.0);
    }
}
