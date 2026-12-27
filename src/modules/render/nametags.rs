//! Nametags' pure state: who gets a tag and what its lines say.

use crate::core::settings::Settings;
use crate::modules::render::shape::argb;

pub const MODULE: &str = "nametags";
pub const ENTITY_MODES: [&str; 3] = ["players", "players_items", "all"];
pub const DURABILITIES: [&str; 3] = ["none", "total", "percentage"];
pub const ENCHANT_POSITIONS: [&str; 2] = ["above", "on_top"];
pub const DISTANCE_MODES: [&str; 2] = ["gradient", "flat"];
pub const BACKGROUND_ALPHA: u8 = 75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NametagClass {
    Player,
    Item,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NametagsSettings {
    pub entities: usize,
    pub scale: f64,
    pub ignore_self: bool,
    pub ignore_friends: bool,
    pub ignore_bots: bool,
    pub culling: bool,
    pub culling_range: u32,
    pub culling_count: u32,
    pub health: bool,
    pub use_display_name: bool,
    pub gamemode: bool,
    pub distance: bool,
    pub ping: bool,
    pub items: bool,
    pub item_spacing: u32,
    pub ignore_empty_slots: bool,
    pub durability: usize,
    pub display_enchantments: bool,
    pub enchant_position: usize,
    pub enchant_name_length: u32,
    pub enchant_text_scale: f64,
    pub show_count: bool,
    pub background_color: u32,
    pub name_color: u32,
    pub ping_color: u32,
    pub gamemode_color: u32,
    pub distance_color_mode: usize,
    pub distance_color: u32,
}

impl Default for NametagsSettings {
    fn default() -> Self {
        Self {
            entities: 1,
            scale: 1.1,
            ignore_self: true,
            ignore_friends: false,
            ignore_bots: true,
            culling: false,
            culling_range: 20,
            culling_count: 50,
            health: true,
            use_display_name: false,
            gamemode: false,
            distance: false,
            ping: true,
            items: true,
            item_spacing: 2,
            ignore_empty_slots: true,
            durability: 0,
            display_enchantments: false,
            enchant_position: 0,
            enchant_name_length: 3,
            enchant_text_scale: 1.0,
            show_count: true,
            background_color: 0x000000,
            name_color: 0xFFFFFF,
            ping_color: 0x14AAAA,
            gamemode_color: 0xE8B923,
            distance_color_mode: 0,
            distance_color: 0x969696,
        }
    }
}

impl NametagsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            entities: settings.choice("entities").unwrap_or(defaults.entities),
            scale: settings.number("scale").unwrap_or(defaults.scale),
            ignore_self: settings.toggle("ignore-self").unwrap_or(defaults.ignore_self),
            ignore_friends: settings
                .toggle("ignore-friends")
                .unwrap_or(defaults.ignore_friends),
            ignore_bots: settings.toggle("ignore-bots").unwrap_or(defaults.ignore_bots),
            culling: settings.toggle("culling").unwrap_or(defaults.culling),
            culling_range: settings
                .number("culling-range")
                .unwrap_or(defaults.culling_range.into()) as u32,
            culling_count: settings
                .number("culling-count")
                .unwrap_or(defaults.culling_count.into()) as u32,
            health: settings.toggle("health").unwrap_or(defaults.health),
            use_display_name: settings
                .toggle("use-display-name")
                .unwrap_or(defaults.use_display_name),
            gamemode: settings.toggle("gamemode").unwrap_or(defaults.gamemode),
            distance: settings.toggle("distance").unwrap_or(defaults.distance),
            ping: settings.toggle("ping").unwrap_or(defaults.ping),
            items: settings.toggle("items").unwrap_or(defaults.items),
            item_spacing: settings
                .number("item-spacing")
                .unwrap_or(defaults.item_spacing.into()) as u32,
            ignore_empty_slots: settings
                .toggle("ignore-empty-slots")
                .unwrap_or(defaults.ignore_empty_slots),
            durability: settings
                .choice("durability")
                .unwrap_or(defaults.durability),
            display_enchantments: settings
                .toggle("display-enchantments")
                .unwrap_or(defaults.display_enchantments),
            enchant_position: settings
                .choice("enchantment-position")
                .unwrap_or(defaults.enchant_position),
            enchant_name_length: settings
                .number("enchant-name-length")
                .unwrap_or(defaults.enchant_name_length.into())
                as u32,
            enchant_text_scale: settings
                .number("enchant-text-scale")
                .unwrap_or(defaults.enchant_text_scale),
            show_count: settings.toggle("show-count").unwrap_or(defaults.show_count),
            background_color: settings
                .color("background-color")
                .unwrap_or(defaults.background_color),
            name_color: settings.color("name-color").unwrap_or(defaults.name_color),
            ping_color: settings.color("ping-color").unwrap_or(defaults.ping_color),
            gamemode_color: settings
                .color("gamemode-color")
                .unwrap_or(defaults.gamemode_color),
            distance_color_mode: settings
                .choice("distance-color-mode")
                .unwrap_or(defaults.distance_color_mode),
            distance_color: settings
                .color("distance-color")
                .unwrap_or(defaults.distance_color),
        }
    }

    /// Whether an entity of `class` gets a custom nametag.
    pub fn includes(&self, class: NametagClass) -> bool {
        matches!(
            (self.entities, class),
            (0, NametagClass::Player)
                | (1, NametagClass::Player | NametagClass::Item)
                | (2, _)
        )
    }

    pub fn skips(
        &self,
        class: NametagClass,
        is_self: bool,
        is_friend: bool,
        is_bot: bool,
    ) -> bool {
        if !self.includes(class) {
            return true;
        }
        if class == NametagClass::Item && !self.items {
            return true;
        }
        (is_self && self.ignore_self)
            || (is_friend && self.ignore_friends)
            || (is_bot && self.ignore_bots)
    }

    /// Whether the count of nearby players reaches the culling threshold.
    pub fn culled(&self, nearby_count: usize) -> bool {
        self.culling && nearby_count > self.culling_count as usize
    }

    pub fn background_argb(&self) -> u32 {
        argb(self.background_color, BACKGROUND_ALPHA)
    }

    pub fn name_argb(&self) -> u32 {
        argb(self.name_color, 255)
    }

    pub fn ping_argb(&self) -> u32 {
        argb(self.ping_color, 255)
    }

    pub fn gamemode_argb(&self) -> u32 {
        argb(self.gamemode_color, 255)
    }

    /// The distance suffix colour: flat or a gradient toward the name colour.
    pub fn distance_argb(&self, distance: f64, max_distance: f64) -> u32 {
        if self.distance_color_mode == 0 && max_distance > 0.0 {
            let t = (distance / max_distance).clamp(0.0, 1.0) as f32;
            let lerp = |shift: u32| {
                let from = ((self.distance_color >> shift) & 0xFF) as f32;
                let to = ((self.name_color >> shift) & 0xFF) as f32;
                (from + (to - from) * t).round() as u32
            };
            argb((lerp(16) << 16) | (lerp(8) << 8) | lerp(0), 255)
        } else {
            argb(self.distance_color, 255)
        }
    }

    /// The plain or display name, as the game resolves it.
    pub fn display_name(&self, plain: &str, display: Option<&str>) -> String {
        if self.use_display_name {
            display.unwrap_or(plain).to_owned()
        } else {
            plain.to_owned()
        }
    }

    /// The health text suffix, when health display is on and known.
    pub fn health_text(&self, health: Option<f32>) -> Option<String> {
        self.health
            .then_some(health)
            .flatten()
            .map(|health| format!("{health:.1}"))
    }

    /// The durability suffix according to the durability setting.
    pub fn durability_text(&self, remaining: u32, max: u32) -> Option<String> {
        match self.durability {
            1 => Some(remaining.to_string()),
            2 if max > 0 => Some(format!("{}%", (remaining as u64 * 100 / max as u64))),
            _ => None,
        }
    }

    pub fn item_spacing(&self) -> usize {
        self.item_spacing as usize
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
            NametagsSettings::from_settings(settings),
            NametagsSettings::default()
        );
        assert_eq!(
            NametagsSettings::default().background_argb(),
            0x4B000000
        );
    }

    #[test]
    fn filtering_text_and_colours_behave() {
        let settings = NametagsSettings::default();
        assert!(settings.includes(NametagClass::Player));
        assert!(settings.includes(NametagClass::Item));
        assert!(!settings.includes(NametagClass::Other));
        assert!(settings.skips(NametagClass::Player, true, false, false));
        assert!(settings.skips(NametagClass::Item, false, false, true));
        assert!(!settings.skips(NametagClass::Player, false, false, false));
        assert!(!settings.culled(10));
        let culling = NametagsSettings {
            culling: true,
            culling_count: 2,
            ..settings
        };
        assert!(culling.culled(3));
        assert_eq!(settings.display_name("Alex", Some("A")), "Alex");
        assert_eq!(settings.health_text(Some(13.5)).as_deref(), Some("13.5"));
        assert_eq!(settings.durability_text(25, 100), None);
        let percent = NametagsSettings {
            durability: 2,
            ..settings
        };
        assert_eq!(percent.durability_text(25, 100).as_deref(), Some("25%"));
        assert_eq!(
            settings.distance_argb(0.0, 100.0),
            argb(settings.distance_color, 255)
        );
        assert_eq!(
            settings.distance_argb(100.0, 100.0),
            argb(settings.name_color, 255)
        );
        assert_eq!(settings.scale, 1.1);
        assert_eq!(settings.ping_argb(), 0xFF14AAAA);
    }
}
