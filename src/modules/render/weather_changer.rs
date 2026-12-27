//! WeatherChanger's pure state: the rain and thunder levels it pins.

use crate::core::settings::Settings;

pub const MODULE: &str = "weather_changer";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherChangerSettings {
    pub rain_level: f32,
    pub thunder_level: f32,
}

impl Default for WeatherChangerSettings {
    fn default() -> Self {
        Self {
            rain_level: 0.0,
            thunder_level: 0.0,
        }
    }
}

impl WeatherChangerSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            rain_level: settings.number("rain-level").unwrap_or(defaults.rain_level.into()) as f32,
            thunder_level: settings
                .number("thunder-level")
                .unwrap_or(defaults.thunder_level.into()) as f32,
        }
    }

    /// Clear weather: the rain geometry can be skipped too.
    pub fn clear(&self) -> bool {
        self.rain_level <= 0.0 && self.thunder_level <= 0.0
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
            WeatherChangerSettings::from_settings(settings),
            WeatherChangerSettings::default()
        );
        assert!(WeatherChangerSettings::default().clear());
    }

    #[test]
    fn rain_is_not_clear() {
        assert!(!WeatherChangerSettings {
            rain_level: 0.5,
            thunder_level: 0.0
        }
        .clear());
    }
}
