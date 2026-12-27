//! Chams' pure state: which entity groups get chams and in what colour/scale.

use crate::core::settings::Settings;
use crate::modules::render::shape::argb;

pub const MODULE: &str = "chams";
pub const SHADERS: [&str; 2] = ["image", "none"];
pub const GENERAL_ALPHA: u8 = 150;
pub const PLAYERS_ALPHA: u8 = 150;
pub const CRYSTALS_ALPHA: u8 = 255;
pub const HAND_ALPHA: u8 = 150;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChamsSettings {
    pub shader: usize,
    pub color: u32,
    pub ignore_self: bool,
    pub players: bool,
    pub players_ignore_self: bool,
    pub players_texture: bool,
    pub players_color: u32,
    pub players_scale: f64,
    pub crystals: bool,
    pub crystals_scale: f64,
    pub crystals_bounce: f64,
    pub crystals_rotation_speed: f64,
    pub crystals_texture: bool,
    pub crystals_color: u32,
    pub hand: bool,
    pub hand_texture: bool,
    pub hand_color: u32,
}

impl Default for ChamsSettings {
    fn default() -> Self {
        Self {
            shader: 0,
            color: 0xFFFFFF,
            ignore_self: true,
            players: false,
            players_ignore_self: false,
            players_texture: false,
            players_color: 0xC687FE,
            players_scale: 1.0,
            crystals: false,
            crystals_scale: 0.6,
            crystals_bounce: 0.6,
            crystals_rotation_speed: 0.3,
            crystals_texture: true,
            crystals_color: 0xC687FE,
            hand: false,
            hand_texture: false,
            hand_color: 0xC687FE,
        }
    }
}

impl ChamsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            shader: settings.choice("shader").unwrap_or(defaults.shader),
            color: settings.color("color").unwrap_or(defaults.color),
            ignore_self: settings.toggle("ignore-self").unwrap_or(defaults.ignore_self),
            players: settings.toggle("players").unwrap_or(defaults.players),
            players_ignore_self: settings
                .toggle("players-ignore-self")
                .unwrap_or(defaults.players_ignore_self),
            players_texture: settings
                .toggle("players-texture")
                .unwrap_or(defaults.players_texture),
            players_color: settings
                .color("players-color")
                .unwrap_or(defaults.players_color),
            players_scale: settings
                .number("players-scale")
                .unwrap_or(defaults.players_scale),
            crystals: settings.toggle("crystals").unwrap_or(defaults.crystals),
            crystals_scale: settings
                .number("crystals-scale")
                .unwrap_or(defaults.crystals_scale),
            crystals_bounce: settings
                .number("crystals-bounce")
                .unwrap_or(defaults.crystals_bounce),
            crystals_rotation_speed: settings
                .number("crystals-rotation-speed")
                .unwrap_or(defaults.crystals_rotation_speed),
            crystals_texture: settings
                .toggle("crystals-texture")
                .unwrap_or(defaults.crystals_texture),
            crystals_color: settings
                .color("crystals-color")
                .unwrap_or(defaults.crystals_color),
            hand: settings.toggle("hand").unwrap_or(defaults.hand),
            hand_texture: settings
                .toggle("hand-texture")
                .unwrap_or(defaults.hand_texture),
            hand_color: settings.color("hand-color").unwrap_or(defaults.hand_color),
        }
    }

    pub fn general_argb(&self) -> u32 {
        argb(self.color, GENERAL_ALPHA)
    }

    pub fn players_argb(&self) -> u32 {
        argb(self.players_color, PLAYERS_ALPHA)
    }

    pub fn crystals_argb(&self) -> u32 {
        argb(self.crystals_color, CRYSTALS_ALPHA)
    }

    pub fn hand_argb(&self) -> u32 {
        argb(self.hand_color, HAND_ALPHA)
    }

    /// Whether the local player entity is left alone by the general chams.
    pub fn skips_self(&self) -> bool {
        self.ignore_self
    }

    /// Crystal wobble magnitude at `time_seconds`, per Meteor's bounce setting.
    pub fn crystal_bounce(&self, time_seconds: f64) -> f64 {
        self.crystals_bounce * (time_seconds * self.crystals_rotation_speed).sin()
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
            ChamsSettings::from_settings(settings),
            ChamsSettings::default()
        );
    }

    #[test]
    fn colours_and_scale_follow_settings() {
        let settings = ChamsSettings::default();
        assert!(settings.skips_self());
        assert_eq!(settings.general_argb(), 0x96FFFFFF);
        assert_eq!(settings.crystals_argb(), 0xFFC687FE);
        assert_eq!(settings.hand_argb(), 0x96C687FE);
        assert_eq!(settings.crystal_bounce(0.0), 0.0);
        let peak = 0.5 * std::f64::consts::PI / settings.crystals_rotation_speed;
        assert!((settings.crystal_bounce(peak) - 0.6).abs() < 1e-9);
    }
}
