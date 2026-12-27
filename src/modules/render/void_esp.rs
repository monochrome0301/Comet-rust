//! VoidESP's pure state: finding holes in the bedrock floor.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "void_esp";
pub const FILL_ALPHA: u8 = 50;
pub const LINE_ALPHA: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoidEspSettings {
    pub air_only: bool,
    pub horizontal_radius: u64,
    pub hole_height: u32,
    pub nether_roof: bool,
    pub shape_mode: ShapeMode,
    pub fill_color: u32,
    pub line_color: u32,
}

impl Default for VoidEspSettings {
    fn default() -> Self {
        Self {
            air_only: false,
            horizontal_radius: 64,
            hole_height: 1,
            nether_roof: true,
            shape_mode: ShapeMode::Both,
            fill_color: 0xE11919,
            line_color: 0xE119FF,
        }
    }
}

impl VoidEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            air_only: settings.toggle("air-only").unwrap_or(defaults.air_only),
            horizontal_radius: settings
                .number("horizontal-radius")
                .unwrap_or(defaults.horizontal_radius as f64) as u64,
            hole_height: settings
                .number("hole-height")
                .unwrap_or(defaults.hole_height.into()) as u32,
            nether_roof: settings.toggle("nether-roof").unwrap_or(defaults.nether_roof),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            fill_color: settings.color("fill-color").unwrap_or(defaults.fill_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
        }
    }

    pub fn fill_argb(&self) -> u32 {
        argb(self.fill_color, FILL_ALPHA)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, LINE_ALPHA)
    }

    /// Whether `id` is a block the void can show through, as Meteor checks.
    pub fn is_open(&self, id: &str) -> bool {
        if self.air_only {
            id == "minecraft:air"
        } else {
            id != "minecraft:bedrock"
        }
    }

    /// A column is a hole when every block in its height check is open.
    pub fn is_hole(&self, column: &[&str]) -> bool {
        let needed = self.hole_height.max(1) as usize;
        column.len() >= needed && column.iter().take(needed).all(|id| self.is_open(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            VoidEspSettings::from_settings(settings),
            VoidEspSettings::default()
        );
        assert_eq!(VoidEspSettings::default().fill_argb(), 0x32E11919);
        assert_eq!(VoidEspSettings::default().line_argb(), 0xFFE119FF);
    }

    #[test]
    fn holes_are_missing_bedrock_or_air() {
        let settings = VoidEspSettings::default();
        assert!(settings.is_hole(&["minecraft:air"]));
        assert!(settings.is_hole(&["minecraft:stone"]));
        assert!(!settings.is_hole(&["minecraft:bedrock"]));
        let air_only = VoidEspSettings {
            air_only: true,
            hole_height: 2,
            ..settings
        };
        assert!(air_only.is_hole(&["minecraft:air", "minecraft:air"]));
        assert!(!air_only.is_hole(&["minecraft:air", "minecraft:stone"]));
    }
}
