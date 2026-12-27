//! AutoJump's pure logic: when to jump.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_jump";
pub const MODES: [&str; 2] = ["jump", "low_hop"];
pub const JUMP_IF: [&str; 3] = ["sprinting", "walking", "always"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoJumpSettings {
    pub mode: usize,
    pub jump_if: usize,
    pub velocity_height: f64,
}

impl Default for AutoJumpSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            jump_if: 2,
            velocity_height: 0.25,
        }
    }
}

impl AutoJumpSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            jump_if: settings.choice("jump-if").unwrap_or(d.jump_if),
            velocity_height: settings
                .number("velocity-height")
                .unwrap_or(d.velocity_height),
        }
    }
}

/// Whether the jump condition holds.
pub fn should_jump(
    settings: &AutoJumpSettings,
    on_ground: bool,
    sneaking: bool,
    sprinting: bool,
    moving: bool,
) -> bool {
    if !on_ground || sneaking {
        return false;
    }
    match settings.jump_if {
        0 => sprinting && moving,
        1 => moving,
        _ => true,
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
            AutoJumpSettings::from_settings(settings),
            AutoJumpSettings::default()
        );
    }

    #[test]
    fn conditions_follow_jump_if() {
        let mut settings = AutoJumpSettings::default();
        assert!(should_jump(&settings, true, false, false, false));
        settings.jump_if = 1;
        assert!(!should_jump(&settings, true, false, false, false));
        assert!(should_jump(&settings, true, false, false, true));
        settings.jump_if = 0;
        assert!(!should_jump(&settings, true, false, false, true));
        assert!(should_jump(&settings, true, false, true, true));
        assert!(!should_jump(&settings, true, true, true, true));
    }
}
