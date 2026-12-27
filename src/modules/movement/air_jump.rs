//! AirJump's pure decision: jump again while airborne and optionally keep the Y level.

use crate::core::settings::Settings;

pub const MODULE: &str = "air_jump";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AirJumpSettings {
    pub maintain_level: bool,
}

impl AirJumpSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            maintain_level: settings.toggle("maintain-level").unwrap_or(d.maintain_level),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AirJumpState {
    pub level: Option<i32>,
    pub prev_jump: bool,
    pub prev_shift: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirJumpAction {
    None,
    Jump,
}

/// Decides the air jump for this tick from the jump/shift key edges and held jump.
pub fn step(
    settings: &AirJumpSettings,
    state: &mut AirJumpState,
    on_ground: bool,
    block_y: i32,
    jump_down: bool,
    shift_down: bool,
) -> AirJumpAction {
    if state.level.is_none() {
        state.level = Some(block_y);
    }
    if let Some(level) = state.level.as_mut()
        && shift_down
        && !state.prev_shift
    {
        *level -= 1;
    }
    let jump_pressed = jump_down && !state.prev_jump;
    state.prev_jump = jump_down;
    state.prev_shift = shift_down;
    if on_ground {
        state.level = Some(block_y);
        return AirJumpAction::None;
    }
    if jump_pressed {
        state.level = Some(block_y);
        return AirJumpAction::Jump;
    }
    if settings.maintain_level
        && state.level == Some(block_y)
        && jump_down
    {
        return AirJumpAction::Jump;
    }
    AirJumpAction::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AirJumpSettings::from_settings(settings),
            AirJumpSettings::default()
        );
    }

    #[test]
    fn jumps_on_press_in_air() {
        let settings = AirJumpSettings::default();
        let mut state = AirJumpState::default();
        assert_eq!(
            step(&settings, &mut state, true, 64, false, false),
            AirJumpAction::None
        );
        assert_eq!(
            step(&settings, &mut state, false, 65, true, false),
            AirJumpAction::Jump
        );
        assert_eq!(
            step(&settings, &mut state, false, 65, true, false),
            AirJumpAction::None
        );
    }

    #[test]
    fn maintain_level_jumps_while_held() {
        let settings = AirJumpSettings {
            maintain_level: true,
        };
        let mut state = AirJumpState::default();
        step(&settings, &mut state, true, 64, false, false);
        assert_eq!(
            step(&settings, &mut state, false, 64, true, false),
            AirJumpAction::Jump
        );
        assert_eq!(
            step(&settings, &mut state, false, 64, true, false),
            AirJumpAction::Jump
        );
        assert_eq!(
            step(&settings, &mut state, false, 63, true, false),
            AirJumpAction::None
        );
    }
}
