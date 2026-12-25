//! Burrow's pure decision: when you can burrow and which block to place at your feet.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "burrow";
pub const BLOCKS: [&str; 4] = ["echest", "obsidian", "anvil", "held"];

pub fn matches_block(choice: usize, item_id: &str) -> bool {
    match choice {
        0 => item_id == "minecraft:ender_chest",
        1 => matches!(item_id, "minecraft:obsidian" | "minecraft:crying_obsidian"),
        2 => matches!(
            item_id,
            "minecraft:anvil" | "minecraft:chipped_anvil" | "minecraft:damaged_anvil"
        ),
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurrowSettings {
    pub block: usize,
    pub instant: bool,
    pub automatic: bool,
    pub trigger_height: f64,
    pub rubberband_height: f64,
    pub only_in_holes: bool,
    pub center: bool,
    pub rotate: bool,
}

impl Default for BurrowSettings {
    fn default() -> Self {
        Self {
            block: 0,
            instant: true,
            automatic: true,
            trigger_height: 1.12,
            rubberband_height: 12.0,
            only_in_holes: false,
            center: true,
            rotate: true,
        }
    }
}

impl BurrowSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            block: settings.choice("block-to-use").unwrap_or(d.block),
            instant: settings.toggle("instant").unwrap_or(d.instant),
            automatic: settings.toggle("automatic").unwrap_or(d.automatic),
            trigger_height: settings.number("trigger-height").unwrap_or(d.trigger_height),
            rubberband_height: settings.number("rubberband-height").unwrap_or(d.rubberband_height),
            only_in_holes: settings.toggle("only-in-holes").unwrap_or(d.only_in_holes),
            center: settings.toggle("center").unwrap_or(d.center),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// Whether headroom exists at `feet`: the feet cell and the head cell must be replaceable.
pub fn headroom(feet: [i32; 3], block_at: impl Fn([i32; 3]) -> Option<String>) -> bool {
    let head = [feet[0], feet[1] + 1, feet[2]];
    block_at(feet).is_some_and(|id| place::is_air(&id))
        && block_at(head).is_some_and(|id| place::is_air(&id))
}

/// Instant burrows at once; non-instant waits until the player rises `trigger_height` above
/// `start_y`.
pub fn should_burrow(settings: &BurrowSettings, player_y: f64, start_y: i32) -> bool {
    settings.instant || player_y > start_y as f64 + settings.trigger_height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BurrowSettings::from_settings(settings),
            BurrowSettings::default()
        );
    }

    #[test]
    fn block_choices_match() {
        assert!(matches_block(0, "minecraft:ender_chest"));
        assert!(matches_block(1, "minecraft:crying_obsidian"));
        assert!(matches_block(2, "minecraft:anvil"));
        assert!(!matches_block(0, "minecraft:obsidian"));
        assert!(matches_block(3, "minecraft:dirt"));
    }

    #[test]
    fn headroom_needs_two_air_cells() {
        assert!(headroom([0, 64, 0], |_| Some("minecraft:air".into())));
        assert!(!headroom([0, 64, 0], |pos| Some(
            if pos == [0, 65, 0] { "minecraft:stone".into() } else { "minecraft:air".into() }
        )));
    }

    #[test]
    fn trigger_height_gates_non_instant_burrow() {
        let settings = BurrowSettings {
            instant: false,
            trigger_height: 1.12,
            ..BurrowSettings::default()
        };
        assert!(!should_burrow(&settings, 64.0, 64));
        assert!(should_burrow(&settings, 65.2, 64));
        let instant = BurrowSettings::default();
        assert!(should_burrow(&instant, 64.0, 64));
    }
}
