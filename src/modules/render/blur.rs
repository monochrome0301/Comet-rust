//! Blur's pure state: the blur radius it hands the menu background hook.

use crate::core::settings::Settings;

pub const MODULE: &str = "blur";
pub const MIN_STRENGTH: f64 = 1.0;
pub const MAX_STRENGTH: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlurSettings {
    pub strength: u32,
    pub fade_time: u32,
    /// Screen groups: Meteor screens, inventories, chat, other.
    pub meteor: bool,
    pub inventories: bool,
    pub chat: bool,
    pub other: bool,
}

impl Default for BlurSettings {
    fn default() -> Self {
        Self {
            strength: 5,
            fade_time: 100,
            meteor: true,
            inventories: true,
            chat: false,
            other: true,
        }
    }
}

impl BlurSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            strength: settings.number("strength").unwrap_or(defaults.strength.into()) as u32,
            fade_time: settings.number("fade-time").unwrap_or(defaults.fade_time.into()) as u32,
            meteor: settings.toggle("meteor").unwrap_or(defaults.meteor),
            inventories: settings.toggle("inventories").unwrap_or(defaults.inventories),
            chat: settings.toggle("chat").unwrap_or(defaults.chat),
            other: settings.toggle("other").unwrap_or(defaults.other),
        }
    }

    /// The blur radius requested from the host; the host clamps it.
    pub fn radius(&self) -> f32 {
        self.strength.clamp(1, 20) as f32
    }

    /// Whether a screen named like `net.minecraft.client.gui.screens.ChatScreen`
    /// gets the blur.
    pub fn applies_to(&self, screen: &str) -> bool {
        let name = screen.to_ascii_lowercase();
        if name.contains("chat") {
            self.chat
        } else if name.contains("inventory") || name.contains("container") {
            self.inventories
        } else if name.contains("comet") || name.contains("mod") {
            self.meteor
        } else {
            self.other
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
            BlurSettings::from_settings(settings),
            BlurSettings::default()
        );
        assert_eq!(BlurSettings::default().radius(), 5.0);
    }

    #[test]
    fn screens_follow_the_group_toggles() {
        let settings = BlurSettings::default();
        assert!(settings.applies_to("net.minecraft.client.gui.screens.inventory.ContainerScreen"));
        assert!(!settings.applies_to("net.minecraft.client.gui.screens.ChatScreen"));
        let chat = BlurSettings {
            chat: true,
            ..settings
        };
        assert!(chat.applies_to("ChatScreen"));
    }
}
