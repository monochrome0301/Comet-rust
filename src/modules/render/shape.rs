//! Shared geometry and colour helpers for the ESP-style Render modules.

use mod_api::{WorldDepth, WorldLine, WorldQuad};

pub const SHAPE_MODES: [&str; 3] = ["lines", "sides", "both"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeMode {
    Lines,
    Sides,
    Both,
}

impl ShapeMode {
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Lines,
            1 => Self::Sides,
            _ => Self::Both,
        }
    }

    pub fn lines(self) -> bool {
        matches!(self, Self::Lines | Self::Both)
    }

    pub fn sides(self) -> bool {
        matches!(self, Self::Sides | Self::Both)
    }
}

/// The ARGB colour for an opaqueness, with `rgb` as the settings give it.
pub fn argb(rgb: u32, alpha: u8) -> u32 {
    ((alpha as u32) << 24) | (rgb & 0xFFFFFF)
}

/// The 12 edges of an axis-aligned box as `(from, to)` pairs.
pub fn edges(min: [f64; 3], max: [f64; 3]) -> [([f64; 3], [f64; 3]); 12] {
    let [x1, y1, z1] = min;
    let [x2, y2, z2] = max;
    [
        ([x1, y1, z1], [x2, y1, z1]),
        ([x1, y1, z2], [x2, y1, z2]),
        ([x1, y2, z1], [x2, y2, z1]),
        ([x1, y2, z2], [x2, y2, z2]),
        ([x1, y1, z1], [x1, y2, z1]),
        ([x2, y1, z1], [x2, y2, z1]),
        ([x1, y1, z2], [x1, y2, z2]),
        ([x2, y1, z2], [x2, y2, z2]),
        ([x1, y1, z1], [x1, y1, z2]),
        ([x2, y1, z1], [x2, y1, z2]),
        ([x1, y2, z1], [x1, y2, z2]),
        ([x2, y2, z1], [x2, y2, z2]),
    ]
}

/// The six faces of an axis-aligned box: down, up, north, south, west, east.
pub fn faces(min: [f64; 3], max: [f64; 3]) -> [[[f64; 3]; 4]; 6] {
    let [x1, y1, z1] = min;
    let [x2, y2, z2] = max;
    [
        [[x1, y1, z1], [x2, y1, z1], [x2, y1, z2], [x1, y1, z2]],
        [[x1, y2, z1], [x1, y2, z2], [x2, y2, z2], [x2, y2, z1]],
        [[x1, y1, z1], [x1, y1, z2], [x1, y2, z2], [x1, y2, z1]],
        [[x1, y1, z2], [x2, y1, z2], [x2, y2, z2], [x1, y2, z2]],
        [[x1, y1, z1], [x1, y2, z1], [x2, y2, z1], [x2, y1, z1]],
        [[x2, y1, z2], [x2, y2, z2], [x2, y2, z1], [x2, y1, z1]],
    ]
}

/// The lines and quads of a box for `mode`; `side`/`line` are ARGB.
pub fn box_shapes(
    min: [f64; 3],
    max: [f64; 3],
    mode: ShapeMode,
    side: u32,
    line: u32,
    line_width: f32,
    depth: WorldDepth,
) -> (Vec<WorldLine>, Vec<WorldQuad>) {
    let mut lines = Vec::new();
    let mut quads = Vec::new();
    if mode.lines() {
        for (from, to) in edges(min, max) {
            lines.push(WorldLine::new(from, to, line, line_width, depth));
        }
    }
    if mode.sides() {
        for corners in faces(min, max) {
            quads.push(WorldQuad::new(corners, side, depth));
        }
    }
    (lines, quads)
}

/// The corner of a block as a box from `pos` to `pos + 1`, inset by `shrink`.
pub fn block_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let min = [pos[0] as f64, pos[1] as f64, pos[2] as f64];
    (min, [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_select_parts() {
        assert!(ShapeMode::Lines.lines() && !ShapeMode::Lines.sides());
        assert!(!ShapeMode::Sides.lines() && ShapeMode::Sides.sides());
        assert!(ShapeMode::Both.lines() && ShapeMode::Both.sides());
        assert_eq!(ShapeMode::from_index(1), ShapeMode::Sides);
    }

    #[test]
    fn boxes_have_edges_and_faces() {
        let (min, max) = block_box([2, 3, 4]);
        assert_eq!(min, [2.0, 3.0, 4.0]);
        assert_eq!(max, [3.0, 4.0, 5.0]);
        assert_eq!(edges(min, max).len(), 12);
        assert_eq!(faces(min, max).len(), 6);
        let (lines, quads) =
            box_shapes(min, max, ShapeMode::Both, argb(0x112233, 50), argb(0xFFFFFF, 255), 2.0, WorldDepth::ThroughWalls);
        assert_eq!(lines.len(), 12);
        assert_eq!(quads.len(), 6);
        assert_eq!(argb(0x112233, 50), 0x32112233);
    }
}
