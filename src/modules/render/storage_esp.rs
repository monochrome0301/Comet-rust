//! StorageESP's pure state: storage block colours and distance fading.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "storage_esp";
pub const MODES: [&str; 2] = ["box", "shader"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Chest,
    TrappedChest,
    Barrel,
    Shulker,
    EnderChest,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StorageEspSettings {
    pub mode: usize,
    pub tracers: bool,
    pub shape_mode: ShapeMode,
    pub fill_opacity: u32,
    pub outline_width: f64,
    pub glow_multiplier: f64,
    pub chest: u32,
    pub trapped_chest: u32,
    pub barrel: u32,
    pub shulker: u32,
    pub ender_chest: u32,
    pub other: u32,
    pub fade_distance: f64,
    pub hide_opened: bool,
    pub opened_color: u32,
}

impl Default for StorageEspSettings {
    fn default() -> Self {
        Self {
            mode: 1,
            tracers: false,
            shape_mode: ShapeMode::Both,
            fill_opacity: 50,
            outline_width: 1.0,
            glow_multiplier: 3.5,
            chest: 0xFFA000,
            trapped_chest: 0xFF0000,
            barrel: 0xFFA000,
            shulker: 0xFFA000,
            ender_chest: 0x7800FF,
            other: 0x8C8C8C,
            fade_distance: 6.0,
            hide_opened: false,
            opened_color: 0xCB5ACB,
        }
    }
}

impl StorageEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(defaults.mode),
            tracers: settings.toggle("tracers").unwrap_or(defaults.tracers),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            fill_opacity: settings
                .number("fill-opacity")
                .unwrap_or(defaults.fill_opacity.into()) as u32,
            outline_width: settings
                .number("width")
                .unwrap_or(defaults.outline_width),
            glow_multiplier: settings
                .number("glow-multiplier")
                .unwrap_or(defaults.glow_multiplier),
            chest: settings.color("chest").unwrap_or(defaults.chest),
            trapped_chest: settings
                .color("trapped-chest")
                .unwrap_or(defaults.trapped_chest),
            barrel: settings.color("barrel").unwrap_or(defaults.barrel),
            shulker: settings.color("shulker").unwrap_or(defaults.shulker),
            ender_chest: settings
                .color("ender-chest")
                .unwrap_or(defaults.ender_chest),
            other: settings.color("other").unwrap_or(defaults.other),
            fade_distance: settings
                .number("fade-distance")
                .unwrap_or(defaults.fade_distance),
            hide_opened: settings.toggle("hide-opened").unwrap_or(defaults.hide_opened),
            opened_color: settings
                .color("opened-color")
                .unwrap_or(defaults.opened_color),
        }
    }

    pub fn box_mode(&self) -> bool {
        self.mode == 0
    }

    pub fn shader_mode(&self) -> bool {
        self.mode == 1
    }

    pub fn kind_color(&self, kind: StorageKind) -> u32 {
        match kind {
            StorageKind::Chest => self.chest,
            StorageKind::TrappedChest => self.trapped_chest,
            StorageKind::Barrel => self.barrel,
            StorageKind::Shulker => self.shulker,
            StorageKind::EnderChest => self.ender_chest,
            StorageKind::Other => self.other,
        }
    }

    /// The line colour for a storage block entity, or `None` when hidden.
    pub fn line_color(&self, kind: StorageKind, opened: bool) -> Option<u32> {
        if opened && self.hide_opened {
            return None;
        }
        Some(argb(self.kind_color(kind), 255))
    }

    /// The fill colour for a storage block entity, or `None` when hidden.
    pub fn fill_color(&self, kind: StorageKind, opened: bool) -> Option<u32> {
        let line = self.line_color(kind, opened)?;
        Some(argb(line, self.fill_opacity.clamp(0, 255) as u8))
    }

    /// Light multiplier from squared distance to the block; `None` when too close to draw.
    pub fn fade(&self, distance_sq: f64) -> Option<f64> {
        let fade_sq = self.fade_distance * self.fade_distance;
        let alpha = if fade_sq > 0.0 && distance_sq <= fade_sq {
            distance_sq / fade_sq
        } else {
            1.0
        };
        (alpha >= 0.075).then_some(alpha)
    }
}

/// Maps a block entity registry id to Meteor's storage kinds.
pub fn kind_of(id: &str) -> Option<StorageKind> {
    match id {
        "minecraft:trapped_chest" => Some(StorageKind::TrappedChest),
        "minecraft:chest" => Some(StorageKind::Chest),
        "minecraft:barrel" => Some(StorageKind::Barrel),
        "minecraft:ender_chest" => Some(StorageKind::EnderChest),
        id if id.contains("shulker_box") => Some(StorageKind::Shulker),
        "minecraft:furnace"
        | "minecraft:blast_furnace"
        | "minecraft:smoker"
        | "minecraft:brewing_stand"
        | "minecraft:chiseled_bookshelf"
        | "minecraft:crafter"
        | "minecraft:dispenser"
        | "minecraft:dropper"
        | "minecraft:decorated_pot"
        | "minecraft:hopper" => Some(StorageKind::Other),
        _ => None,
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
            StorageEspSettings::from_settings(settings),
            StorageEspSettings::default()
        );
    }

    #[test]
    fn kinds_colours_and_fades_work() {
        assert_eq!(kind_of("minecraft:trapped_chest"), Some(StorageKind::TrappedChest));
        assert_eq!(kind_of("minecraft:chest"), Some(StorageKind::Chest));
        assert_eq!(kind_of("minecraft:white_shulker_box"), Some(StorageKind::Shulker));
        assert_eq!(kind_of("minecraft:hopper"), Some(StorageKind::Other));
        assert_eq!(kind_of("minecraft:sign"), None);
        let settings = StorageEspSettings::default();
        assert_eq!(
            settings.line_color(StorageKind::EnderChest, false),
            Some(0xFF7800FF)
        );
        assert_eq!(
            settings.fill_color(StorageKind::EnderChest, false),
            Some(argb(0x7800FF, 50))
        );
        assert!(settings.line_color(StorageKind::Chest, true).is_some());
        let hide = StorageEspSettings {
            hide_opened: true,
            ..settings
        };
        assert_eq!(hide.line_color(StorageKind::Chest, true), None);
        assert_eq!(settings.fade(0.0), None);
        assert_eq!(settings.fade(36.0), Some(1.0));
        assert_eq!(settings.fade(100.0), Some(1.0));
    }
}
