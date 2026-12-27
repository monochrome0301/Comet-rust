//! Blink's pure state: holding movement packets for a pulse delay and cancel-return.

use crate::core::settings::Settings;

pub const MODULE: &str = "blink";
pub const CANCEL_KEY: &str = "cancel_blink";
pub const CANCEL_DEFAULT_KEY: &str = "key.keyboard.unknown";
pub const CANCEL_KEY_LABEL: &str = "key.comet_rs.cancel_blink";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlinkSettings {
    pub render_original: bool,
    pub pulse_delay: i32,
}

impl Default for BlinkSettings {
    fn default() -> Self {
        Self {
            render_original: true,
            pulse_delay: 0,
        }
    }
}

impl BlinkSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            render_original: settings
                .toggle("render-original")
                .unwrap_or(d.render_original),
            pulse_delay: settings.number("pulse-delay").unwrap_or(d.pulse_delay as f64)
                as i32,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlinkState {
    pub start: [f64; 3],
    pub timer: i32,
    pub cancelled: bool,
    pub was_active: bool,
}

impl Default for BlinkState {
    fn default() -> Self {
        Self {
            start: [0.0; 3],
            timer: 0,
            cancelled: false,
            was_active: false,
        }
    }
}

/// Whether a packet id is one of the player movement packets Blink holds back.
pub fn is_movement_packet(path: &str) -> bool {
    path.starts_with("move_player") || path.starts_with("player_move")
}

/// Advances the pulse timer; true when the pulse elapsed and blinking restarts.
pub fn pulse_elapsed(settings: &BlinkSettings, state: &mut BlinkState) -> bool {
    state.timer += 1;
    settings.pulse_delay != 0 && settings.pulse_delay <= state.timer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BlinkSettings::from_settings(settings),
            BlinkSettings::default()
        );
    }

    #[test]
    fn movement_packets_are_recognized() {
        assert!(is_movement_packet("move_player_pos"));
        assert!(is_movement_packet("player_move_rot"));
        assert!(!is_movement_packet("set_entity_motion"));
    }

    #[test]
    fn pulse_delay_zero_never_restarts() {
        let settings = BlinkSettings::default();
        let mut state = BlinkState::default();
        for _ in 0..100 {
            assert!(!pulse_elapsed(&settings, &mut state));
        }
        let settings = BlinkSettings {
            pulse_delay: 3,
            ..BlinkSettings::default()
        };
        let mut state = BlinkState::default();
        assert!(!pulse_elapsed(&settings, &mut state));
        assert!(!pulse_elapsed(&settings, &mut state));
        assert!(pulse_elapsed(&settings, &mut state));
    }
}
