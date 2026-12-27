//! AutoWalk's pure settings and direction helpers.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_walk";
pub const MODES: [&str; 2] = ["simple", "smart"];
pub const DIRECTIONS: [&str; 4] = ["forwards", "backwards", "left", "right"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoWalkSettings {
    pub mode: usize,
    pub direction: usize,
    pub disable_on_input: bool,
    pub disable_on_y: bool,
    pub wait_for_chunks: bool,
}

impl Default for AutoWalkSettings {
    fn default() -> Self {
        Self {
            mode: 1,
            direction: 0,
            disable_on_input: false,
            disable_on_y: false,
            wait_for_chunks: true,
        }
    }
}

impl AutoWalkSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            direction: settings.choice("simple-direction").unwrap_or(d.direction),
            disable_on_input: settings
                .toggle("disable-on-input")
                .unwrap_or(d.disable_on_input),
            disable_on_y: settings
                .toggle("disable-on-y-change")
                .unwrap_or(d.disable_on_y),
            wait_for_chunks: settings
                .toggle("no-unloaded-chunks")
                .unwrap_or(d.wait_for_chunks),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutoWalkState {
    pub prev_y: Option<f64>,
}

/// The movement keys AutoWalk holds for its direction: `[forward, backward, left, right]`.
pub fn direction_keys(direction: usize) -> [bool; 4] {
    match direction {
        1 => [false, true, false, false],
        2 => [false, false, true, false],
        3 => [false, false, false, true],
        _ => [true, false, false, false],
    }
}

/// Whether AutoWalk should disable itself because the Y level changed.
pub fn y_changed(settings: &AutoWalkSettings, state: &mut AutoWalkState, y: f64) -> bool {
    let changed = state.prev_y.is_some_and(|prev| prev != y);
    state.prev_y = Some(y);
    settings.disable_on_y && changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoWalkSettings::from_settings(settings),
            AutoWalkSettings::default()
        );
    }

    #[test]
    fn direction_keys_match() {
        assert_eq!(direction_keys(0), [true, false, false, false]);
        assert_eq!(direction_keys(1), [false, true, false, false]);
        assert_eq!(direction_keys(2), [false, false, true, false]);
        assert_eq!(direction_keys(3), [false, false, false, true]);
    }

    #[test]
    fn y_change_is_edge_triggered() {
        let settings = AutoWalkSettings {
            disable_on_y: true,
            ..AutoWalkSettings::default()
        };
        let mut state = AutoWalkState::default();
        assert!(!y_changed(&settings, &mut state, 64.0));
        assert!(!y_changed(&settings, &mut state, 64.0));
        assert!(y_changed(&settings, &mut state, 65.0));
    }
}
