//! BlockESP's pure state: the searched blocks and their box/tracer colours.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "block_esp";
pub const BLOCK_MODES: [&str; 4] = ["none", "diamonds", "ancient_debris", "ores"];
pub const SIDE_ALPHA: u8 = 25;
pub const LINE_ALPHA: u8 = 255;
pub const TRACER_ALPHA: u8 = 125;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockEspSettings {
    pub blocks: usize,
    pub shape_mode: ShapeMode,
    pub line_color: u32,
    pub side_color: u32,
    pub tracer: bool,
    pub tracer_color: u32,
    pub tracers: bool,
}

impl Default for BlockEspSettings {
    fn default() -> Self {
        Self {
            blocks: 0,
            shape_mode: ShapeMode::Lines,
            line_color: 0x00FFC8,
            side_color: 0x00FFC8,
            tracer: true,
            tracer_color: 0x00FFC8,
            tracers: false,
        }
    }
}

impl BlockEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            blocks: settings.choice("blocks").unwrap_or(defaults.blocks),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(0)),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            tracer: settings.toggle("tracer").unwrap_or(defaults.tracer),
            tracer_color: settings
                .color("tracer-color")
                .unwrap_or(defaults.tracer_color),
            tracers: settings.toggle("tracers").unwrap_or(defaults.tracers),
        }
    }

    pub fn side_argb(&self) -> u32 {
        argb(self.side_color, SIDE_ALPHA)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, LINE_ALPHA)
    }

    pub fn tracer_argb(&self) -> u32 {
        argb(self.tracer_color, TRACER_ALPHA)
    }

    /// Whether `id` is one of the selected search blocks.
    pub fn matches(&self, id: &str) -> bool {
        match self.blocks {
            1 => matches!(id, "minecraft:diamond_ore" | "minecraft:deepslate_diamond_ore"),
            2 => id == "minecraft:ancient_debris",
            3 => crate::modules::render::xray::is_ore(id),
            _ => false,
        }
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
            BlockEspSettings::from_settings(settings),
            BlockEspSettings::default()
        );
        assert_eq!(BlockEspSettings::default().side_argb(), 0x1900FFC8);
        assert_eq!(BlockEspSettings::default().tracer_argb(), 0x7D00FFC8);
    }

    #[test]
    fn block_choices_filter_ids() {
        let none = BlockEspSettings::default();
        assert!(!none.matches("minecraft:diamond_ore"));
        let diamonds = BlockEspSettings {
            blocks: 1,
            ..none
        };
        assert!(diamonds.matches("minecraft:deepslate_diamond_ore"));
        assert!(!diamonds.matches("minecraft:gold_ore"));
        let ores = BlockEspSettings {
            blocks: 3,
            ..none
        };
        assert!(ores.matches("minecraft:gold_ore"));
        assert!(!ores.matches("minecraft:stone"));
    }
}
