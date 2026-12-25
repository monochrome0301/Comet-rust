//! AutoTrap's pure decision: which blocks to place around a target to trap it.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "auto_trap";
pub const PRIORITIES: [&str; 2] = ["lowest_health", "closest"];
pub const TOP_MODES: [&str; 4] = ["full", "top", "face", "none"];
pub const BOTTOM_MODES: [&str; 4] = ["single", "platform", "full", "none"];

pub fn is_obsidian_item(id: &str) -> bool {
    matches!(id, "minecraft:obsidian" | "minecraft:crying_obsidian")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoTrapSettings {
    pub place_range: f64,
    pub target_range: f64,
    pub priority: usize,
    pub place_delay: u32,
    pub blocks_per_tick: u32,
    pub top_mode: usize,
    pub bottom_mode: usize,
    pub self_toggle: bool,
    pub rotate: bool,
}

impl Default for AutoTrapSettings {
    fn default() -> Self {
        Self {
            place_range: 4.0,
            target_range: 3.0,
            priority: 0,
            place_delay: 1,
            blocks_per_tick: 1,
            top_mode: 0,
            bottom_mode: 1,
            self_toggle: true,
            rotate: true,
        }
    }
}

impl AutoTrapSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            place_range: settings.number("place-range").unwrap_or(d.place_range),
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            priority: settings.choice("target-priority").unwrap_or(d.priority),
            place_delay: settings.number("place-delay").unwrap_or(d.place_delay.into()) as u32,
            blocks_per_tick: settings.number("blocks-per-tick").unwrap_or(d.blocks_per_tick.into()) as u32,
            top_mode: settings.choice("top-blocks").unwrap_or(d.top_mode),
            bottom_mode: settings.choice("bottom-blocks").unwrap_or(d.bottom_mode),
            self_toggle: settings.toggle("self-toggle").unwrap_or(d.self_toggle),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// Candidate trap positions around `target_feet`, filtered to replaceable air and ranged from
/// `player_pos`, farthest first.
pub fn trap_positions(
    settings: &AutoTrapSettings,
    target_feet: [i32; 3],
    player_pos: [f64; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut positions: Vec<[i32; 3]> = Vec::new();
    let mut add = |pos: [i32; 3]| {
        if positions.contains(&pos) {
            return;
        }
        if !block_at(pos).is_some_and(|id| place::is_air(&id)) {
            return;
        }
        let d = dist(player_pos, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
        if d <= settings.place_range {
            positions.push(pos);
        }
    };
    match settings.top_mode {
        0 => {
            add([target_feet[0], target_feet[1] + 2, target_feet[2]]);
            add([target_feet[0] + 1, target_feet[1] + 1, target_feet[2]]);
            add([target_feet[0] - 1, target_feet[1] + 1, target_feet[2]]);
            add([target_feet[0], target_feet[1] + 1, target_feet[2] + 1]);
            add([target_feet[0], target_feet[1] + 1, target_feet[2] - 1]);
        }
        1 => add([target_feet[0], target_feet[1] + 2, target_feet[2]]),
        2 => {
            add([target_feet[0] + 1, target_feet[1] + 1, target_feet[2]]);
            add([target_feet[0] - 1, target_feet[1] + 1, target_feet[2]]);
            add([target_feet[0], target_feet[1] + 1, target_feet[2] + 1]);
            add([target_feet[0], target_feet[1] + 1, target_feet[2] - 1]);
        }
        _ => {}
    }
    match settings.bottom_mode {
        0 => add([target_feet[0], target_feet[1] - 1, target_feet[2]]),
        1 => {
            add([target_feet[0], target_feet[1] - 1, target_feet[2]]);
            add([target_feet[0] + 1, target_feet[1] - 1, target_feet[2]]);
            add([target_feet[0] - 1, target_feet[1] - 1, target_feet[2]]);
            add([target_feet[0], target_feet[1] - 1, target_feet[2] + 1]);
            add([target_feet[0], target_feet[1] - 1, target_feet[2] - 1]);
        }
        2 => {
            add([target_feet[0], target_feet[1] - 1, target_feet[2]]);
            add([target_feet[0] + 1, target_feet[1], target_feet[2]]);
            add([target_feet[0] - 1, target_feet[1], target_feet[2]]);
            add([target_feet[0], target_feet[1], target_feet[2] + 1]);
            add([target_feet[0], target_feet[1], target_feet[2] - 1]);
        }
        _ => {}
    }
    positions.sort_by(|a, b| {
        let da = dist(player_pos, [a[0] as f64 + 0.5, a[1] as f64 + 0.5, a[2] as f64 + 0.5]);
        let db = dist(player_pos, [b[0] as f64 + 0.5, b[1] as f64 + 0.5, b[2] as f64 + 0.5]);
        db.total_cmp(&da)
    });
    positions
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoTrapSettings::from_settings(settings),
            AutoTrapSettings::default()
        );
    }

    #[test]
    fn builds_top_and_platform_around_the_target() {
        let settings = AutoTrapSettings::default();
        let target = [0, 64, 0];
        let positions = trap_positions(&settings, target, [0.5, 64.0, 0.5], |_| {
            Some("minecraft:air".into())
        });
        assert!(positions.contains(&[0, 66, 0]));
        assert!(positions.contains(&[0, 65, 1]));
        assert!(positions.contains(&[0, 63, 0]));
        assert!(positions.contains(&[1, 63, 0]));
        assert_eq!(positions[0], [0, 66, 0]);
    }

    #[test]
    fn none_modes_produce_nothing() {
        let settings = AutoTrapSettings {
            top_mode: 3,
            bottom_mode: 3,
            ..AutoTrapSettings::default()
        };
        assert!(trap_positions(&settings, [0, 64, 0], [0.0; 3], |_| Some("minecraft:air".into())).is_empty());
    }
}
