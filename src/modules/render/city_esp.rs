//! CityESP's pure state: finding the city block next to a target.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "city_esp";
pub const SIDE_ALPHA: u8 = 75;
pub const LINE_ALPHA: u8 = 255;
pub const CITY_BLOCKS: [&str; 5] = [
    "minecraft:obsidian",
    "minecraft:netherite_block",
    "minecraft:crying_obsidian",
    "minecraft:respawn_anchor",
    "minecraft:ancient_debris",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityEspSettings {
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
}

impl Default for CityEspSettings {
    fn default() -> Self {
        Self {
            shape_mode: ShapeMode::Both,
            side_color: 0xE10000,
            line_color: 0xE10000,
        }
    }
}

impl CityEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
        }
    }

    pub fn side_argb(&self) -> u32 {
        argb(self.side_color, SIDE_ALPHA)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, LINE_ALPHA)
    }

    /// Meteor's city block for `target`: one of the four horizontal neighbours
    /// that is blast resistant, nearest the camera (`distance_sq`), within 6 blocks.
    pub fn find_target(
        &self,
        target: [i32; 3],
        block_id: impl Fn([i32; 3]) -> Option<String>,
        distance_sq: impl Fn([i32; 3]) -> f64,
    ) -> Option<[i32; 3]> {
        let mut best: Option<[i32; 3]> = None;
        let mut best_distance = 36.0;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let candidate = [target[0] + dx, target[1], target[2] + dz];
            if !block_id(candidate).is_some_and(|id| is_city_block(&id)) {
                continue;
            }
            let distance = distance_sq(candidate);
            if distance < best_distance {
                best_distance = distance;
                best = Some(candidate);
            }
        }
        best
    }
}

pub fn is_city_block(id: &str) -> bool {
    CITY_BLOCKS.contains(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            CityEspSettings::from_settings(settings),
            CityEspSettings::default()
        );
        assert_eq!(CityEspSettings::default().side_argb(), 0x4BE10000);
        assert_eq!(CityEspSettings::default().line_argb(), 0xFFE10000);
    }

    #[test]
    fn picks_the_nearest_city_block() {
        let settings = CityEspSettings::default();
        let target = [10, 5, 10];
        let block = |pos: [i32; 3]| {
            (pos == [11, 5, 10] || pos == [10, 5, 11]).then(|| "minecraft:obsidian".to_owned())
        };
        let dist = |pos: [i32; 3]| if pos == [11, 5, 10] { 9.0 } else { 2.0 };
        assert_eq!(settings.find_target(target, block, dist), Some([10, 5, 11]));
        assert_eq!(settings.find_target(target, |_| None, dist), None);
    }
}
