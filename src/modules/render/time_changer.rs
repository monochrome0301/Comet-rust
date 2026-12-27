//! TimeChanger's pure state: the clock time it pins the sky to.

use crate::core::settings::Settings;

pub const MODULE: &str = "time_changer";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeChangerSettings {
    pub time: f64,
}

impl Default for TimeChangerSettings {
    fn default() -> Self {
        Self { time: 0.0 }
    }
}

impl TimeChangerSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            time: settings.number("time").unwrap_or(defaults.time),
        }
    }

    pub fn day_time(&self) -> i64 {
        self.time.trunc() as i64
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
            TimeChangerSettings::from_settings(settings),
            TimeChangerSettings::default()
        );
        assert_eq!(TimeChangerSettings::default().day_time(), 0);
    }

    #[test]
    fn truncates_the_configured_time() {
        assert_eq!(
            TimeChangerSettings { time: -6000.7 }.day_time(),
            -6000
        );
    }
}
