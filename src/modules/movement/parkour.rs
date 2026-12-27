//! Parkour's pure edge check.

use crate::core::settings::Settings;

pub const MODULE: &str = "parkour";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParkourSettings {
    pub edge_distance: f64,
}

impl Default for ParkourSettings {
    fn default() -> Self {
        Self {
            edge_distance: 0.001,
        }
    }
}

impl ParkourSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            edge_distance: settings
                .number("edge-distance")
                .unwrap_or(d.edge_distance),
        }
    }
}

/// The player box moved half a block down and shrunk horizontally by the edge distance.
pub fn adjusted_box(player_box: [[f64; 3]; 2], edge_distance: f64) -> [f64; 6] {
    let edge = edge_distance.max(0.0);
    [
        player_box[0][0] + edge,
        player_box[0][1] - 0.5,
        player_box[0][2] + edge,
        player_box[1][0] - edge,
        player_box[1][1] - 0.5,
        player_box[1][2] - edge,
    ]
}

/// Parkour jumps when the shrunken box over the edge has no collision.
pub fn should_jump(
    settings: &ParkourSettings,
    on_ground: bool,
    jump_held: bool,
    sneaking: bool,
    collision_under_adjusted_box: bool,
) -> bool {
    on_ground && !jump_held && !sneaking && !collision_under_adjusted_box
        && settings.edge_distance < 0.1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_at(pos: [f64; 3]) -> [[f64; 3]; 2] {
        [
            [pos[0] - 0.3, pos[1], pos[2] - 0.3],
            [pos[0] + 0.3, pos[1] + 1.8, pos[2] + 0.3],
        ]
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ParkourSettings::from_settings(settings),
            ParkourSettings::default()
        );
    }

    #[test]
    fn box_shrinks_and_drops() {
        let b = adjusted_box(box_at([0.0, 64.0, 0.0]), 0.1);
        assert!((b[0] + 0.2).abs() < 1e-9);
        assert!((b[3] - 0.2).abs() < 1e-9);
        assert!((b[1] - 63.5).abs() < 1e-9);
        assert!((b[4] - 65.3).abs() < 1e-9);
    }

    #[test]
    fn jumps_at_an_edge_only() {
        let settings = ParkourSettings::default();
        assert!(should_jump(&settings, true, false, false, false));
        assert!(!should_jump(&settings, true, true, false, false));
        assert!(!should_jump(&settings, true, false, true, false));
        assert!(!should_jump(&settings, true, false, false, true));
        assert!(!should_jump(&settings, false, false, false, false));
    }
}
