//! Trajectories' pure state: the projectile path simulation and colours.
//!
//! Meteor's item list setting has no setting type here, so the hook applies
//! the same simulation to the vanilla projectile items it fires.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "trajectories";
pub const SIDE_ALPHA: u8 = 35;
pub const LINE_ALPHA: u8 = 255;
pub const POSITION_SIDE_ALPHA: u8 = 35;
pub const POSITION_LINE_ALPHA: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrajectoriesSettings {
    pub other_players: bool,
    pub fired_projectiles: bool,
    pub ignore_wither_skulls: bool,
    pub accurate: bool,
    pub simulation_steps: u32,
    pub ignore_first_ticks: u32,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
    pub render_position_boxes: bool,
    pub position_box_size: f64,
    pub position_side_color: u32,
    pub position_line_color: u32,
}

impl Default for TrajectoriesSettings {
    fn default() -> Self {
        Self {
            other_players: true,
            fired_projectiles: false,
            ignore_wither_skulls: false,
            accurate: false,
            simulation_steps: 500,
            ignore_first_ticks: 3,
            shape_mode: ShapeMode::Both,
            side_color: 0xFF9600,
            line_color: 0xFF9600,
            render_position_boxes: false,
            position_box_size: 0.02,
            position_side_color: 0xFF9600,
            position_line_color: 0xFF9600,
        }
    }
}

impl TrajectoriesSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            other_players: settings
                .toggle("other-players")
                .unwrap_or(defaults.other_players),
            fired_projectiles: settings
                .toggle("fired-projectiles")
                .unwrap_or(defaults.fired_projectiles),
            ignore_wither_skulls: settings
                .toggle("ignore-wither-skulls")
                .unwrap_or(defaults.ignore_wither_skulls),
            accurate: settings.toggle("accurate").unwrap_or(defaults.accurate),
            simulation_steps: settings
                .number("simulation-steps")
                .unwrap_or(defaults.simulation_steps.into()) as u32,
            ignore_first_ticks: settings
                .number("ignore-rendering-first-ticks")
                .unwrap_or(defaults.ignore_first_ticks.into()) as u32,
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
            render_position_boxes: settings
                .toggle("render-position-boxes")
                .unwrap_or(defaults.render_position_boxes),
            position_box_size: settings
                .number("position-box-size")
                .unwrap_or(defaults.position_box_size),
            position_side_color: settings
                .color("position-side-color")
                .unwrap_or(defaults.position_side_color),
            position_line_color: settings
                .color("position-line-color")
                .unwrap_or(defaults.position_line_color),
        }
    }

    pub fn side_argb(&self) -> u32 {
        argb(self.side_color, SIDE_ALPHA)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, LINE_ALPHA)
    }

    pub fn position_side_argb(&self) -> u32 {
        argb(self.position_side_color, POSITION_SIDE_ALPHA)
    }

    pub fn position_line_argb(&self) -> u32 {
        argb(self.position_line_color, POSITION_LINE_ALPHA)
    }

    /// The points drawn, skipping the first `ignore_first_ticks` simulated positions.
    pub fn render_points<'a>(&self, points: &'a [[f64; 3]]) -> &'a [[f64; 3]] {
        let skip = (self.ignore_first_ticks as usize).min(points.len());
        &points[skip..]
    }

    /// A position box's half extent.
    pub fn position_half_size(&self) -> f64 {
        self.position_box_size.abs() / 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub gravity: f64,
    pub drag: f64,
}

impl Projectile {
    pub fn arrow() -> Self {
        Self {
            gravity: 0.05,
            drag: 0.99,
        }
    }

    pub fn throwable() -> Self {
        Self {
            gravity: 0.03,
            drag: 0.99,
        }
    }

    /// Steps `pos`/`velocity` one tick.
    pub fn step(&self, pos: &mut [f64; 3], velocity: &mut [f64; 3]) {
        pos[0] += velocity[0];
        pos[1] += velocity[1];
        pos[2] += velocity[2];
        velocity[0] *= self.drag;
        velocity[1] = velocity[1] * self.drag - self.gravity;
        velocity[2] *= self.drag;
    }
}

/// Simulates `steps` ticks of flight from `start` and `velocity`.
pub fn simulate(
    start: [f64; 3],
    velocity: [f64; 3],
    projectile: Projectile,
    steps: u32,
) -> Vec<[f64; 3]> {
    let mut pos = start;
    let mut vel = velocity;
    let mut points = Vec::with_capacity(steps.min(4096) as usize);
    for _ in 0..steps {
        projectile.step(&mut pos, &mut vel);
        points.push(pos);
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            TrajectoriesSettings::from_settings(settings),
            TrajectoriesSettings::default()
        );
        let settings = TrajectoriesSettings::default();
        assert_eq!(settings.side_argb(), 0x23FF9600);
        assert_eq!(settings.line_argb(), 0xFFFF9600);
        assert_eq!(settings.position_half_size(), 0.01);
    }

    #[test]
    fn simulation_follows_gravity_and_skips_initial_ticks() {
        let points = simulate(
            [0.0, 64.0, 0.0],
            [0.0, 0.5, 1.0],
            Projectile::arrow(),
            40,
        );
        assert_eq!(points.len(), 40);
        assert!((points[0][2] - 1.0).abs() < 1e-9);
        assert!(points[1][2] - points[0][2] < points[0][2]);
        assert!(points[0][1] > 64.0);
        assert!(points[39][1] < points[0][1]);
        let settings = TrajectoriesSettings {
            ignore_first_ticks: 2,
            ..TrajectoriesSettings::default()
        };
        assert_eq!(settings.render_points(&points), &points[2..]);
        let settings = TrajectoriesSettings {
            ignore_first_ticks: 99,
            ..TrajectoriesSettings::default()
        };
        assert!(settings.render_points(&points).is_empty());
    }
}
