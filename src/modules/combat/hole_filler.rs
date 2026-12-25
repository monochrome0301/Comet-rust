//! HoleFiller's pure decision: find safe holes near targets and fill them.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "hole_filler";

pub fn is_block_item(id: &str) -> bool {
    matches!(
        id,
        "minecraft:obsidian" | "minecraft:crying_obsidian" | "minecraft:netherite_block"
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleFillerSettings {
    pub search_radius: i32,
    pub place_range: f64,
    pub doubles: bool,
    pub rotate: bool,
    pub place_delay: u32,
    pub blocks_per_tick: u32,
    pub smart: bool,
    pub target_range: f64,
    pub feet_range: f64,
}

impl Default for HoleFillerSettings {
    fn default() -> Self {
        Self {
            search_radius: 5,
            place_range: 4.5,
            doubles: true,
            rotate: false,
            place_delay: 1,
            blocks_per_tick: 3,
            smart: true,
            target_range: 7.0,
            feet_range: 1.5,
        }
    }
}

impl HoleFillerSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            search_radius: settings.number("search-radius").unwrap_or(d.search_radius.into()) as i32,
            place_range: settings.number("place-range").unwrap_or(d.place_range),
            doubles: settings.toggle("doubles").unwrap_or(d.doubles),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            place_delay: settings.number("place-delay").unwrap_or(d.place_delay.into()) as u32,
            blocks_per_tick: settings.number("blocks-per-tick").unwrap_or(d.blocks_per_tick.into()) as u32,
            smart: settings.toggle("smart").unwrap_or(d.smart),
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            feet_range: settings.number("feet-range").unwrap_or(d.feet_range),
        }
    }
}

/// A one-block hole: air with solid blocks on all four sides and below.
pub fn is_hole(pos: [i32; 3], block_at: impl Fn([i32; 3]) -> Option<String>) -> bool {
    if !block_at(pos).is_some_and(|id| place::is_air(&id)) {
        return false;
    }
    let solid = |p: [i32; 3]| block_at(p).is_some_and(|id| !place::is_air(&id));
    solid([pos[0] + 1, pos[1], pos[2]])
        && solid([pos[0] - 1, pos[1], pos[2]])
        && solid([pos[0], pos[1], pos[2] + 1])
        && solid([pos[0], pos[1], pos[2] - 1])
        && solid([pos[0], pos[1] - 1, pos[2]])
}

/// Holes within `search_radius` of `center`, optionally only those near a target's feet.
pub fn holes(
    settings: &HoleFillerSettings,
    center: [i32; 3],
    player_pos: [f64; 3],
    targets: &[[f64; 3]],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    if settings.smart && targets.is_empty() {
        return Vec::new();
    }
    let r = settings.search_radius.max(1);
    let mut found = Vec::new();
    for dx in -r..=r {
        for dy in -1..=1 {
            for dz in -r..=r {
                let pos = [center[0] + dx, center[1] + dy, center[2] + dz];
                let d = dist(player_pos, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
                if d > settings.place_range || !is_hole(pos, &block_at) {
                    continue;
                }
                if settings.smart {
                    let near_target = targets.iter().any(|target| {
                        dist(
                            *target,
                            [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5],
                        ) <= settings.feet_range
                    });
                    if !near_target {
                        continue;
                    }
                }
                found.push(pos);
            }
        }
    }
    found.sort_by(|a, b| {
        let da = dist(player_pos, [a[0] as f64 + 0.5, a[1] as f64 + 0.5, a[2] as f64 + 0.5]);
        let db = dist(player_pos, [b[0] as f64 + 0.5, b[1] as f64 + 0.5, b[2] as f64 + 0.5]);
        da.total_cmp(&db)
    });
    found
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
            HoleFillerSettings::from_settings(settings),
            HoleFillerSettings::default()
        );
    }

    #[test]
    fn detects_a_hole() {
        let hole = [0, 64, 0];
        let block_at = |pos: [i32; 3]| {
            Some(if pos == hole { "minecraft:air".into() } else { "minecraft:obsidian".into() })
        };
        assert!(is_hole(hole, block_at));
        assert!(!is_hole([0, 65, 0], block_at));
    }

    #[test]
    fn finds_holes_near_targets_only_when_smart() {
        let settings = HoleFillerSettings {
            search_radius: 1,
            smart: false,
            ..HoleFillerSettings::default()
        };
        let hole = [1, 64, 0];
        let block_at = |pos: [i32; 3]| {
            Some(if pos == hole { "minecraft:air".into() } else { "minecraft:obsidian".into() })
        };
        let found = holes(&settings, [0, 64, 0], [0.5, 64.0, 0.5], &[], block_at);
        assert_eq!(found, vec![hole]);
        let smart = HoleFillerSettings { smart: true, ..settings };
        assert!(holes(&smart, [0, 64, 0], [0.5, 64.0, 0.5], &[], block_at).is_empty());
        assert_eq!(
            holes(&smart, [0, 64, 0], [0.5, 64.0, 0.5], &[[1.5, 64.0, 0.5]], block_at),
            vec![hole]
        );
    }
}
