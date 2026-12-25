//! AntiAnvil's pure decision: which unsupported anvil above you to prop up with obsidian.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "anti_anvil";
pub const ANVIL_ID: &str = "minecraft:anvil";
pub const OBSIDIAN_ID: &str = "minecraft:obsidian";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AntiAnvilSettings {
    pub rotate: bool,
}

impl Default for AntiAnvilSettings {
    fn default() -> Self {
        Self { rotate: true }
    }
}

impl AntiAnvilSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            rotate: settings
                .toggle("rotate")
                .unwrap_or(Self::default().rotate),
        }
    }
}

/// The air block below the first anvil from 3 to 7 blocks above the player, if any.
pub fn scan_target(
    player_pos: [i32; 3],
    mut block_at: impl FnMut([i32; 3]) -> Option<String>,
) -> Option<[i32; 3]> {
    for i in 0..=4 {
        let pos = [player_pos[0], player_pos[1] + i + 3, player_pos[2]];
        if block_at(pos).as_deref() != Some(ANVIL_ID) {
            continue;
        }
        let below = [pos[0], pos[1] - 1, pos[2]];
        if block_at(below).as_deref().is_some_and(place::is_air) {
            return Some(below);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AntiAnvilSettings::from_settings(settings),
            AntiAnvilSettings::default()
        );
    }

    #[test]
    fn finds_the_air_below_an_unsupported_anvil() {
        let player = [0, 64, 0];
        let anvil_at = [0, 70, 0];
        let below = [0, 69, 0];
        let target = scan_target(player, |pos| match pos {
            p if p == anvil_at => Some("minecraft:anvil".to_string()),
            p if p == below => Some("minecraft:air".to_string()),
            _ => Some("minecraft:stone".to_string()),
        });
        assert_eq!(target, Some(below));
    }

    #[test]
    fn skips_a_supported_anvil_and_ignores_unloaded_blocks() {
        let player = [0, 64, 0];
        assert_eq!(
            scan_target(player, |pos| {
                if pos == [0, 67, 0] {
                    Some("minecraft:anvil".to_string())
                } else if pos == [0, 66, 0] {
                    Some("minecraft:obsidian".to_string())
                } else {
                    None
                }
            }),
            None
        );
        assert_eq!(
            scan_target(player, |pos| {
                if pos == [0, 67, 0] {
                    Some("minecraft:anvil".to_string())
                } else if pos == [0, 66, 0] {
                    Some("minecraft:stone".to_string())
                } else {
                    None
                }
            }),
            None
        );
    }

    #[test]
    fn only_the_plain_anvil_counts() {
        let player = [0, 64, 0];
        assert_eq!(
            scan_target(player, |pos| {
                if pos == [0, 67, 0] {
                    Some("minecraft:chipped_anvil".to_string())
                } else if pos == [0, 66, 0] {
                    Some("minecraft:air".to_string())
                } else {
                    None
                }
            }),
            None
        );
    }
}
