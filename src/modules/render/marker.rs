//! Marker's pure state: a cuboid marker shape and its dimension.
//!
//! Meteor's marker is a list of user-created shapes with BlockPos corners; the
//! setting schema has no list or position setting, so one cuboid is kept with
//! its corners in state and the active toggle and render settings registered.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "marker";
pub const DIMENSIONS: [&str; 3] = ["minecraft:overworld", "minecraft:nether", "minecraft:the_end"];
pub const MODES: [&str; 1] = ["full"];
pub const SIDE_ALPHA: u8 = 50;
pub const LINE_ALPHA: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerSettings {
    pub active: bool,
    pub dimension: usize,
    pub mode: usize,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
}

impl Default for MarkerSettings {
    fn default() -> Self {
        Self {
            active: false,
            dimension: 0,
            mode: 0,
            shape_mode: ShapeMode::Both,
            side_color: 0x0064FF,
            line_color: 0x0064FF,
        }
    }
}

impl MarkerSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            active: settings.toggle("active").unwrap_or(defaults.active),
            dimension: settings.choice("dimension").unwrap_or(defaults.dimension),
            mode: settings.choice("mode").unwrap_or(defaults.mode),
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

    pub fn visible_in(&self, dimension: &str) -> bool {
        self.active && DIMENSIONS.get(self.dimension).copied() == Some(dimension)
    }

    /// The marker box spanning both corners, inclusive of the far corner block.
    pub fn bounds(&self, pos1: [i32; 3], pos2: [i32; 3]) -> ([f64; 3], [f64; 3]) {
        let mut min = [0.0; 3];
        let mut max = [0.0; 3];
        for axis in 0..3 {
            let a = pos1[axis].min(pos2[axis]);
            let b = pos1[axis].max(pos2[axis]) + 1;
            min[axis] = a as f64;
            max[axis] = b as f64;
        }
        (min, max)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerState {
    pub pos1: [i32; 3],
    pub pos2: [i32; 3],
}

impl MarkerState {
    pub fn set(&mut self, pos1: [i32; 3], pos2: [i32; 3]) {
        self.pos1 = pos1;
        self.pos2 = pos2;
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
            MarkerSettings::from_settings(settings),
            MarkerSettings::default()
        );
        let settings = MarkerSettings::default();
        assert_eq!(settings.side_argb(), 0x320064FF);
        assert_eq!(settings.line_argb(), 0xFF0064FF);
        assert!(!settings.visible_in("minecraft:overworld"));
    }

    #[test]
    fn box_covers_both_corners_and_dimension() {
        let settings = MarkerSettings {
            active: true,
            ..MarkerSettings::default()
        };
        assert!(settings.visible_in("minecraft:overworld"));
        assert!(!settings.visible_in("minecraft:the_nether"));
        let (min, max) = settings.bounds([5, 10, -2], [2, 4, 3]);
        assert_eq!(min, [2.0, 4.0, -2.0]);
        assert_eq!(max, [6.0, 11.0, 4.0]);
        let mut state = MarkerState::default();
        state.set([1, 2, 3], [4, 5, 6]);
        assert_eq!(state.pos2, [4, 5, 6]);
    }
}
