//! AutoLog's pure decision: when the player's health or totem pops say disconnect.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_log";
pub const PREFIX: &str = "[AutoLog] ";
/// `EntityEvent.PROTECTED_FROM_DEATH` from `ClientboundEntityEventPacket`.
pub const TOTEM_POP_EVENT: u8 = 35;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoLogSettings {
    pub health: f32,
    pub totem_pops: u32,
    pub toggle_off: bool,
}

impl Default for AutoLogSettings {
    fn default() -> Self {
        Self {
            health: 6.0,
            totem_pops: 0,
            toggle_off: true,
        }
    }
}

impl AutoLogSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            health: settings.number("health").unwrap_or(defaults.health.into()) as f32,
            totem_pops: settings
                .number("totem-pops")
                .unwrap_or(defaults.totem_pops.into()) as u32,
            toggle_off: settings
                .toggle("toggle-off")
                .unwrap_or(defaults.toggle_off),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutoLogAction {
    None,
    Disconnect { reason: String, disable: bool },
    /// The player is dead: turn the module off.
    Disable,
}

/// Formats half-hearts without a trailing `.0` (`6.0` -> `6`, `6.5` -> `6.5`).
fn health_text(health: f32) -> String {
    if health.fract() == 0.0 {
        format!("{}", health as i32)
    } else {
        format!("{health}")
    }
}

#[derive(Debug, Default)]
pub struct AutoLogState {
    pops: u32,
}

impl AutoLogState {
    pub fn reset(&mut self) {
        self.pops = 0;
    }

    pub fn totem_pop(&mut self, settings: &AutoLogSettings) -> AutoLogAction {
        self.pops += 1;
        if settings.totem_pops > 0 && self.pops >= settings.totem_pops {
            AutoLogAction::Disconnect {
                reason: format!("{PREFIX}Popped {} totems.", self.pops),
                disable: settings.toggle_off,
            }
        } else {
            AutoLogAction::None
        }
    }

    pub fn tick(&mut self, settings: &AutoLogSettings, health: Option<f32>) -> AutoLogAction {
        let Some(health) = health else {
            return AutoLogAction::None;
        };
        if health <= 0.0 {
            return AutoLogAction::Disable;
        }
        if settings.health > 0.0 && health <= settings.health {
            return AutoLogAction::Disconnect {
                reason: format!(
                    "{PREFIX}Health was lower than {}.",
                    health_text(settings.health)
                ),
                disable: settings.toggle_off,
            };
        }
        AutoLogAction::None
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
            AutoLogSettings::from_settings(settings),
            AutoLogSettings::default()
        );
    }

    #[test]
    fn disconnects_at_the_health_threshold() {
        let settings = AutoLogSettings::default();
        let mut state = AutoLogState::default();
        assert_eq!(state.tick(&settings, Some(6.5)), AutoLogAction::None);
        assert_eq!(state.tick(&settings, None), AutoLogAction::None);
        assert_eq!(
            state.tick(&settings, Some(6.0)),
            AutoLogAction::Disconnect {
                reason: "[AutoLog] Health was lower than 6.".to_owned(),
                disable: true,
            }
        );
    }

    #[test]
    fn zero_health_turns_the_module_off() {
        let settings = AutoLogSettings::default();
        let mut state = AutoLogState::default();
        assert_eq!(state.tick(&settings, Some(0.0)), AutoLogAction::Disable);
    }

    #[test]
    fn zero_health_setting_disables_the_health_check() {
        let settings = AutoLogSettings {
            health: 0.0,
            ..AutoLogSettings::default()
        };
        let mut state = AutoLogState::default();
        assert_eq!(state.tick(&settings, Some(1.0)), AutoLogAction::None);
    }

    #[test]
    fn totem_pops_count_towards_the_limit() {
        let settings = AutoLogSettings {
            totem_pops: 2,
            toggle_off: false,
            ..AutoLogSettings::default()
        };
        let mut state = AutoLogState::default();
        assert_eq!(state.totem_pop(&settings), AutoLogAction::None);
        assert_eq!(
            state.totem_pop(&settings),
            AutoLogAction::Disconnect {
                reason: "[AutoLog] Popped 2 totems.".to_owned(),
                disable: false,
            }
        );
        state.reset();
        assert_eq!(state.totem_pop(&settings), AutoLogAction::None);
    }

    #[test]
    fn zero_totem_pops_never_disconnects() {
        let settings = AutoLogSettings::default();
        let mut state = AutoLogState::default();
        for _ in 0..5 {
            assert_eq!(state.totem_pop(&settings), AutoLogAction::None);
        }
    }
}
