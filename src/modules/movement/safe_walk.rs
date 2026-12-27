//! SafeWalk's pure settings and edge box math.

use crate::core::settings::Settings;

pub const MODULE: &str = "safe_walk";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafeWalkSettings {
    pub min_fall_distance: i32,
    pub sneak: bool,
    pub safe_sneak: bool,
    pub sneak_on_sprint: bool,
    pub edge_distance: f64,
    pub render: bool,
    pub render_player_box: bool,
}

impl Default for SafeWalkSettings {
    fn default() -> Self {
        Self {
            min_fall_distance: 1,
            sneak: false,
            safe_sneak: true,
            sneak_on_sprint: true,
            edge_distance: 0.3,
            render: false,
            render_player_box: false,
        }
    }
}

impl SafeWalkSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            min_fall_distance: settings
                .number("minimum-fall-distance")
                .unwrap_or(d.min_fall_distance as f64) as i32,
            sneak: settings.toggle("sneak").unwrap_or(d.sneak),
            safe_sneak: settings.toggle("safe-sneak").unwrap_or(d.safe_sneak),
            sneak_on_sprint: settings
                .toggle("sneak-on-sprint")
                .unwrap_or(d.sneak_on_sprint),
            edge_distance: settings.number("edge-distance").unwrap_or(d.edge_distance),
            render: settings.toggle("render").unwrap_or(d.render),
            render_player_box: settings
                .toggle("render-player-box")
                .unwrap_or(d.render_player_box),
        }
    }
}

/// The player box expanded down by the step height and shrunk horizontally by edge distance.
pub fn adjusted_player_box(
    player_box: [[f64; 3]; 2],
    max_up_step: f64,
    edge_distance: f64,
) -> [f64; 6] {
    let edge = edge_distance.clamp(0.0, 0.5);
    [
        player_box[0][0] + edge,
        player_box[0][1] - max_up_step,
        player_box[0][2] + edge,
        player_box[1][0] - edge,
        player_box[1][1],
        player_box[1][2] - edge,
    ]
}

/// Whether the fall distance check allows SafeWalk to act.
pub fn fall_distance_allows(
    settings: &SafeWalkSettings,
    player_block_y: i32,
    surface: Option<i32>,
    raycast_hit_y: Option<i32>,
) -> bool {
    if settings.min_fall_distance <= 1 {
        return true;
    }
    match surface {
        Some(surface) if player_block_y >= surface => {
            player_block_y - surface >= settings.min_fall_distance
        }
        _ => match raycast_hit_y {
            Some(hit) => player_block_y - (hit + 1) >= settings.min_fall_distance,
            None => true,
        },
    }
}

/// Whether SafeWalk should force sneak this tick.
pub fn should_force_sneak(
    settings: &SafeWalkSettings,
    already_sneaking: bool,
    sprinting: bool,
    close_to_edge: bool,
) -> bool {
    if already_sneaking {
        return true;
    }
    if settings.sneak {
        let sprinting_skips = sprinting && !settings.sneak_on_sprint;
        (close_to_edge && !sprinting_skips) || settings.safe_sneak
    } else {
        true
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
            SafeWalkSettings::from_settings(settings),
            SafeWalkSettings::default()
        );
    }

    #[test]
    fn box_expands_down_and_shrinks() {
        let b = adjusted_player_box(
            [[-0.3, 64.0, -0.3], [0.3, 65.8, 0.3]],
            0.6,
            0.3,
        );
        assert!((b[0] - 0.0).abs() < 1e-9);
        assert!((b[1] - 63.4).abs() < 1e-9);
        assert!((b[3] - 0.0).abs() < 1e-9);
    }

    #[test]
    fn fall_distance_threshold() {
        let mut settings = SafeWalkSettings::default();
        assert!(fall_distance_allows(&settings, 64, Some(60), None));
        settings.min_fall_distance = 5;
        assert!(!fall_distance_allows(&settings, 64, Some(60), None));
        assert!(fall_distance_allows(&settings, 64, Some(59), None));
        assert!(!fall_distance_allows(&settings, 64, None, Some(59)));
        assert!(fall_distance_allows(&settings, 64, None, Some(58)));
        assert!(!fall_distance_allows(&settings, 64, None, Some(60)));
    }

    #[test]
    fn sneak_modes_force_sneak() {
        let settings = SafeWalkSettings::default();
        assert!(should_force_sneak(&settings, false, false, false));
        let sneak = SafeWalkSettings {
            sneak: true,
            safe_sneak: false,
            sneak_on_sprint: false,
            ..SafeWalkSettings::default()
        };
        assert!(should_force_sneak(&sneak, false, false, true));
        assert!(!should_force_sneak(&sneak, false, true, true));
    }
}
