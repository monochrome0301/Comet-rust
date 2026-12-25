//! AntiAnchor's pure decision: when to cover your head against an anchor above you.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "anti_anchor";
pub const ANCHOR_ID: &str = "minecraft:respawn_anchor";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AntiAnchorSettings {
    pub rotate: bool,
}

impl Default for AntiAnchorSettings {
    fn default() -> Self {
        Self { rotate: true }
    }
}

impl AntiAnchorSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            rotate: settings
                .toggle("rotate")
                .unwrap_or(Self::default().rotate),
        }
    }
}

/// The air block above the player's head when a respawn anchor sits above it.
pub fn target(player_pos: [i32; 3], above_two: Option<&str>, above: Option<&str>) -> Option<[i32; 3]> {
    if above_two == Some(ANCHOR_ID) && above.is_some_and(place::is_air) {
        Some([player_pos[0], player_pos[1] + 1, player_pos[2]])
    } else {
        None
    }
}

pub fn is_slab(item_id: &str) -> bool {
    item_id.starts_with("minecraft:") && item_id.ends_with("_slab")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AntiAnchorSettings::from_settings(settings),
            AntiAnchorSettings::default()
        );
    }

    #[test]
    fn target_needs_the_anchor_above_and_air_at_the_head() {
        let pos = [1, 64, -2];
        assert_eq!(
            target(pos, Some(ANCHOR_ID), Some("minecraft:air")),
            Some([1, 65, -2])
        );
        assert_eq!(target(pos, Some(ANCHOR_ID), Some("minecraft:stone")), None);
        assert_eq!(target(pos, None, Some("minecraft:air")), None);
        assert_eq!(target(pos, Some(ANCHOR_ID), None), None);
    }

    #[test]
    fn slab_ids_match() {
        assert!(is_slab("minecraft:oak_slab"));
        assert!(is_slab("minecraft:polished_blackstone_slab"));
        assert!(!is_slab("minecraft:stone"));
        assert!(!is_slab("mod:custom_slab"));
    }
}
