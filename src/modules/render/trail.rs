//! Trail's pure state: which particles it drops and when.

use crate::core::settings::Settings;

pub const MODULE: &str = "trail";
pub const PARTICLE_MODES: [&str; 3] = ["obsidian_tear", "campfire_smoke", "both"];
pub const PARTICLE_IDS: [&str; 2] = [
    "minecraft:dripping_obsidian_tear",
    "minecraft:campfire_cosy_smoke",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailSettings {
    pub particles: usize,
    pub pause_when_stationary: bool,
}

impl Default for TrailSettings {
    fn default() -> Self {
        Self {
            particles: 2,
            pause_when_stationary: true,
        }
    }
}

impl TrailSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            particles: settings.choice("particles").unwrap_or(defaults.particles),
            pause_when_stationary: settings
                .toggle("pause-when-stationary")
                .unwrap_or(defaults.pause_when_stationary),
        }
    }

    pub fn emits(&self, stationary: bool) -> bool {
        !(self.pause_when_stationary && stationary)
    }

    pub fn particles(&self) -> &'static [&'static str] {
        match self.particles {
            0 => &PARTICLE_IDS[..1],
            1 => &PARTICLE_IDS[1..],
            _ => &PARTICLE_IDS,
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
            TrailSettings::from_settings(settings),
            TrailSettings::default()
        );
    }

    #[test]
    fn particles_and_pause_follow_settings() {
        let settings = TrailSettings::default();
        assert!(settings.emits(false));
        assert!(!settings.emits(true));
        assert_eq!(settings.particles().len(), 2);
        let one = TrailSettings {
            particles: 1,
            pause_when_stationary: false,
        };
        assert!(one.emits(true));
        assert_eq!(one.particles(), &["minecraft:campfire_cosy_smoke"]);
    }
}
