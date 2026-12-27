//! PopChams' pure state: fading totem-pop ghosts.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "pop_chams";
pub const SIDE_ALPHA: u8 = 25;
pub const LINE_ALPHA: u8 = 127;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopChamsSettings {
    pub only_one: bool,
    pub render_time: f64,
    pub y_modifier: f64,
    pub scale_modifier: f64,
    pub fade_out: bool,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
}

impl Default for PopChamsSettings {
    fn default() -> Self {
        Self {
            only_one: false,
            render_time: 1.0,
            y_modifier: 0.75,
            scale_modifier: -0.25,
            fade_out: true,
            shape_mode: ShapeMode::Both,
            side_color: 0xFFFFFF,
            line_color: 0xFFFFFF,
        }
    }
}

impl PopChamsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            only_one: settings.toggle("only-one").unwrap_or(defaults.only_one),
            render_time: settings.number("render-time").unwrap_or(defaults.render_time),
            y_modifier: settings.number("y-modifier").unwrap_or(defaults.y_modifier),
            scale_modifier: settings
                .number("scale-modifier")
                .unwrap_or(defaults.scale_modifier),
            fade_out: settings.toggle("fade-out").unwrap_or(defaults.fade_out),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
        }
    }

    /// The side/line colours of a ghost at `age` seconds, fading if asked.
    pub fn ghost_colors(&self, age: f64) -> (u32, u32) {
        let fade = if self.fade_out && self.render_time > 0.0 {
            (1.0 - age / self.render_time).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let scale = |alpha: u8| (alpha as f64 * fade).round().clamp(0.0, 255.0) as u8;
        (
            argb(self.side_color, scale(SIDE_ALPHA)),
            argb(self.line_color, scale(LINE_ALPHA)),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub uuid: u128,
    pub position: [f64; 3],
    pub age: f64,
    pub scale: f64,
}

#[derive(Clone, Debug, Default)]
pub struct PopChamsState {
    ghosts: Vec<Ghost>,
}

impl PopChamsState {
    pub fn clear(&mut self) {
        self.ghosts.clear();
    }

    pub fn ghosts(&self) -> &[Ghost] {
        &self.ghosts
    }

    pub fn pop(&mut self, uuid: u128, position: [f64; 3], settings: &PopChamsSettings) {
        if settings.only_one {
            self.ghosts.retain(|ghost| ghost.uuid != uuid);
        }
        self.ghosts.push(Ghost {
            uuid,
            position,
            age: 0.0,
            scale: 1.0,
        });
    }

    /// Advances every ghost by `dt` seconds, removing expired ones.
    pub fn tick(&mut self, dt: f64, settings: &PopChamsSettings) {
        for ghost in &mut self.ghosts {
            ghost.age += dt;
            ghost.position[1] += settings.y_modifier * dt;
            ghost.scale += settings.scale_modifier * dt;
        }
        self.ghosts.retain(|ghost| ghost.age <= settings.render_time);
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
            PopChamsSettings::from_settings(settings),
            PopChamsSettings::default()
        );
        assert_eq!(
            PopChamsSettings::default().ghost_colors(0.0),
            (0x19FFFFFF, 0x7FFFFFFF)
        );
    }

    #[test]
    fn ghosts_move_fade_and_expire() {
        let settings = PopChamsSettings::default();
        let mut state = PopChamsState::default();
        state.pop(7, [0.0, 10.0, 0.0], &settings);
        state.tick(0.5, &settings);
        let ghost = &state.ghosts()[0];
        assert!((ghost.position[1] - 10.375).abs() < 1e-9);
        assert!((ghost.scale - 0.875).abs() < 1e-9);
        let (side, line) = settings.ghost_colors(0.5);
        assert_eq!(side, argb(0xFFFFFF, 13));
        assert_eq!(line, argb(0xFFFFFF, 64));
        state.tick(0.6, &settings);
        assert!(state.ghosts().is_empty());
    }

    #[test]
    fn only_one_replaces_the_same_player() {
        let settings = PopChamsSettings {
            only_one: true,
            ..PopChamsSettings::default()
        };
        let mut state = PopChamsState::default();
        state.pop(1, [0.0; 3], &settings);
        state.pop(1, [1.0; 3], &settings);
        state.pop(2, [2.0; 3], &settings);
        assert_eq!(state.ghosts().len(), 2);
        assert_eq!(state.ghosts()[0].position, [1.0; 3]);
    }
}
