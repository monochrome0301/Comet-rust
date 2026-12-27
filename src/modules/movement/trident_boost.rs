//! TridentBoost's pure multiplier and out-of-water checks.

use crate::core::settings::Settings;

pub const MODULE: &str = "trident_boost";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TridentBoostSettings {
    pub multiplier: f64,
    pub allow_out_of_water: bool,
}

impl Default for TridentBoostSettings {
    fn default() -> Self {
        Self {
            multiplier: 2.0,
            allow_out_of_water: true,
        }
    }
}

impl TridentBoostSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            multiplier: settings.number("boost").unwrap_or(d.multiplier),
            allow_out_of_water: settings
                .toggle("out-of-water")
                .unwrap_or(d.allow_out_of_water),
        }
    }
}

pub fn multiplier(active: bool, settings: &TridentBoostSettings) -> f64 {
    if active {
        settings.multiplier
    } else {
        1.0
    }
}

pub fn allow_out_of_water(active: bool, settings: &TridentBoostSettings) -> bool {
    active && settings.allow_out_of_water
}

/// Riptide's launch velocity after TridentBoost applies its multiplier.
pub fn riptide_velocity(
    velocity: [f64; 3],
    active: bool,
    settings: &TridentBoostSettings,
) -> [f64; 3] {
    let m = multiplier(active, settings);
    [velocity[0] * m, velocity[1] * m, velocity[2] * m]
}

/// Whether a riptide's in-water/rain condition is satisfied.
pub fn riptide_allowed(original: bool, active: bool, settings: &TridentBoostSettings) -> bool {
    allow_out_of_water(active, settings) || original
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            TridentBoostSettings::from_settings(settings),
            TridentBoostSettings::default()
        );
    }

    #[test]
    fn scales_velocity_and_allows_air_riptide() {
        let settings = TridentBoostSettings::default();
        assert_eq!(multiplier(false, &settings), 1.0);
        assert_eq!(
            riptide_velocity([1.0, 2.0, -1.0], true, &settings),
            [2.0, 4.0, -2.0]
        );
        assert!(riptide_allowed(false, true, &settings));
        assert!(!riptide_allowed(false, false, &settings));
        assert!(riptide_allowed(true, false, &settings));
    }
}
