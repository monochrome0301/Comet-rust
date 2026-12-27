//! Sneak's pure mode checks.

use crate::core::settings::Settings;

pub const MODULE: &str = "sneak";
pub const MODES: [&str; 2] = ["packet", "vanilla"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SneakSettings {
    pub mode: usize,
}

impl Default for SneakSettings {
    fn default() -> Self {
        Self { mode: 1 }
    }
}

impl SneakSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
        }
    }
}

/// Whether packet-mode sneak applies.
pub fn do_packet(active: bool, abilities_flying: bool, settings: &SneakSettings) -> bool {
    active && !abilities_flying && settings.mode == 0
}

/// Whether vanilla-mode sneak applies.
pub fn do_vanilla(active: bool, abilities_flying: bool, settings: &SneakSettings) -> bool {
    active && !abilities_flying && settings.mode == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            SneakSettings::from_settings(settings),
            SneakSettings::default()
        );
    }

    #[test]
    fn mode_and_flight_gate_sneaking() {
        let vanilla = SneakSettings::default();
        assert!(do_vanilla(true, false, &vanilla));
        assert!(!do_vanilla(true, true, &vanilla));
        assert!(do_packet(true, false, &SneakSettings { mode: 0 }));
        assert!(!do_packet(false, false, &SneakSettings { mode: 0 }));
    }
}
