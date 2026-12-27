//! AntiVoid's pure decision: jump or fly when falling into the void.

use crate::core::settings::Settings;

pub const MODULE: &str = "anti_void";
pub const MODES: [&str; 2] = ["flight", "jump"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AntiVoidSettings {
    pub mode: usize,
}

impl Default for AntiVoidSettings {
    fn default() -> Self {
        Self { mode: 1 }
    }
}

impl AntiVoidSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AntiVoidState {
    pub was_flight_enabled: bool,
    pub has_run: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiVoidAction {
    None,
    Jump,
    EnableFlight,
    DisableFlight,
}

/// `min_y` is the level's minimum build height.
pub fn step(
    settings: &AntiVoidSettings,
    state: &mut AntiVoidState,
    y: f64,
    min_y: i32,
) -> AntiVoidAction {
    let min_y = f64::from(min_y);
    if y > min_y || y < min_y - 15.0 {
        if state.has_run && settings.mode == 0 {
            state.has_run = false;
            return AntiVoidAction::DisableFlight;
        }
        return AntiVoidAction::None;
    }
    if settings.mode == 0 {
        state.has_run = true;
        AntiVoidAction::EnableFlight
    } else {
        AntiVoidAction::Jump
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
            AntiVoidSettings::from_settings(settings),
            AntiVoidSettings::default()
        );
    }

    #[test]
    fn jumps_in_void_window() {
        let settings = AntiVoidSettings::default();
        let mut state = AntiVoidState::default();
        assert_eq!(step(&settings, &mut state, 0.0, -64), AntiVoidAction::None);
        assert_eq!(
            step(&settings, &mut state, -64.0, -64),
            AntiVoidAction::Jump
        );
        assert_eq!(
            step(&settings, &mut state, -80.0, -64),
            AntiVoidAction::None
        );
    }

    #[test]
    fn flight_mode_toggles() {
        let settings = AntiVoidSettings { mode: 0 };
        let mut state = AntiVoidState::default();
        assert_eq!(
            step(&settings, &mut state, -65.0, -64),
            AntiVoidAction::EnableFlight
        );
        assert_eq!(
            step(&settings, &mut state, -40.0, -64),
            AntiVoidAction::DisableFlight
        );
        assert_eq!(
            step(&settings, &mut state, -40.0, -64),
            AntiVoidAction::None
        );
    }
}
