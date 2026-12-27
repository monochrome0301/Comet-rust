//! LightOverlay's pure state: where mobs can spawn and the cross colours.

use crate::core::settings::Settings;
use crate::modules::render::shape::argb;

pub const MODULE: &str = "light_overlay";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spawn {
    Never,
    Potential,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightOverlaySettings {
    pub horizontal_range: u32,
    pub vertical_range: u32,
    pub see_through_blocks: bool,
    pub light_level: u32,
    pub color: u32,
    pub potential_color: u32,
}

impl Default for LightOverlaySettings {
    fn default() -> Self {
        Self {
            horizontal_range: 8,
            vertical_range: 4,
            see_through_blocks: false,
            light_level: 0,
            color: 0xE11919,
            potential_color: 0xE1E119,
        }
    }
}

impl LightOverlaySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            horizontal_range: settings
                .number("horizontal-range")
                .unwrap_or(defaults.horizontal_range.into()) as u32,
            vertical_range: settings
                .number("vertical-range")
                .unwrap_or(defaults.vertical_range.into()) as u32,
            see_through_blocks: settings
                .toggle("see-through-blocks")
                .unwrap_or(defaults.see_through_blocks),
            light_level: settings
                .number("light-level")
                .unwrap_or(defaults.light_level.into()) as u32,
            color: settings.color("color").unwrap_or(defaults.color),
            potential_color: settings
                .color("potential-color")
                .unwrap_or(defaults.potential_color),
        }
    }

    /// Meteor's `BlockUtils.isValidMobSpawn`: air/snow above a spawnable floor,
    /// block light within the limit, and sky light deciding current vs potential.
    pub fn spawn(
        &self,
        block_id: &str,
        floor_id: &str,
        block_light: u32,
        sky_light: u32,
    ) -> Spawn {
        if !matches!(block_id, "minecraft:air" | "minecraft:snow") {
            return Spawn::Never;
        }
        if !is_valid_spawn_block(floor_id) {
            return Spawn::Never;
        }
        if block_light > self.light_level {
            Spawn::Never
        } else if sky_light > self.light_level {
            Spawn::Potential
        } else {
            Spawn::Always
        }
    }

    pub fn color_argb(&self, spawn: Spawn) -> Option<u32> {
        match spawn {
            Spawn::Never => None,
            Spawn::Potential => Some(argb(self.potential_color, 255)),
            Spawn::Always => Some(argb(self.color, 255)),
        }
    }
}

pub fn is_valid_spawn_block(floor_id: &str) -> bool {
    matches!(floor_id, "minecraft:soul_sand" | "minecraft:mud")
        || !matches!(
            floor_id,
            "minecraft:bedrock"
                | "minecraft:barrier"
                | "minecraft:scaffolding"
                | "minecraft:glass"
                | "minecraft:air"
                | "minecraft:cave_air"
                | "minecraft:void_air"
                | "minecraft:water"
                | "minecraft:lava"
        )
}

/// The two crossed lines drawn on top of a spawnable block.
pub fn cross_lines(pos: [i32; 3]) -> [([f64; 3], [f64; 3]); 2] {
    let x = pos[0] as f64;
    let y = pos[1] as f64 + 0.0075;
    let z = pos[2] as f64;
    [
        ([x, y, z], [x + 1.0, y, z + 1.0]),
        ([x + 1.0, y, z], [x, y, z + 1.0]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            LightOverlaySettings::from_settings(settings),
            LightOverlaySettings::default()
        );
        assert_eq!(
            LightOverlaySettings::default().color_argb(Spawn::Always),
            Some(0xFFE11919)
        );
    }

    #[test]
    fn spawn_states_follow_lights() {
        let settings = LightOverlaySettings::default();
        assert_eq!(
            settings.spawn("minecraft:air", "minecraft:stone", 0, 0),
            Spawn::Always
        );
        assert_eq!(
            settings.spawn("minecraft:air", "minecraft:stone", 0, 1),
            Spawn::Potential
        );
        assert_eq!(
            settings.spawn("minecraft:air", "minecraft:stone", 1, 0),
            Spawn::Never
        );
        assert_eq!(
            settings.spawn("minecraft:stone", "minecraft:stone", 0, 0),
            Spawn::Never
        );
        assert_eq!(
            settings.spawn("minecraft:air", "minecraft:bedrock", 0, 0),
            Spawn::Never
        );
        let lines = cross_lines([2, 3, 4]);
        assert_eq!(lines[0].0, [2.0, 3.0075, 4.0]);
        assert_eq!(lines[1].1, [2.0, 3.0075, 5.0]);
    }
}
