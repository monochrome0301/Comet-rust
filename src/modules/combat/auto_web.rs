//! AutoWeb's pure decision: where to place cobwebs on a predicted target position.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "auto_web";
pub const COBWEB_ID: &str = "minecraft:cobweb";
pub const PRIORITIES: [&str; 2] = ["closest", "lowest_health"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoWebSettings {
    pub place_range: f64,
    pub target_range: f64,
    pub priority: usize,
    pub predict_movement: bool,
    pub ticks_to_predict: f64,
    pub doubles: bool,
    pub rotate: bool,
}

impl Default for AutoWebSettings {
    fn default() -> Self {
        Self {
            place_range: 4.0,
            target_range: 10.0,
            priority: 0,
            predict_movement: true,
            ticks_to_predict: 10.0,
            doubles: false,
            rotate: true,
        }
    }
}

impl AutoWebSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            place_range: settings.number("place-range").unwrap_or(d.place_range),
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            priority: settings.choice("target-priority").unwrap_or(d.priority),
            predict_movement: settings.toggle("predict-movement").unwrap_or(d.predict_movement),
            ticks_to_predict: settings.number("ticks-to-predict").unwrap_or(d.ticks_to_predict),
            doubles: settings.toggle("doubles").unwrap_or(d.doubles),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// Predicted target position and the cobweb cells to fill (feet, optionally head).
pub fn web_targets(
    settings: &AutoWebSettings,
    target_pos: [f64; 3],
    target_velocity: [f64; 3],
    player_pos: [f64; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut pos = target_pos;
    if settings.predict_movement {
        pos = [
            pos[0] + target_velocity[0] * settings.ticks_to_predict,
            pos[1] + target_velocity[1] * settings.ticks_to_predict,
            pos[2] + target_velocity[2] * settings.ticks_to_predict,
        ];
    }
    let base = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let center = [base[0] as f64 + 0.5, base[1] as f64 + 0.5, base[2] as f64 + 0.5];
    if dist(player_pos, center) > settings.place_range {
        return Vec::new();
    }
    let mut out = Vec::new();
    if block_at(base).is_some_and(|id| place::is_air(&id)) {
        out.push(base);
    }
    if settings.doubles {
        let above = [base[0], base[1] + 1, base[2]];
        if block_at(above).is_some_and(|id| place::is_air(&id)) {
            out.push(above);
        }
    }
    out
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoWebSettings::from_settings(settings),
            AutoWebSettings::default()
        );
    }

    #[test]
    fn predicts_the_target_and_adds_head_when_doubled() {
        let settings = AutoWebSettings {
            doubles: true,
            predict_movement: false,
            ..AutoWebSettings::default()
        };
        let targets = web_targets(
            &settings,
            [2.0, 64.0, 2.0],
            [0.0; 3],
            [0.5, 64.0, 0.5],
            |_| Some("minecraft:air".into()),
        );
        assert_eq!(targets, vec![[2, 64, 2], [2, 65, 2]]);
    }

    #[test]
    fn prediction_moves_the_web_forward() {
        let settings = AutoWebSettings {
            predict_movement: false,
            ..AutoWebSettings::default()
        };
        let still = web_targets(&settings, [1.0, 64.0, 1.0], [0.0; 3], [0.0, 64.0, 0.0], |_| {
            Some("minecraft:air".into())
        });
        assert_eq!(still, vec![[1, 64, 1]]);
        let moving = AutoWebSettings {
            predict_movement: true,
            ticks_to_predict: 2.0,
            ..settings
        };
        let predicted = web_targets(
            &moving,
            [1.0, 64.0, 1.0],
            [0.5, 0.0, 0.0],
            [0.0, 64.0, 0.0],
            |_| Some("minecraft:air".into()),
        );
        assert_eq!(predicted, vec![[2, 64, 1]]);
    }

    #[test]
    fn rejects_targets_out_of_place_range() {
        let settings = AutoWebSettings::default();
        assert!(
            web_targets(&settings, [20.0, 64.0, 20.0], [0.0; 3], [0.0, 64.0, 0.0], |_| {
                Some("minecraft:air".into())
            })
            .is_empty()
        );
    }
}
