//! ESP's pure state: entity classes, colour modes and distance fading.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "esp";
pub const MODES: [&str; 4] = ["box", "wireframe", "shader", "glow"];
pub const ENTITY_MODES: [&str; 3] = ["players", "monsters", "all"];
pub const COLOR_MODES: [&str; 3] = ["entity_type", "distance", "health"];
pub const FRIEND_COLOR: u32 = 0x55FF55;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EspClass {
    Player,
    Animal,
    WaterAnimal,
    Monster,
    Ambient,
    Misc,
    NonLiving,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EspSettings {
    pub mode: usize,
    pub highlight_target: bool,
    pub target_hitbox: bool,
    pub outline_width: f64,
    pub glow_multiplier: f64,
    pub ignore_self: bool,
    pub shape_mode: ShapeMode,
    pub fill_opacity: f64,
    pub fade_distance: f64,
    pub entities: usize,
    pub color_mode: usize,
    pub friend_override: bool,
    pub non_living_color: u32,
    pub players_color: u32,
    pub animals_color: u32,
    pub water_animals_color: u32,
    pub monsters_color: u32,
    pub ambient_color: u32,
    pub misc_color: u32,
    pub target_color: u32,
    pub target_hitbox_color: u32,
}

impl Default for EspSettings {
    fn default() -> Self {
        Self {
            mode: 2,
            highlight_target: false,
            target_hitbox: true,
            outline_width: 2.0,
            glow_multiplier: 3.5,
            ignore_self: true,
            shape_mode: ShapeMode::Both,
            fill_opacity: 0.3,
            fade_distance: 3.0,
            entities: 0,
            color_mode: 0,
            friend_override: true,
            non_living_color: 0x191919,
            players_color: 0xFFFFFF,
            animals_color: 0x19FF19,
            water_animals_color: 0x1919FF,
            monsters_color: 0xFF1919,
            ambient_color: 0x191919,
            misc_color: 0xAFAFAF,
            target_color: 0xC8C8C8,
            target_hitbox_color: 0x64C8C8,
        }
    }
}

impl EspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(defaults.mode),
            highlight_target: settings
                .toggle("highlight-target")
                .unwrap_or(defaults.highlight_target),
            target_hitbox: settings
                .toggle("target-hitbox")
                .unwrap_or(defaults.target_hitbox),
            outline_width: settings
                .number("outline-width")
                .unwrap_or(defaults.outline_width),
            glow_multiplier: settings
                .number("glow-multiplier")
                .unwrap_or(defaults.glow_multiplier),
            ignore_self: settings.toggle("ignore-self").unwrap_or(defaults.ignore_self),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            fill_opacity: settings
                .number("fill-opacity")
                .unwrap_or(defaults.fill_opacity),
            fade_distance: settings
                .number("fade-distance")
                .unwrap_or(defaults.fade_distance),
            entities: settings.choice("entities").unwrap_or(defaults.entities),
            color_mode: settings.choice("color-mode").unwrap_or(defaults.color_mode),
            friend_override: settings
                .toggle("show-friend-colors")
                .unwrap_or(defaults.friend_override),
            non_living_color: settings
                .color("non-living-entity-color")
                .unwrap_or(defaults.non_living_color),
            players_color: settings
                .color("players-color")
                .unwrap_or(defaults.players_color),
            animals_color: settings
                .color("animals-color")
                .unwrap_or(defaults.animals_color),
            water_animals_color: settings
                .color("water-animals-color")
                .unwrap_or(defaults.water_animals_color),
            monsters_color: settings
                .color("monsters-color")
                .unwrap_or(defaults.monsters_color),
            ambient_color: settings
                .color("ambient-color")
                .unwrap_or(defaults.ambient_color),
            misc_color: settings.color("misc-color").unwrap_or(defaults.misc_color),
            target_color: settings
                .color("target-color")
                .unwrap_or(defaults.target_color),
            target_hitbox_color: settings
                .color("target-hitbox-color")
                .unwrap_or(defaults.target_hitbox_color),
        }
    }

    pub fn shader_or_glow(&self) -> bool {
        self.mode >= 2
    }

    pub fn box_or_wireframe(&self) -> bool {
        self.mode <= 1
    }

    pub fn fill_alpha(&self) -> u8 {
        (255.0 * self.fill_opacity.clamp(0.0, 1.0)) as u8
    }

    /// Whether the entity class is in the `entities` selection.
    pub fn includes(&self, class: EspClass) -> bool {
        match self.entities {
            0 => class == EspClass::Player,
            1 => matches!(class, EspClass::Player | EspClass::Monster),
            _ => true,
        }
    }

    pub fn should_skip(
        &self,
        class: EspClass,
        is_self: bool,
        is_first_person_camera: bool,
    ) -> bool {
        if !self.includes(class) {
            return true;
        }
        (is_self && self.ignore_self) || is_first_person_camera
    }

    /// The alpha multiplier for an entity at squared distance `distance_sq`.
    pub fn fade_alpha(&self, distance_sq: f64) -> f64 {
        let fade = self.fade_distance;
        let alpha = if distance_sq <= fade * fade && fade > 0.0 {
            distance_sq.sqrt() / fade
        } else {
            1.0
        };
        if alpha <= 0.075 { 0.0 } else { alpha }
    }

    /// The ARGB colour for an entity, before fade is applied.
    pub fn color(
        &self,
        class: EspClass,
        is_target: bool,
        distance: f64,
        health: Option<f32>,
        is_friend: bool,
    ) -> u32 {
        if is_target {
            return argb(self.target_color, 255);
        }
        let rgb = match self.color_mode {
            1 => distance_color(distance),
            2 => health_color(health),
            _ => self.class_color(class, is_friend),
        };
        argb(rgb, 255)
    }

    pub fn class_color(&self, class: EspClass, is_friend: bool) -> u32 {
        if class == EspClass::Player && is_friend && self.friend_override {
            return FRIEND_COLOR;
        }
        match class {
            EspClass::Player => self.players_color,
            EspClass::Animal => self.animals_color,
            EspClass::WaterAnimal => self.water_animals_color,
            EspClass::Monster => self.monsters_color,
            EspClass::Ambient => self.ambient_color,
            EspClass::Misc => self.misc_color,
            EspClass::NonLiving => self.non_living_color,
        }
    }

    /// Multiplies an ARGB colour's alpha by `factor`.
    pub fn with_alpha(color: u32, factor: f64) -> u32 {
        let alpha = ((color >> 24) & 0xFF) as f64;
        let next = (alpha * factor.clamp(0.0, 1.0)).round() as u32;
        (color & 0x00FFFFFF) | (next.min(255) << 24)
    }
}

/// Meteor's `EntityUtils.getColorFromDistance` over a 0..60 block scale:
/// red at 0, yellow at 30, green at 60 and beyond.
pub fn distance_color(distance: f64) -> u32 {
    let percent = distance / 60.0;
    if !(0.0..=1.0).contains(&percent) {
        return 0x00FF00;
    }
    let (r, g) = if percent < 0.5 {
        (255.0, 255.0 * percent / 0.5)
    } else {
        (255.0 - 255.0 * (percent - 0.5) / 0.5, 255.0)
    };
    ((r.round() as u32) << 16) | ((g.round() as u32) << 8)
}

/// Red at zero health to green at twenty, yellow-green in between.
pub fn health_color(health: Option<f32>) -> u32 {
    let Some(health) = health else {
        return 0x191919;
    };
    let fraction = (health / 20.0).clamp(0.0, 1.0);
    let r = (255.0 * (1.0 - fraction)).round() as u32;
    let g = (255.0 * fraction).round() as u32;
    (r << 16) | (g << 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            EspSettings::from_settings(settings),
            EspSettings::default()
        );
        assert_eq!(EspSettings::default().fill_alpha(), 76);
    }

    #[test]
    fn selection_and_colours_match_modes() {
        let settings = EspSettings::default();
        assert!(settings.includes(EspClass::Player));
        assert!(!settings.includes(EspClass::Monster));
        assert!(settings.should_skip(EspClass::Player, true, false));
        assert!(settings.should_skip(EspClass::Player, false, true));
        assert!(!settings.should_skip(EspClass::Player, false, false));
        assert_eq!(
            settings.color(EspClass::Player, false, 10.0, Some(20.0), false),
            0xFFFFFFFF
        );
        assert_eq!(
            settings.color(EspClass::Player, false, 10.0, Some(20.0), true),
            0xFF55FF55
        );
        assert_eq!(
            settings.color(EspClass::Monster, true, 10.0, Some(20.0), false),
            0xFFC8C8C8
        );
        assert_eq!(distance_color(0.0), 0xFF0000);
        assert_eq!(distance_color(30.0), 0xFFFF00);
        assert_eq!(distance_color(60.0), 0x00FF00);
        assert_eq!(distance_color(61.0), 0x00FF00);
        assert_eq!(health_color(Some(0.0)), 0xFF0000);
        assert_eq!(health_color(Some(20.0)), 0x00FF00);
        assert_eq!(EspSettings::with_alpha(0xFF000000, 0.5), 0x80000000);
    }
}
