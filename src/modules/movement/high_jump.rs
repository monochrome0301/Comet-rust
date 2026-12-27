//! HighJump's pure logic: scale jump power.

use crate::core::settings::Settings;

pub const MODULE: &str = "high_jump";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HighJumpSettings {
    pub multiplier: f64,
}

impl Default for HighJumpSettings {
    fn default() -> Self {
        Self { multiplier: 1.0 }
    }
}

impl HighJumpSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            multiplier: settings
                .number("jump-multiplier")
                .unwrap_or(d.multiplier),
        }
    }
}

/// The jump power the living-jump hook writes.
pub fn jump_power(settings: &HighJumpSettings, power: f32) -> f32 {
    power * settings.multiplier as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            HighJumpSettings::from_settings(settings),
            HighJumpSettings::default()
        );
    }

    #[test]
    fn scales_jump_power() {
        let settings = HighJumpSettings { multiplier: 2.0 };
        assert_eq!(jump_power(&settings, 0.42), 0.84);
    }
}
