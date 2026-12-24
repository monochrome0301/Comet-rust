//! Zoom's pure state: held key, wheel steps, and the host request it produces.

use mod_api::Zoom;

use crate::core::settings::Settings;

pub const MODULE: &str = "zoom";
pub const KEY: &str = "zoom";
pub const DEFAULT_KEY: &str = "key.keyboard.z";
pub const KEY_LABEL: &str = "key.comet_rs.zoom";

pub const MIN_FACTOR: f32 = 1.0;
pub const MAX_FACTOR: f32 = 10.0;
pub const DEFAULT_FACTOR: f32 = 6.0;
pub const DEFAULT_SCROLL_SENSITIVITY: f32 = 1.0;
const SCROLL_GAIN: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomSettings {
    pub factor: f32,
    pub scroll_sensitivity: f32,
    pub smooth: bool,
    pub sensitivity: bool,
    pub hide_hud: bool,
    pub show_hands: bool,
}

impl Default for ZoomSettings {
    fn default() -> Self {
        Self {
            factor: DEFAULT_FACTOR,
            scroll_sensitivity: DEFAULT_SCROLL_SENSITIVITY,
            smooth: true,
            sensitivity: true,
            hide_hud: false,
            show_hands: false,
        }
    }
}

impl ZoomSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            factor: settings.number("zoom").unwrap_or(defaults.factor.into()) as f32,
            scroll_sensitivity: settings
                .number("scroll-sensitivity")
                .unwrap_or(defaults.scroll_sensitivity.into())
                as f32,
            smooth: settings.toggle("smooth").unwrap_or(defaults.smooth),
            sensitivity: settings.toggle("sensitivity").unwrap_or(defaults.sensitivity),
            hide_hud: settings.toggle("hide-hud").unwrap_or(defaults.hide_hud),
            show_hands: settings.toggle("show-hands").unwrap_or(defaults.show_hands),
        }
    }

    fn turn(&self, factor: f32) -> f32 {
        if self.sensitivity {
            (1.0 / factor).clamp(0.05, 1.0)
        } else {
            1.0
        }
    }
}

/// The key as the game reads it now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub down: bool,
    /// The settings a hold starts with, when one may start now; none otherwise.
    pub start: Option<ZoomSettings>,
}

#[derive(Clone, Copy, Debug)]
struct Held {
    factor: f32,
    settings: ZoomSettings,
}

/// The zoom while the key is held, none when it is up.
#[derive(Clone, Copy, Debug, Default)]
pub struct ZoomState {
    held: Option<Held>,
}

impl ZoomState {
    pub fn idle(&self) -> bool {
        self.held.is_none()
    }

    pub fn clear(&mut self) {
        self.held = None;
    }

    /// Follows the key: a hold starts at `key.start`'s zoom; letting go ends it.
    pub fn key(&mut self, key: Key) {
        if !key.down {
            self.held = None;
        } else if self.held.is_none()
            && let Some(settings) = key.start
        {
            self.held = Some(Held {
                factor: settings.factor.clamp(MIN_FACTOR, MAX_FACTOR),
                settings,
            });
        }
    }

    /// Wheel `steps` (up positive, touchpad fractions included): true when the
    /// key is held and they zoom instead of moving the hotbar.
    pub fn scroll(&mut self, steps: f32) -> bool {
        let Some(held) = self.held.as_mut() else {
            return false;
        };
        let sensitivity = held.settings.scroll_sensitivity;
        if !steps.is_finite()
            || steps == 0.0
            || !sensitivity.is_finite()
            || sensitivity <= 0.0
        {
            return false;
        }
        held.factor = (held.factor * (1.0 + steps * SCROLL_GAIN * sensitivity))
            .clamp(MIN_FACTOR, MAX_FACTOR);
        true
    }

    pub fn view(&self) -> Option<Zoom> {
        let held = self.held?;
        if held.factor <= MIN_FACTOR {
            return None;
        }
        Some(Zoom {
            factor: held.factor,
            smooth: held.settings.smooth,
            turn: held.settings.turn(held.factor),
        })
    }

    pub fn active(&self) -> bool {
        self.held.is_some_and(|held| held.factor > MIN_FACTOR)
    }

    pub fn hides_hud(&self) -> bool {
        self.active() && self.held.is_some_and(|held| held.settings.hide_hud)
    }

    pub fn hides_hands(&self) -> bool {
        self.active() && self.held.is_some_and(|held| !held.settings.show_hands)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(settings: ZoomSettings) -> Key {
        Key {
            down: true,
            start: Some(settings),
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(ZoomSettings::from_settings(settings), ZoomSettings::default());
    }

    #[test]
    fn holds_start_scroll_and_release() {
        let mut state = ZoomState::default();
        state.key(Key {
            down: true,
            start: None,
        });
        assert_eq!(state.view(), None);

        state.key(press(ZoomSettings::default()));
        assert!(state.active());
        assert_eq!(
            state.view(),
            Some(Zoom {
                factor: 6.0,
                smooth: true,
                turn: 1.0 / 6.0,
            })
        );

        assert!(state.scroll(1.0));
        assert!((state.view().unwrap().factor - 7.5).abs() < 1e-5);
        assert!(state.scroll(1_000.0));
        assert_eq!(state.view().unwrap().factor, MAX_FACTOR);

        // Held on: the hold keeps its zoom, not a new starting one.
        state.key(press(ZoomSettings {
            factor: 3.0,
            ..ZoomSettings::default()
        }));
        assert_eq!(state.view().unwrap().factor, MAX_FACTOR);

        state.key(Key {
            down: false,
            start: None,
        });
        assert_eq!(state.view(), None);
        assert!(!state.scroll(1.0));
    }

    #[test]
    fn zero_scroll_sensitivity_leaves_the_wheel_alone() {
        let mut state = ZoomState::default();
        state.key(press(ZoomSettings {
            scroll_sensitivity: 0.0,
            ..ZoomSettings::default()
        }));
        assert!(!state.scroll(1.0));
        assert_eq!(state.view().unwrap().factor, 6.0);
    }

    #[test]
    fn turning_and_overlays_follow_the_settings() {
        let mut state = ZoomState::default();
        state.key(press(ZoomSettings {
            factor: 8.0,
            sensitivity: false,
            hide_hud: true,
            smooth: false,
            show_hands: true,
            ..ZoomSettings::default()
        }));
        let view = state.view().unwrap();
        assert_eq!(view.turn, 1.0);
        assert!(!view.smooth);
        assert!(state.hides_hud());
        assert!(!state.hides_hands());

        state.key(Key {
            down: false,
            start: None,
        });
        state.key(press(ZoomSettings::default()));
        assert!(!state.hides_hud());
        assert!(state.hides_hands());
    }

    #[test]
    fn a_factor_of_one_is_not_active() {
        let mut state = ZoomState::default();
        state.key(press(ZoomSettings {
            factor: 1.0,
            hide_hud: true,
            ..ZoomSettings::default()
        }));
        assert_eq!(state.view(), None);
        assert!(!state.active());
        assert!(!state.hides_hud());
    }
}
