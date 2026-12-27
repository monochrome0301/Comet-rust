//! Xray's pure state: which blocks stay visible and which fluids fade too.
//!
//! The block whitelist is a list setting in Meteor; here it is a choice that
//! keeps Meteor's ore default.

use crate::core::settings::Settings;

pub const MODULE: &str = "xray";
pub const WHITELISTS: [&str; 3] = ["ores", "all", "none"];
pub const FLUID_MODES: [&str; 4] = ["none", "water", "lava", "both"];

/// Meteor's default ore whitelist.
pub const ORES: [&str; 19] = [
    "minecraft:coal_ore",
    "minecraft:deepslate_coal_ore",
    "minecraft:iron_ore",
    "minecraft:deepslate_iron_ore",
    "minecraft:gold_ore",
    "minecraft:deepslate_gold_ore",
    "minecraft:lapis_ore",
    "minecraft:deepslate_lapis_ore",
    "minecraft:redstone_ore",
    "minecraft:deepslate_redstone_ore",
    "minecraft:diamond_ore",
    "minecraft:deepslate_diamond_ore",
    "minecraft:emerald_ore",
    "minecraft:deepslate_emerald_ore",
    "minecraft:copper_ore",
    "minecraft:deepslate_copper_ore",
    "minecraft:nether_gold_ore",
    "minecraft:nether_quartz_ore",
    "minecraft:ancient_debris",
];

pub fn is_ore(id: &str) -> bool {
    ORES.contains(&id)
}

pub fn is_fluid(id: &str) -> bool {
    id == "minecraft:water" || id == "minecraft:lava"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XraySettings {
    pub whitelist: usize,
    pub opacity: u32,
    pub fluid_opacity: usize,
    pub exposed_only: bool,
}

impl Default for XraySettings {
    fn default() -> Self {
        Self {
            whitelist: 0,
            opacity: 25,
            fluid_opacity: 3,
            exposed_only: false,
        }
    }
}

impl XraySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            whitelist: settings.choice("blocks").unwrap_or(defaults.whitelist),
            opacity: settings.number("opacity").unwrap_or(defaults.opacity.into()) as u32,
            fluid_opacity: settings
                .choice("fluid-opacity")
                .unwrap_or(defaults.fluid_opacity),
            exposed_only: settings
                .toggle("exposed-only")
                .unwrap_or(defaults.exposed_only),
        }
    }

    fn whitelisted(&self, id: &str) -> bool {
        match self.whitelist {
            0 => is_ore(id),
            1 => true,
            _ => false,
        }
    }

    /// Whether a block is hidden by Xray; `exposed` is whether its face shows.
    pub fn hides(&self, id: &str, exposed: bool) -> bool {
        if is_fluid(id) {
            let hidden_fluid = match self.fluid_opacity {
                1 => id == "minecraft:water",
                2 => id == "minecraft:lava",
                3 => true,
                _ => false,
            };
            return hidden_fluid && !self.whitelisted(id);
        }
        if id == "minecraft:air" || self.whitelisted(id) {
            return false;
        }
        !self.exposed_only || !exposed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(XraySettings::from_settings(settings), XraySettings::default());
    }

    #[test]
    fn keeps_ores_and_hides_stone() {
        let settings = XraySettings::default();
        assert!(!settings.hides("minecraft:diamond_ore", true));
        assert!(settings.hides("minecraft:stone", true));
        assert!(settings.hides("minecraft:water", true));
        assert!(!settings.hides("minecraft:air", true));
        let exposed = XraySettings {
            exposed_only: true,
            ..settings
        };
        assert!(!exposed.hides("minecraft:stone", true));
        assert!(exposed.hides("minecraft:stone", false));
    }
}
