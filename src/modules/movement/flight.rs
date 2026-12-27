//! Flight's pure settings, anti-kick countdown, and velocity math.

use crate::core::settings::Settings;

pub const MODULE: &str = "flight";
pub const MODES: [&str; 2] = ["abilities", "velocity"];
pub const ANTI_KICK_MODES: [&str; 3] = ["normal", "packet", "none"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightSettings {
    pub mode: usize,
    pub speed: f64,
    pub vertical_speed_match: bool,
    pub no_sneak: bool,
    pub anti_kick_mode: usize,
    pub delay: i32,
    pub off_time: i32,
}

impl Default for FlightSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            speed: 0.1,
            vertical_speed_match: false,
            no_sneak: false,
            anti_kick_mode: 1,
            delay: 20,
            off_time: 1,
        }
    }
}

impl FlightSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            speed: settings.number("speed").unwrap_or(d.speed),
            vertical_speed_match: settings
                .toggle("vertical-speed-match")
                .unwrap_or(d.vertical_speed_match),
            no_sneak: settings.toggle("no-sneak").unwrap_or(d.no_sneak),
            anti_kick_mode: settings.choice("anti-kick-mode").unwrap_or(d.anti_kick_mode),
            delay: settings.number("anti-kick-delay").unwrap_or(d.delay as f64) as i32,
            off_time: settings.number("anti-kick-off-time").unwrap_or(d.off_time as f64)
                as i32,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlightState {
    pub delay_left: i32,
    pub off_left: i32,
    pub initialized: bool,
    pub flip: bool,
    pub last_yaw: Option<f32>,
}

impl Default for FlightState {
    fn default() -> Self {
        Self {
            delay_left: 0,
            off_left: 1,
            initialized: false,
            flip: false,
            last_yaw: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlightTick {
    /// Whether anti-kick wants abilities switched off this tick.
    pub abilities_off: bool,
    /// Whether the client should resend movement packets (position reminder).
    pub remind_position: bool,
}

/// Runs the post-tick anti-kick countdown exactly as Meteor schedules it.
pub fn anti_kick_step(settings: &FlightSettings, state: &mut FlightState) -> FlightTick {
    if !state.initialized {
        state.delay_left = settings.delay;
        state.off_left = settings.off_time;
        state.initialized = true;
    }
    if state.delay_left > 0 {
        state.delay_left -= 1;
    }
    let mut out = FlightTick {
        abilities_off: false,
        remind_position: false,
    };
    if state.off_left <= 0 && state.delay_left <= 0 {
        state.delay_left = settings.delay;
        state.off_left = settings.off_time;
        if settings.anti_kick_mode == 1 {
            out.remind_position = true;
        }
    } else if state.delay_left <= 0 {
        let mut should_return = false;
        if settings.anti_kick_mode == 0 && settings.mode == 0 {
            out.abilities_off = true;
            should_return = true;
        } else if settings.anti_kick_mode == 1 && state.off_left == settings.off_time {
            out.remind_position = true;
        }
        state.off_left -= 1;
        if should_return {
            return out;
        }
    }
    out
}

/// Velocity-mode vertical speed after jump/shift input.
pub fn velocity_mode_y(settings: &FlightSettings, jump: bool, shift: bool) -> f64 {
    let mut y = 0.0;
    let factor = if settings.vertical_speed_match { 10.0 } else { 5.0 };
    if jump {
        y += settings.speed * factor;
    }
    if shift {
        y -= settings.speed * factor;
    }
    y
}

/// Abilities-mode vertical target: hover at zero, rise with jump, sink with shift.
pub fn abilities_mode_y(settings: &FlightSettings, jump: bool, shift: bool) -> f64 {
    let factor = if settings.vertical_speed_match { 10.0 } else { 5.0 };
    if jump {
        settings.speed * factor
    } else if shift {
        -settings.speed * factor
    } else {
        0.0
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
            FlightSettings::from_settings(settings),
            FlightSettings::default()
        );
    }

    #[test]
    fn velocity_mode_moves_vertically() {
        let settings = FlightSettings::default();
        assert_eq!(velocity_mode_y(&settings, true, false), 0.5);
        assert_eq!(velocity_mode_y(&settings, false, true), -0.5);
        assert_eq!(velocity_mode_y(&settings, true, true), 0.0);
    }

    #[test]
    fn normal_anti_kick_disables_abilities_when_due() {
        let settings = FlightSettings {
            mode: 0,
            anti_kick_mode: 0,
            delay: 2,
            off_time: 1,
            ..FlightSettings::default()
        };
        let mut state = FlightState::default();
        assert!(!anti_kick_step(&settings, &mut state).abilities_off);
        assert!(anti_kick_step(&settings, &mut state).abilities_off);
    }
}
