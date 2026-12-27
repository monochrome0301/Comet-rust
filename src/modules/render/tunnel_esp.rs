//! TunnelESP's pure state: deciding which cells are walkable tunnel centres.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "tunnel_esp";
pub const SIDE_ALPHA: u8 = 50;
pub const LINE_ALPHA: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelSide {
    FullyBlocked,
    PartiallyBlocked,
    Walkable,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TunnelEspSettings {
    pub height: f64,
    pub connected: bool,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
}

impl Default for TunnelEspSettings {
    fn default() -> Self {
        Self {
            height: 0.1,
            connected: true,
            shape_mode: ShapeMode::Both,
            side_color: 0xFFAF19,
            line_color: 0xFFAF19,
        }
    }
}

impl TunnelEspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            height: settings.number("height").unwrap_or(defaults.height),
            connected: settings.toggle("connected").unwrap_or(defaults.connected),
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
}

/// Meteor's side classification for a neighbouring cell.
pub fn side(walkable: bool, walk_through: bool, walk_through_above: bool) -> TunnelSide {
    if walkable {
        TunnelSide::Walkable
    } else if !walk_through && !walk_through_above {
        TunnelSide::FullyBlocked
    } else {
        TunnelSide::PartiallyBlocked
    }
}

/// Whether a cell with sides `[+x, -x, +z, -z]` is a straight tunnel centre.
pub fn is_tunnel_centre(walkable: bool, sides: [TunnelSide; 4]) -> bool {
    if !walkable || sides.contains(&TunnelSide::PartiallyBlocked) {
        return false;
    }
    use TunnelSide::{FullyBlocked, Walkable};
    (sides[0] == Walkable && sides[1] == Walkable && sides[2] == FullyBlocked && sides[3] == FullyBlocked)
        || (sides[0] == FullyBlocked
            && sides[1] == FullyBlocked
            && sides[2] == Walkable
            && sides[3] == Walkable)
}

/// The highlighted box of a tunnel cell, `height` tall.
pub fn cell_box(pos: [i32; 3], height: f64) -> ([f64; 3], [f64; 3]) {
    let h = height.clamp(0.01, 1.0);
    let inset = (1.0 - h) / 2.0;
    (
        [pos[0] as f64, pos[1] as f64 + inset, pos[2] as f64],
        [pos[0] as f64 + 1.0, pos[1] as f64 + inset + h, pos[2] as f64 + 1.0],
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
            TunnelEspSettings::from_settings(settings),
            TunnelEspSettings::default()
        );
        assert_eq!(TunnelEspSettings::default().side_argb(), 0x32FFAF19);
    }

    #[test]
    fn straight_corridors_are_tunnels() {
        use TunnelSide::{FullyBlocked, PartiallyBlocked, Walkable};
        assert!(is_tunnel_centre(
            true,
            [Walkable, Walkable, FullyBlocked, FullyBlocked]
        ));
        assert!(is_tunnel_centre(
            true,
            [FullyBlocked, FullyBlocked, Walkable, Walkable]
        ));
        assert!(!is_tunnel_centre(
            true,
            [Walkable, FullyBlocked, FullyBlocked, FullyBlocked]
        ));
        assert!(!is_tunnel_centre(
            false,
            [Walkable, Walkable, FullyBlocked, FullyBlocked]
        ));
        assert_eq!(side(false, true, false), PartiallyBlocked);
        assert_eq!(side(false, false, false), FullyBlocked);
        assert_eq!(side(true, false, false), Walkable);
        let (min, max) = cell_box([1, 2, 3], 0.1);
        assert!((min[1] - 2.45).abs() < 1e-9);
        assert!((max[1] - 2.55).abs() < 1e-9);
    }
}
