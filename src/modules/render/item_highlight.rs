//! ItemHighlight's pure state: the ARGB fill it puts behind item icons.

use crate::core::settings::Settings;
use crate::modules::render::shape::argb;

pub const MODULE: &str = "item_highlight";
/// Meteor's default highlight alpha.
pub const FILL_ALPHA: u8 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemHighlightSettings {
    pub color: u32,
}

impl Default for ItemHighlightSettings {
    fn default() -> Self {
        Self { color: 0xE119FF }
    }
}

impl ItemHighlightSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            color: settings.color("color").unwrap_or(defaults.color),
        }
    }

    pub fn fill(&self) -> u32 {
        argb(self.color, FILL_ALPHA)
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
            ItemHighlightSettings::from_settings(settings),
            ItemHighlightSettings::default()
        );
        assert_eq!(ItemHighlightSettings::default().fill(), 0x32E119FF);
    }
}
