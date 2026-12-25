//! SelfTrap's pure decision: which blocks to place around yourself.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "self_trap";
pub const TOP_MODES: [&str; 3] = ["full", "top", "anti_face_place"];
pub const BOTTOM_MODES: [&str; 2] = ["none", "single"];

pub fn is_block_item(id: &str) -> bool {
    matches!(
        id,
        "minecraft:obsidian" | "minecraft:netherite_block" | "minecraft:crying_obsidian"
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfTrapSettings {
    pub top_mode: usize,
    pub bottom_mode: usize,
    pub place_delay: u32,
    pub center: bool,
    pub turn_off: bool,
    pub rotate: bool,
}

impl Default for SelfTrapSettings {
    fn default() -> Self {
        Self {
            top_mode: 1,
            bottom_mode: 0,
            place_delay: 1,
            center: true,
            turn_off: true,
            rotate: true,
        }
    }
}

impl SelfTrapSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            top_mode: settings.choice("top-mode").unwrap_or(d.top_mode),
            bottom_mode: settings.choice("bottom-mode").unwrap_or(d.bottom_mode),
            place_delay: settings.number("place-delay").unwrap_or(d.place_delay.into()) as u32,
            center: settings.toggle("center").unwrap_or(d.center),
            turn_off: settings.toggle("turn-off").unwrap_or(d.turn_off),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

pub fn trap_positions(
    settings: &SelfTrapSettings,
    feet: [i32; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut positions = Vec::new();
    let mut add = |pos: [i32; 3]| {
        if !positions.contains(&pos) && block_at(pos).is_some_and(|id| place::is_air(&id)) {
            positions.push(pos);
        }
    };
    match settings.top_mode {
        0 => {
            add([feet[0], feet[1] + 2, feet[2]]);
            add([feet[0] + 1, feet[1] + 1, feet[2]]);
            add([feet[0] - 1, feet[1] + 1, feet[2]]);
            add([feet[0], feet[1] + 1, feet[2] + 1]);
            add([feet[0], feet[1] + 1, feet[2] - 1]);
        }
        1 => add([feet[0], feet[1] + 2, feet[2]]),
        _ => {
            add([feet[0] + 1, feet[1] + 1, feet[2]]);
            add([feet[0] - 1, feet[1] + 1, feet[2]]);
            add([feet[0], feet[1] + 1, feet[2] + 1]);
            add([feet[0], feet[1] + 1, feet[2] - 1]);
        }
    }
    if settings.bottom_mode == 1 {
        add([feet[0], feet[1] - 1, feet[2]]);
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            SelfTrapSettings::from_settings(settings),
            SelfTrapSettings::default()
        );
    }

    #[test]
    fn top_mode_places_above_the_head() {
        let settings = SelfTrapSettings::default();
        assert_eq!(
            trap_positions(&settings, [0, 64, 0], |_| Some("minecraft:air".into())),
            vec![[0, 66, 0]]
        );
    }

    #[test]
    fn full_and_bottom_add_sides_and_feet() {
        let settings = SelfTrapSettings {
            top_mode: 0,
            bottom_mode: 1,
            ..SelfTrapSettings::default()
        };
        let positions = trap_positions(&settings, [0, 64, 0], |_| Some("minecraft:air".into()));
        assert_eq!(positions.len(), 6);
        assert!(positions.contains(&[0, 63, 0]));
        assert!(positions.contains(&[1, 65, 0]));
    }
}
