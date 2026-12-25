//! AutoCity's pure decision: which of a target's feet blocks to mine.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_city";
pub const SWITCH_MODES: [&str; 2] = ["normal", "silent"];

pub fn is_city_block(id: &str) -> bool {
    matches!(
        id,
        "minecraft:obsidian"
            | "minecraft:netherite_block"
            | "minecraft:crying_obsidian"
            | "minecraft:respawn_anchor"
            | "minecraft:ancient_debris"
    )
}

pub fn is_pickaxe(id: &str) -> bool {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    path == "diamond_pickaxe" || path == "netherite_pickaxe"
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoCitySettings {
    pub target_range: f64,
    pub break_range: f64,
    pub silent: bool,
    pub support: bool,
    pub place_range: f64,
    pub rotate: bool,
}

impl Default for AutoCitySettings {
    fn default() -> Self {
        Self {
            target_range: 5.5,
            break_range: 4.5,
            silent: false,
            support: true,
            place_range: 4.5,
            rotate: true,
        }
    }
}

impl AutoCitySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            break_range: settings.number("break-range").unwrap_or(d.break_range),
            silent: settings.choice("switch-mode").unwrap_or(0) == 1,
            support: settings.toggle("support").unwrap_or(d.support),
            place_range: settings.number("place-range").unwrap_or(d.place_range),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// The closest city block beside the target's feet that is within `break_range` of the player.
pub fn city_block(
    settings: &AutoCitySettings,
    target_feet: [i32; 3],
    player_pos: [f64; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Option<[i32; 3]> {
    let mut best: Option<([i32; 3], f64)> = None;
    for offset in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        let pos = [target_feet[0] + offset[0], target_feet[1], target_feet[2] + offset[2]];
        if !block_at(pos).as_deref().is_some_and(is_city_block) {
            continue;
        }
        let d = dist(player_pos, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
        if d > settings.break_range {
            continue;
        }
        if best.is_none_or(|(_, current)| d < current) {
            best = Some((pos, d));
        }
    }
    best.map(|(pos, _)| pos)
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
            AutoCitySettings::from_settings(settings),
            AutoCitySettings::default()
        );
    }

    #[test]
    fn finds_the_nearest_city_block() {
        let settings = AutoCitySettings::default();
        let target = [0, 64, 0];
        let player = [2.5, 64.0, 0.5];
        let found = city_block(&settings, target, player, |pos| {
            Some(if pos == [1, 64, 0] {
                "minecraft:obsidian".into()
            } else if pos == [-1, 64, 0] {
                "minecraft:netherite_block".into()
            } else {
                "minecraft:stone".into()
            })
        });
        assert_eq!(found, Some([1, 64, 0]));
    }

    #[test]
    fn ignores_blocks_out_of_break_range() {
        let settings = AutoCitySettings { break_range: 1.0, ..AutoCitySettings::default() };
        assert_eq!(
            city_block(&settings, [0, 64, 0], [10.0, 64.0, 0.0], |pos| {
                Some(if pos == [1, 64, 0] {
                    "minecraft:obsidian".into()
                } else {
                    "minecraft:stone".into()
                })
            }),
            None
        );
    }
}
