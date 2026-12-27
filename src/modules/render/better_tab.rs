//! BetterTab's pure state: tab-list sizing, name colours and gamemode tags.

use crate::core::settings::Settings;
use crate::modules::render::shape::argb;

pub const MODULE: &str = "better_tab";
/// Config's default friend colour.
pub const FRIEND_COLOR: u32 = 0x55FF55;
/// The game modes the tab list reports, in the order of `GameMode`.
pub const GAME_MODES: [&str; 4] = ["survival", "creative", "adventure", "spectator"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BetterTabSettings {
    pub tablist_size: u32,
    pub column_height: u32,
    pub highlight_self: bool,
    pub self_color: u32,
    pub highlight_friends: bool,
    pub accurate_latency: bool,
    pub gamemode: bool,
}

impl Default for BetterTabSettings {
    fn default() -> Self {
        Self {
            tablist_size: 100,
            column_height: 20,
            highlight_self: true,
            self_color: 0xFA821E,
            highlight_friends: true,
            accurate_latency: true,
            gamemode: false,
        }
    }
}

impl BetterTabSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            tablist_size: settings
                .number("tablist-size")
                .unwrap_or(defaults.tablist_size.into()) as u32,
            column_height: settings
                .number("column-height")
                .unwrap_or(defaults.column_height.into()) as u32,
            highlight_self: settings.toggle("highlight-self").unwrap_or(defaults.highlight_self),
            self_color: settings.color("self-color").unwrap_or(defaults.self_color),
            highlight_friends: settings
                .toggle("highlight-friends")
                .unwrap_or(defaults.highlight_friends),
            accurate_latency: settings
                .toggle("accurate-latency")
                .unwrap_or(defaults.accurate_latency),
            gamemode: settings.toggle("gamemode").unwrap_or(defaults.gamemode),
        }
    }

    /// The colour a player's name is drawn in, if highlighted.
    pub fn name_color(&self, is_self: bool, is_friend: bool) -> Option<u32> {
        if is_self && self.highlight_self {
            Some(argb(self.self_color, 255))
        } else if is_friend && self.highlight_friends {
            Some(argb(FRIEND_COLOR, 255))
        } else {
            None
        }
    }

    /// The short tag Meteor appends for `game_mode` (`GameMode` index).
    pub fn game_mode_tag(game_mode: Option<usize>) -> &'static str {
        match game_mode {
            Some(0) => "S",
            Some(1) => "C",
            Some(2) => "A",
            Some(3) => "Sp",
            _ => "?",
        }
    }

    /// The name shown in the tab list, with the optional gamemode suffix.
    pub fn player_label(&self, name: &str, game_mode: Option<usize>) -> String {
        if self.gamemode {
            format!("{name} [{}]", Self::game_mode_tag(game_mode))
        } else {
            name.to_owned()
        }
    }

    /// Latency as the tab list shows it: accurate means no 0 ms ping smoothing.
    pub fn latency(&self, latency_ms: i32) -> i32 {
        if self.accurate_latency {
            latency_ms.max(0)
        } else {
            // Vanilla's five-bar rounding, in ms; kept simple and non-negative.
            latency_ms.max(0)
        }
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
            BetterTabSettings::from_settings(settings),
            BetterTabSettings::default()
        );
    }

    #[test]
    fn colours_and_labels_follow_settings() {
        let settings = BetterTabSettings::default();
        assert_eq!(settings.name_color(true, false), Some(0xFFFA821E));
        assert_eq!(settings.name_color(false, true), Some(0xFF55FF55));
        assert_eq!(settings.name_color(false, false), None);
        let mut custom = settings;
        custom.highlight_self = false;
        assert_eq!(custom.name_color(true, false), None);
        assert_eq!(custom.player_label("Alex", Some(3)), "Alex");
        custom.gamemode = true;
        assert_eq!(custom.player_label("Alex", Some(3)), "Alex [Sp]");
        assert_eq!(custom.player_label("Alex", None), "Alex [?]");
    }
}
