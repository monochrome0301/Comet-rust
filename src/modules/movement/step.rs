//! Step's pure settings and safe-height selection.
// shortcut: no client API sets the step-height attribute, so this stays pure logic.
#![allow(dead_code)]

use crate::core::settings::Settings;

pub const MODULE: &str = "step";
pub const ACTIVE_WHEN: [&str; 3] = ["always", "sneaking", "not_sneaking"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepSettings {
    pub height: f64,
    pub active_when: usize,
    pub safe_step: bool,
    pub step_health: i32,
}

impl Default for StepSettings {
    fn default() -> Self {
        Self {
            height: 1.25,
            active_when: 0,
            safe_step: false,
            step_health: 5,
        }
    }
}

impl StepSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            height: settings.number("height").unwrap_or(d.height),
            active_when: settings.choice("active-when").unwrap_or(d.active_when),
            safe_step: settings.toggle("safe-step").unwrap_or(d.safe_step),
            step_health: settings.number("step-health").unwrap_or(d.step_health as f64) as i32,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepState;

/// Whether the active-when requirement is met.
pub fn active_for(settings: &StepSettings, sneaking: bool) -> bool {
    match settings.active_when {
        0 => true,
        1 => sneaking,
        _ => !sneaking,
    }
}

/// Health plus absorption check against safe-step's threshold.
pub fn is_safe(health: f32, absorption: f32, explosion_damage: f32, threshold: i32) -> bool {
    let total = health + absorption;
    let limit = threshold as f32;
    total > limit && total - explosion_damage > limit
}

/// Step height to apply this tick, or `None` to restore the original height.
pub fn effective_height(
    settings: &StepSettings,
    sneaking: bool,
    safe: bool,
) -> Option<f64> {
    if !active_for(settings, sneaking) {
        return None;
    }
    if settings.safe_step && !safe {
        return None;
    }
    (settings.height > 0.0).then_some(settings.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            StepSettings::from_settings(settings),
            StepSettings::default()
        );
    }

    #[test]
    fn active_when_modes() {
        let mut settings = StepSettings::default();
        assert!(active_for(&settings, false));
        settings.active_when = 1;
        assert!(active_for(&settings, true));
        assert!(!active_for(&settings, false));
        settings.active_when = 2;
        assert!(active_for(&settings, false));
        assert!(!active_for(&settings, true));
    }

    #[test]
    fn safe_step_checks_health_and_damage() {
        assert!(is_safe(20.0, 0.0, 4.0, 5));
        assert!(!is_safe(8.0, 0.0, 4.0, 5));
        assert!(is_safe(20.0, 0.0, 10.0, 5));
        let settings = StepSettings {
            safe_step: true,
            ..StepSettings::default()
        };
        assert_eq!(effective_height(&settings, false, true), Some(1.25));
        assert_eq!(effective_height(&settings, false, false), None);
    }
}
