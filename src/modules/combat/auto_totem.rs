//! AutoTotem's pure decision: when to fetch a totem and from which slot.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_totem";
pub const TOTEM_ID: &str = "minecraft:totem_of_undying";
pub const MODES: [&str; 2] = ["smart", "strict"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoTotemSettings {
    pub strict: bool,
    pub delay: u32,
    pub health: f32,
}

impl Default for AutoTotemSettings {
    fn default() -> Self {
        Self {
            strict: false,
            delay: 0,
            health: 10.0,
        }
    }
}

impl AutoTotemSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            strict: settings.choice("mode").unwrap_or(0) == 1,
            delay: settings.number("delay").unwrap_or(defaults.delay.into()) as u32,
            health: settings.number("health").unwrap_or(defaults.health.into()) as f32,
        }
    }

    fn wants_totem(&self, health: f32, absorption: f32) -> bool {
        self.strict || health + absorption <= self.health
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoTotemInput {
    pub offhand_is_totem: bool,
    pub hotbar_totem: Option<u8>,
    pub backpack_totem: Option<u8>,
    pub selected: Option<u8>,
    pub health: f32,
    pub absorption: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoTotemAction {
    None,
    /// Select `slot` and swap it with the offhand, then put `restore` back.
    SwapOffhand { slot: u8, restore: Option<u8> },
    /// Move the backpack totem into hotbar slot 0 first.
    PullToHotbar { slot: u8 },
}

#[derive(Debug, Default)]
pub struct AutoTotemState {
    cooldown: u32,
}

impl AutoTotemState {
    pub fn step(
        &mut self,
        settings: &AutoTotemSettings,
        input: &AutoTotemInput,
    ) -> AutoTotemAction {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return AutoTotemAction::None;
        }
        if input.offhand_is_totem || !settings.wants_totem(input.health, input.absorption) {
            return AutoTotemAction::None;
        }
        if let Some(slot) = input.hotbar_totem {
            let restore = input.selected.filter(|&selected| selected != slot);
            // At least a tick of rest: the queued swap runs on the next client tick.
            self.cooldown = settings.delay.max(1);
            return AutoTotemAction::SwapOffhand { slot, restore };
        }
        if let Some(slot) = input.backpack_totem {
            self.cooldown = settings.delay.max(1);
            return AutoTotemAction::PullToHotbar { slot };
        }
        AutoTotemAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(health: f32) -> AutoTotemInput {
        AutoTotemInput {
            offhand_is_totem: false,
            hotbar_totem: Some(3),
            backpack_totem: Some(20),
            selected: Some(0),
            health,
            absorption: 0.0,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoTotemSettings::from_settings(settings),
            AutoTotemSettings::default()
        );
    }

    #[test]
    fn smart_swaps_only_when_health_is_low() {
        let settings = AutoTotemSettings::default();
        let mut state = AutoTotemState::default();

        assert_eq!(state.step(&settings, &input(15.0)), AutoTotemAction::None);

        let mut low = input(12.0);
        low.absorption = 4.0;
        assert_eq!(state.step(&settings, &low), AutoTotemAction::None);

        assert_eq!(
            state.step(&settings, &input(8.0)),
            AutoTotemAction::SwapOffhand {
                slot: 3,
                restore: Some(0),
            }
        );
    }

    #[test]
    fn strict_always_wants_the_offhand_totem() {
        let settings = AutoTotemSettings {
            strict: true,
            ..AutoTotemSettings::default()
        };
        let mut state = AutoTotemState::default();
        assert_eq!(
            state.step(&settings, &input(20.0)),
            AutoTotemAction::SwapOffhand {
                slot: 3,
                restore: Some(0),
            }
        );

        let mut held = input(20.0);
        held.offhand_is_totem = true;
        assert_eq!(state.step(&settings, &held), AutoTotemAction::None);
    }

    #[test]
    fn backpack_totem_is_pulled_before_swapping() {
        let settings = AutoTotemSettings::default();
        let mut state = AutoTotemState::default();
        let mut only_backpack = input(1.0);
        only_backpack.hotbar_totem = None;
        assert_eq!(
            state.step(&settings, &only_backpack),
            AutoTotemAction::PullToHotbar { slot: 20 }
        );
    }

    #[test]
    fn delay_rests_between_moves() {
        let settings = AutoTotemSettings {
            delay: 3,
            strict: true,
            ..AutoTotemSettings::default()
        };
        let mut state = AutoTotemState::default();
        assert!(matches!(
            state.step(&settings, &input(20.0)),
            AutoTotemAction::SwapOffhand { .. }
        ));
        for _ in 0..3 {
            assert_eq!(state.step(&settings, &input(20.0)), AutoTotemAction::None);
        }
        assert!(matches!(
            state.step(&settings, &input(20.0)),
            AutoTotemAction::SwapOffhand { .. }
        ));
    }
}
