//! WallHack's pure state: which blocks become see-through.
//!
//! The block whitelist is a list setting in Meteor; here it is a choice,
//! defaulting to none like Meteor's empty default list.

use crate::core::settings::Settings;
use crate::modules::render::xray::is_ore;

pub const MODULE: &str = "wall_hack";
pub const TARGETS: [&str; 3] = ["none", "ores", "all"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WallHackSettings {
    pub opacity: u32,
    pub target: usize,
    pub occlude_chunks: bool,
}

impl WallHackSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            opacity: settings.number("opacity").unwrap_or(defaults.opacity.into()) as u32,
            target: settings.choice("blocks").unwrap_or(defaults.target),
            occlude_chunks: settings
                .toggle("occlude-chunks")
                .unwrap_or(defaults.occlude_chunks),
        }
    }

    pub fn hides(&self, id: &str) -> bool {
        match self.target {
            1 => id != "minecraft:air" && is_ore(id),
            2 => id != "minecraft:air",
            _ => false,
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
            WallHackSettings::from_settings(settings),
            WallHackSettings::default()
        );
        assert!(!WallHackSettings::default().hides("minecraft:diamond_ore"));
    }

    #[test]
    fn targets_pick_blocks() {
        let ores = WallHackSettings {
            target: 1,
            ..WallHackSettings::default()
        };
        assert!(ores.hides("minecraft:diamond_ore"));
        assert!(!ores.hides("minecraft:stone"));
        let all = WallHackSettings {
            target: 2,
            ..WallHackSettings::default()
        };
        assert!(all.hides("minecraft:stone"));
        assert!(!all.hides("minecraft:air"));
    }
}
