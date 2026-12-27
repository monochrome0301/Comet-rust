//! Spider's pure wall-climb decision.

use crate::core::settings::Settings;

pub const MODULE: &str = "spider";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiderSettings {
    pub climb_speed: f64,
}

impl Default for SpiderSettings {
    fn default() -> Self {
        Self { climb_speed: 0.2 }
    }
}

impl SpiderSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            climb_speed: settings.number("climb-speed").unwrap_or(d.climb_speed),
        }
    }
}

/// The vertical velocity Spider writes, if any.
pub fn climb_velocity(
    settings: &SpiderSettings,
    horizontal_collision: bool,
    velocity_y: f64,
) -> Option<f64> {
    if !horizontal_collision || velocity_y >= 0.2 {
        return None;
    }
    Some(settings.climb_speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            SpiderSettings::from_settings(settings),
            SpiderSettings::default()
        );
    }

    #[test]
    fn climbs_only_against_walls() {
        let settings = SpiderSettings::default();
        assert_eq!(climb_velocity(&settings, true, 0.0), Some(0.2));
        assert_eq!(climb_velocity(&settings, false, 0.0), None);
        assert_eq!(climb_velocity(&settings, true, 0.2), None);
    }
}
