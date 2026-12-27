//! BossStack's pure state: vertical spacing for stacked boss bars.

use crate::core::settings::Settings;

pub const MODULE: &str = "boss_stack";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossStackSettings {
    pub stack: bool,
    pub hide_name: bool,
    pub spacing: f64,
}

impl Default for BossStackSettings {
    fn default() -> Self {
        Self {
            stack: true,
            hide_name: false,
            spacing: 10.0,
        }
    }
}

impl BossStackSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            stack: settings.toggle("stack").unwrap_or(defaults.stack),
            hide_name: settings.toggle("hide-name").unwrap_or(defaults.hide_name),
            spacing: settings.number("spacing").unwrap_or(defaults.spacing),
        }
    }

    /// Screen Y offset for the bar at `index` in a stacked list.
    pub fn offset(&self, index: usize) -> f64 {
        if self.stack {
            index as f64 * self.spacing
        } else {
            0.0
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
            BossStackSettings::from_settings(settings),
            BossStackSettings::default()
        );
    }

    #[test]
    fn offsets_follow_spacing() {
        let settings = BossStackSettings::default();
        assert_eq!(settings.offset(0), 0.0);
        assert_eq!(settings.offset(2), 20.0);
        let unstacked = BossStackSettings {
            stack: false,
            ..settings
        };
        assert_eq!(unstacked.offset(2), 0.0);
    }
}
