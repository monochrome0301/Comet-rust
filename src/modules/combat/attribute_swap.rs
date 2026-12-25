//! AttributeSwap's pure decision: swap to the configured hotbar slot on attack.

use crate::core::settings::Settings;

pub const MODULE: &str = "attribute_swap";
pub const MODES: [&str; 2] = ["simple", "smart"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeSwapSettings {
    pub smart: bool,
    /// 0-based hotbar slot (the setting is 1..=9).
    pub target_slot: u8,
    pub swap_on_miss: bool,
    pub swap_back: bool,
    pub swap_back_delay: u32,
    pub only_on_weapon: bool,
}

impl Default for AttributeSwapSettings {
    fn default() -> Self {
        Self {
            smart: false,
            target_slot: 0,
            swap_on_miss: false,
            swap_back: true,
            swap_back_delay: 2,
            only_on_weapon: false,
        }
    }
}

impl AttributeSwapSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            smart: settings.choice("mode").unwrap_or(0) == 1,
            target_slot: (settings.number("target-slot").unwrap_or(1.0) as u8).saturating_sub(1).min(8),
            swap_on_miss: settings.toggle("swap-on-miss").unwrap_or(d.swap_on_miss),
            swap_back: settings.toggle("swap-back").unwrap_or(d.swap_back),
            swap_back_delay: settings.number("swap-back-delay").unwrap_or(d.swap_back_delay.into()) as u32,
            only_on_weapon: settings.toggle("only-on-weapon").unwrap_or(d.only_on_weapon),
        }
    }
}

pub fn is_weapon(item_id: &str) -> bool {
    let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    path.ends_with("_sword")
        || path.ends_with("_axe")
        || path.ends_with("_pickaxe")
        || path.ends_with("_shovel")
        || path.ends_with("_hoe")
        || path == "mace"
        || path == "trident"
        || path.ends_with("_spear")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeSwapAction {
    None,
    Select { slot: u8 },
    Restore { slot: u8 },
}

#[derive(Debug, Default)]
pub struct AttributeSwapState {
    pending_restore: Option<(u8, u32)>,
}

impl AttributeSwapState {
    pub fn reset(&mut self) {
        self.pending_restore = None;
    }

    pub fn on_attack(
        &mut self,
        settings: &AttributeSwapSettings,
        selected: u8,
        holding_weapon: bool,
    ) -> AttributeSwapAction {
        if settings.only_on_weapon && !holding_weapon {
            return AttributeSwapAction::None;
        }
        if selected == settings.target_slot {
            return AttributeSwapAction::None;
        }
        if settings.swap_back {
            self.pending_restore = Some((selected, settings.swap_back_delay.max(1)));
        }
        AttributeSwapAction::Select {
            slot: settings.target_slot,
        }
    }

    pub fn tick(&mut self) -> AttributeSwapAction {
        let Some((slot, left)) = self.pending_restore else {
            return AttributeSwapAction::None;
        };
        if left <= 1 {
            self.pending_restore = None;
            AttributeSwapAction::Restore { slot }
        } else {
            self.pending_restore = Some((slot, left - 1));
            AttributeSwapAction::None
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
            AttributeSwapSettings::from_settings(settings),
            AttributeSwapSettings::default()
        );
    }

    #[test]
    fn weapon_ids_match() {
        assert!(is_weapon("minecraft:diamond_sword"));
        assert!(is_weapon("minecraft:netherite_axe"));
        assert!(is_weapon("minecraft:mace"));
        assert!(!is_weapon("minecraft:apple"));
    }

    #[test]
    fn swaps_and_restores() {
        let settings = AttributeSwapSettings::default();
        let mut state = AttributeSwapState::default();
        assert_eq!(
            state.on_attack(&settings, 3, true),
            AttributeSwapAction::Select { slot: 0 }
        );
        for _ in 0..settings.swap_back_delay - 1 {
            assert_eq!(state.tick(), AttributeSwapAction::None);
        }
        assert_eq!(state.tick(), AttributeSwapAction::Restore { slot: 3 });
        assert_eq!(state.tick(), AttributeSwapAction::None);
    }

    #[test]
    fn only_on_weapon_skips_bare_hands() {
        let settings = AttributeSwapSettings {
            only_on_weapon: true,
            ..AttributeSwapSettings::default()
        };
        let mut state = AttributeSwapState::default();
        assert_eq!(
            state.on_attack(&settings, 2, false),
            AttributeSwapAction::None
        );
    }
}
