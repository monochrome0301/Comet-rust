//! HoleESP's pure state: classifying holes and their colours.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "hole_esp";
pub const TOP_ALPHA: u8 = 200;
pub const BOTTOM_ALPHA: u8 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoleKind {
    Bedrock,
    Obsidian,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleEspSettings {
    pub horizontal_radius: u32,
    pub vertical_radius: u32,
    pub min_height: u32,
    pub doubles: bool,
    pub ignore_own: bool,
    pub webs: bool,
    pub shape_mode: ShapeMode,
    pub height: f64,
    pub top_quad: bool,
    pub bottom_quad: bool,
    pub bedrock_top: u32,
    pub bedrock_bottom: u32,
    pub obsidian_top: u32,
    pub obsidian_bottom: u32,
    pub mixed_top: u32,
    pub mixed_bottom: u32,
}

impl Default for HoleEspSettings {
    fn default() -> Self {
        Self {
            horizontal_radius: 10,
            vertical_radius: 5,
            min_height: 3,
            doubles: true,
            ignore_own: false,
            webs: false,
            shape_mode: ShapeMode::Both,
            height: 0.2,
            top_quad: true,
            bottom_quad: false,
            bedrock_top: 0x64FF00,
            bedrock_bottom: 0x64FF00,
            obsidian_top: 0xFF0000,
            obsidian_bottom: 0xFF0000,
            mixed_top: 0xFF7F00,
            mixed_bottom: 0xFF7F00,
        }
    }
}

impl HoleEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            horizontal_radius: settings
                .number("horizontal-radius")
                .unwrap_or(defaults.horizontal_radius.into()) as u32,
            vertical_radius: settings
                .number("vertical-radius")
                .unwrap_or(defaults.vertical_radius.into()) as u32,
            min_height: settings
                .number("min-height")
                .unwrap_or(defaults.min_height.into()) as u32,
            doubles: settings.toggle("doubles").unwrap_or(defaults.doubles),
            ignore_own: settings.toggle("ignore-own").unwrap_or(defaults.ignore_own),
            webs: settings.toggle("webs").unwrap_or(defaults.webs),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            height: settings.number("height").unwrap_or(defaults.height),
            top_quad: settings.toggle("top-quad").unwrap_or(defaults.top_quad),
            bottom_quad: settings
                .toggle("bottom-quad")
                .unwrap_or(defaults.bottom_quad),
            bedrock_top: settings.color("bedrock-top").unwrap_or(defaults.bedrock_top),
            bedrock_bottom: settings
                .color("bedrock-bottom")
                .unwrap_or(defaults.bedrock_bottom),
            obsidian_top: settings
                .color("obsidian-top")
                .unwrap_or(defaults.obsidian_top),
            obsidian_bottom: settings
                .color("obsidian-bottom")
                .unwrap_or(defaults.obsidian_bottom),
            mixed_top: settings.color("mixed-top").unwrap_or(defaults.mixed_top),
            mixed_bottom: settings
                .color("mixed-bottom")
                .unwrap_or(defaults.mixed_bottom),
        }
    }

    /// The top and bottom ARGB colours for `kind`; bottom alpha is 0 by default.
    pub fn colors(&self, kind: HoleKind) -> (u32, u32) {
        let (top, bottom) = match kind {
            HoleKind::Bedrock => (self.bedrock_top, self.bedrock_bottom),
            HoleKind::Obsidian => (self.obsidian_top, self.obsidian_bottom),
            HoleKind::Mixed => (self.mixed_top, self.mixed_bottom),
        };
        (argb(top, TOP_ALPHA), argb(bottom, BOTTOM_ALPHA))
    }

    /// Whether a hole is empty enough to stand in.
    pub fn valid_cell(&self, cell: &str, above: &[&str]) -> bool {
        if is_colliding(cell) || (cell == "minecraft:cobweb" && !self.webs) {
            return false;
        }
        !above.iter().take(self.min_height.max(1) as usize).any(|id| is_colliding(id))
    }
}

pub fn is_bedrock(id: &str) -> bool {
    id == "minecraft:bedrock"
}

pub fn is_obsidian(id: &str) -> bool {
    matches!(
        id,
        "minecraft:obsidian"
            | "minecraft:crying_obsidian"
            | "minecraft:netherite_block"
            | "minecraft:respawn_anchor"
            | "minecraft:ancient_debris"
    )
}

/// Classifies the ring around a hole: all bedrock, all obsidian, or mixed.
pub fn classify(blocks: &[&str]) -> Option<HoleKind> {
    if blocks.is_empty() {
        return None;
    }
    let mut bedrock = 0;
    let mut obsidian = 0;
    for id in blocks {
        if is_bedrock(id) {
            bedrock += 1;
        } else if is_obsidian(id) {
            obsidian += 1;
        } else {
            return None;
        }
    }
    Some(if obsidian == 0 {
        HoleKind::Bedrock
    } else if bedrock == 0 {
        HoleKind::Obsidian
    } else {
        HoleKind::Mixed
    })
}

/// Blocks that stop a hole: Meteor tests collision and breakability; the id
/// list covers the vanilla solid blocks a hole can't contain.
pub fn is_colliding(id: &str) -> bool {
    !matches!(
        id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:cobweb"
            | "minecraft:short_grass"
            | "minecraft:grass"
            | "minecraft:tall_grass"
            | "minecraft:fern"
            | "minecraft:large_fern"
            | "minecraft:dead_bush"
            | "minecraft:seagrass"
            | "minecraft:kelp"
            | "minecraft:water"
            | "minecraft:lava"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            HoleEspSettings::from_settings(settings),
            HoleEspSettings::default()
        );
        let (top, bottom) = HoleEspSettings::default().colors(HoleKind::Mixed);
        assert_eq!(top, 0xC8FF7F00);
        assert_eq!(bottom, 0x00FF7F00);
    }

    #[test]
    fn classifies_rings_and_filters_cells() {
        assert_eq!(
            classify(&["minecraft:bedrock"; 5]),
            Some(HoleKind::Bedrock)
        );
        assert_eq!(
            classify(&[
                "minecraft:obsidian",
                "minecraft:obsidian",
                "minecraft:crying_obsidian"
            ]),
            Some(HoleKind::Obsidian)
        );
        assert_eq!(
            classify(&["minecraft:bedrock", "minecraft:obsidian"]),
            Some(HoleKind::Mixed)
        );
        assert_eq!(classify(&["minecraft:stone"]), None);
        let settings = HoleEspSettings::default();
        assert!(settings.valid_cell("minecraft:air", &["minecraft:air"; 3]));
        assert!(!settings.valid_cell("minecraft:cobweb", &["minecraft:air"; 3]));
        assert!(!settings.valid_cell("minecraft:air", &["minecraft:stone", "minecraft:air", "minecraft:air"]));
    }
}
