//! Tracers' pure state: which entities get tracers, where they point and their colours.

use crate::core::settings::Settings;
use crate::modules::render::esp::{distance_color, EspClass};
use crate::modules::render::shape::argb;

pub const MODULE: &str = "tracers";
pub const ENTITY_MODES: [&str; 3] = ["players", "monsters", "all"];
pub const STYLES: [&str; 2] = ["lines", "offscreen"];
pub const TARGETS: [&str; 3] = ["head", "body", "feet"];
pub const COLOR_ALPHA: u8 = 127;
pub const FRIEND_COLOR: u32 = 0x55FF55;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TracersSettings {
    pub entities: usize,
    pub ignore_self: bool,
    pub ignore_friends: bool,
    pub show_invisible: bool,
    pub style: usize,
    pub target: usize,
    pub stem: bool,
    pub max_distance: u32,
    pub distance_offscreen: u32,
    pub size_offscreen: u32,
    pub blink_offscreen: bool,
    pub blink_offscreen_speed: f64,
    pub distance_colors: bool,
    pub friend_override: bool,
    pub players_color: u32,
    pub animals_color: u32,
    pub water_animals_color: u32,
    pub monsters_color: u32,
    pub ambient_color: u32,
    pub misc_color: u32,
}

impl Default for TracersSettings {
    fn default() -> Self {
        Self {
            entities: 0,
            ignore_self: false,
            ignore_friends: false,
            show_invisible: true,
            style: 0,
            target: 1,
            stem: true,
            max_distance: 256,
            distance_offscreen: 200,
            size_offscreen: 10,
            blink_offscreen: true,
            blink_offscreen_speed: 4.0,
            distance_colors: false,
            friend_override: true,
            players_color: 0xCDCDCD,
            animals_color: 0x91FF91,
            water_animals_color: 0x9191FF,
            monsters_color: 0xFF9191,
            ambient_color: 0x4B4B4B,
            misc_color: 0x919191,
        }
    }
}

impl TracersSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            entities: settings.choice("entities").unwrap_or(defaults.entities),
            ignore_self: settings.toggle("ignore-self").unwrap_or(defaults.ignore_self),
            ignore_friends: settings
                .toggle("ignore-friends")
                .unwrap_or(defaults.ignore_friends),
            show_invisible: settings
                .toggle("show-invisible")
                .unwrap_or(defaults.show_invisible),
            style: settings.choice("style").unwrap_or(defaults.style),
            target: settings.choice("target").unwrap_or(defaults.target),
            stem: settings.toggle("stem").unwrap_or(defaults.stem),
            max_distance: settings
                .number("max-distance")
                .unwrap_or(defaults.max_distance.into()) as u32,
            distance_offscreen: settings
                .number("distance-offscreen")
                .unwrap_or(defaults.distance_offscreen.into()) as u32,
            size_offscreen: settings
                .number("size-offscreen")
                .unwrap_or(defaults.size_offscreen.into()) as u32,
            blink_offscreen: settings
                .toggle("blink-offscreen")
                .unwrap_or(defaults.blink_offscreen),
            blink_offscreen_speed: settings
                .number("blink-offscreen-speed")
                .unwrap_or(defaults.blink_offscreen_speed),
            distance_colors: settings
                .toggle("distance-colors")
                .unwrap_or(defaults.distance_colors),
            friend_override: settings
                .toggle("show-friend-colors")
                .unwrap_or(defaults.friend_override),
            players_color: settings
                .color("players-colors")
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
        }
    }

    pub fn includes(&self, class: EspClass) -> bool {
        match self.entities {
            0 => class == EspClass::Player,
            1 => matches!(class, EspClass::Player | EspClass::Monster),
            _ => true,
        }
    }

    pub fn skips(&self, class: EspClass, is_self: bool, is_friend: bool) -> bool {
        !self.includes(class) || (is_self && self.ignore_self) || (is_friend && self.ignore_friends)
    }

    pub fn visible(&self, distance: f64, invisible: bool) -> bool {
        distance <= self.max_distance as f64 && (self.show_invisible || !invisible)
    }

    pub fn color(&self, class: EspClass, is_friend: bool, distance: f64) -> u32 {
        if is_friend && self.friend_override {
            return argb(FRIEND_COLOR, COLOR_ALPHA);
        }
        let rgb = if self.distance_colors {
            distance_color(distance)
        } else {
            match class {
                EspClass::Player => self.players_color,
                EspClass::Animal => self.animals_color,
                EspClass::WaterAnimal => self.water_animals_color,
                EspClass::Monster => self.monsters_color,
                EspClass::Ambient => self.ambient_color,
                EspClass::Misc => self.misc_color,
                EspClass::NonLiving => self.misc_color,
            }
        };
        argb(rgb, COLOR_ALPHA)
    }

    /// The point of the entity box the tracer aims at.
    pub fn target_point(
        &self,
        min: [f64; 3],
        max: [f64; 3],
        eye_height: f64,
    ) -> [f64; 3] {
        let cx = (min[0] + max[0]) / 2.0;
        let cz = (min[2] + max[2]) / 2.0;
        match self.target {
            0 => [cx, min[1] + eye_height, cz],
            2 => [cx, min[1], cz],
            _ => [cx, (min[1] + max[1]) / 2.0, cz],
        }
    }

    /// Whether offscreen tracers are lit at `seconds` since start.
    pub fn offscreen_blink(&self, seconds: f64) -> bool {
        if !self.blink_offscreen || self.blink_offscreen_speed <= 0.0 {
            return true;
        }
        (seconds * self.blink_offscreen_speed).floor() as i64 % 2 == 0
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
            TracersSettings::from_settings(settings),
            TracersSettings::default()
        );
        assert_eq!(
            TracersSettings::default().color(EspClass::Player, false, 10.0),
            0x7FCDCDCD
        );
    }

    #[test]
    fn targets_offscreen_and_filters_work() {
        let settings = TracersSettings::default();
        assert_eq!(
            settings.target_point([0.0, 0.0, 0.0], [2.0, 3.0, 2.0], 2.6),
            [1.0, 1.5, 1.0]
        );
        let head = TracersSettings {
            target: 0,
            ..settings
        };
        assert_eq!(
            head.target_point([0.0, 0.0, 0.0], [2.0, 3.0, 2.0], 2.6),
            [1.0, 2.6, 1.0]
        );
        assert!(settings.visible(256.0, true));
        assert!(!settings.visible(257.0, false));
        let hidden = TracersSettings {
            show_invisible: false,
            ..settings
        };
        assert!(!hidden.visible(10.0, true));
        assert!(settings.skips(EspClass::Monster, false, false));
        assert!(!settings.skips(EspClass::Player, false, false));
        assert_eq!(settings.color(EspClass::Player, true, 10.0), 0x7F55FF55);
        assert!(settings.offscreen_blink(0.0));
        assert!(!settings.offscreen_blink(0.3));
        assert!(settings.stem);
    }
}
