//! NoRender's pure state: the overlay flags the host hooks can honour.
//!
//! Meteor's particle, block-entity and entity lists have no setting type
//! here, so they are left out; every scalar flag is kept with its default.

use crate::core::settings::Settings;

pub const MODULE: &str = "no_render";
pub const BANNER_MODES: [&str; 3] = ["everything", "pillar", "none"];

/// Every scalar toggle, in Meteor's order, all off by default.
pub const TOGGLES: [&str; 44] = [
    "portal-overlay",
    "spyglass-overlay",
    "nausea",
    "pumpkin-overlay",
    "powdered-snow-overlay",
    "fire-overlay",
    "liquid-overlay",
    "in-wall-overlay",
    "vignette",
    "gui-background",
    "totem-animation",
    "eating-particles",
    "enchantment-glint",
    "boss-bar",
    "scoreboard",
    "crosshair",
    "title",
    "held-item-name",
    "obfuscation",
    "potion-icons",
    "message-signature-indicator",
    "weather",
    "world-border",
    "blindness",
    "darkness",
    "fog",
    "enchantment-table-book",
    "sign-text",
    "block-break-overlay",
    "beacon-beams",
    "falling-blocks",
    "cave-culling",
    "map-markers",
    "map-contents",
    "firework-explosions",
    "barrier-invisibility",
    "texture-rotations",
    "drop-spawn-packets",
    "armor",
    "invisibility",
    "glowing",
    "spawner-entities",
    "dead-entities",
    "nametags",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoRenderSettings {
    values: Vec<bool>,
    pub banners: usize,
}

impl Default for NoRenderSettings {
    fn default() -> Self {
        Self {
            values: vec![false; TOGGLES.len()],
            banners: 0,
        }
    }
}

impl NoRenderSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let values = TOGGLES
            .iter()
            .map(|key| settings.toggle(key).unwrap_or(false))
            .collect();
        Self {
            values,
            banners: settings.choice("banners").unwrap_or(0),
        }
    }

    pub fn on(&self, key: &str) -> bool {
        TOGGLES
            .iter()
            .position(|name| *name == key)
            .and_then(|index| self.values.get(index).copied())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        let parsed = NoRenderSettings::from_settings(settings);
        assert_eq!(parsed, NoRenderSettings::default());
        assert!(!parsed.on("weather"));
        assert_eq!(parsed.banners, 0);
    }

    #[test]
    fn every_toggle_is_registered() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert!(TOGGLES.iter().all(|key| settings.toggle(key).is_some()));
    }
}
