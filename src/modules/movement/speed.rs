//! Speed's pure settings, vanilla/strafe modes and effect scaling.

use crate::core::settings::Settings;
use crate::modules::movement::{horizontal_velocity, transform_strafe};

pub const MODULE: &str = "speed";
pub const MODES: [&str; 2] = ["strafe", "vanilla"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedSettings {
    pub mode: usize,
    pub vanilla_speed: f64,
    pub strafe_speed: f64,
    pub speed_limit: bool,
    pub timer: f64,
    pub in_liquids: bool,
    pub when_sneaking: bool,
    pub vanilla_on_ground: bool,
}

impl Default for SpeedSettings {
    fn default() -> Self {
        Self {
            mode: 1,
            vanilla_speed: 5.6,
            strafe_speed: 1.6,
            speed_limit: false,
            timer: 1.0,
            in_liquids: false,
            when_sneaking: false,
            vanilla_on_ground: false,
        }
    }
}

impl SpeedSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            vanilla_speed: settings.number("vanilla-speed").unwrap_or(d.vanilla_speed),
            strafe_speed: settings.number("strafe-speed").unwrap_or(d.strafe_speed),
            speed_limit: settings.toggle("speed-limit").unwrap_or(d.speed_limit),
            timer: settings.number("timer").unwrap_or(d.timer),
            in_liquids: settings.toggle("in-liquids").unwrap_or(d.in_liquids),
            when_sneaking: settings.toggle("when-sneaking").unwrap_or(d.when_sneaking),
            vanilla_on_ground: settings
                .toggle("only-on-ground")
                .unwrap_or(d.vanilla_on_ground),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeedState {
    pub stage: i32,
    pub distance: f64,
    pub speed: f64,
    pub limit_timer_ms: i64,
}

impl Default for SpeedState {
    fn default() -> Self {
        Self {
            stage: 0,
            distance: 0.0,
            speed: 0.2873,
            limit_timer_ms: 0,
        }
    }
}

impl SpeedState {
    pub fn reset(&mut self) {
        self.stage = 0;
        self.distance = 0.0;
        self.speed = 0.2873;
        self.limit_timer_ms = 0;
    }
}

/// Meter's default movement speed with Speed/Slowness effects.
pub fn default_speed(speed_amp: Option<i32>, slowness_amp: Option<i32>) -> f64 {
    let mut speed = 0.2873;
    if let Some(amp) = speed_amp {
        speed *= 1.0 + 0.2 * f64::from(amp + 1);
    }
    if let Some(amp) = slowness_amp {
        speed /= 1.0 + 0.2 * f64::from(amp + 1);
    }
    speed
}

/// Jump boost added to the hop height.
pub fn hop_height(height: f64, jump_boost_amp: Option<i32>) -> f64 {
    if let Some(amp) = jump_boost_amp {
        height + f64::from(amp + 1) * 0.1
    } else {
        height
    }
}

/// Speed's stopSpeed condition.
#[allow(clippy::too_many_arguments)]
pub fn stop_speed(
    settings: &SpeedSettings,
    fall_flying: bool,
    climbing: bool,
    has_vehicle: bool,
    sneaking: bool,
    on_ground: bool,
    in_water: bool,
    in_lava: bool,
) -> bool {
    if fall_flying || climbing || has_vehicle {
        return true;
    }
    if !settings.when_sneaking && sneaking {
        return true;
    }
    if settings.vanilla_on_ground && !on_ground && settings.mode == 1 {
        return true;
    }
    !settings.in_liquids && (in_water || in_lava)
}

/// Vanilla mode horizontal velocity with the Speed effect bonus.
pub fn vanilla_velocity(
    settings: &SpeedSettings,
    yaw: f32,
    forward: bool,
    backward: bool,
    left: bool,
    right: bool,
    speed_amp: Option<i32>,
) -> [f64; 2] {
    let mut v = horizontal_velocity(yaw, forward, backward, left, right, settings.vanilla_speed);
    if let Some(amp) = speed_amp {
        let value = f64::from(amp + 1) * 0.205;
        v[0] += v[0] * value;
        v[1] += v[1] * value;
    }
    v
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrafeOutput {
    pub velocity: [f64; 2],
    pub velocity_y: Option<f64>,
}

/// Advances Strafe mode one tick; returns the horizontal move and optional Y hop.
#[allow(clippy::too_many_arguments)]
pub fn strafe_step(
    settings: &SpeedSettings,
    state: &mut SpeedState,
    moving: bool,
    on_ground: bool,
    forward: f32,
    side: f32,
    yaw: f32,
    vertical_collision: bool,
    no_collision_above: bool,
    default_speed: f64,
    jump_boost_amp: Option<i32>,
    now_ms: i64,
) -> StrafeOutput {
    let mut velocity_y = None;
    match state.stage {
        0 => {
            if moving {
                state.stage = 1;
                state.speed = 1.18 * default_speed - 0.01;
            }
        }
        1 => {
            if moving && on_ground {
                velocity_y = Some(hop_height(0.40123128, jump_boost_amp));
                state.speed *= settings.strafe_speed;
                state.stage = 2;
            }
        }
        2 => {
            state.speed = state.distance - 0.76 * (state.distance - default_speed);
            state.stage = 3;
        }
        _ => {
            if !no_collision_above || (vertical_collision && state.stage > 0) {
                state.stage = 0;
            }
            state.speed = state.distance - state.distance / 159.0;
        }
    }
    state.speed = state.speed.max(default_speed);
    if settings.speed_limit {
        if now_ms - state.limit_timer_ms > 2500 {
            state.limit_timer_ms = now_ms;
        }
        let cap = if now_ms - state.limit_timer_ms > 1250 {
            0.44
        } else {
            0.43
        };
        state.speed = state.speed.min(cap);
    }
    StrafeOutput {
        velocity: transform_strafe(yaw, f64::from(forward.signum()), f64::from(side.signum()), state.speed),
        velocity_y,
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
            SpeedSettings::from_settings(settings),
            SpeedSettings::default()
        );
    }

    #[test]
    fn effects_scale_default_speed() {
        assert!((default_speed(None, None) - 0.2873).abs() < 1e-12);
        assert!((default_speed(Some(0), None) - 0.2873 * 1.2).abs() < 1e-12);
        assert!((default_speed(Some(0), Some(0)) - 0.2873).abs() < 1e-12);
        assert!((hop_height(0.42, Some(0)) - 0.52).abs() < 1e-9);
    }

    #[test]
    fn stop_conditions() {
        let settings = SpeedSettings::default();
        assert!(!stop_speed(
            &settings, false, false, false, false, true, false, false
        ));
        assert!(stop_speed(
            &settings, true, false, false, false, true, false, false
        ));
        assert!(stop_speed(
            &settings, false, false, false, true, true, false, false
        ));
        assert!(stop_speed(
            &settings, false, false, false, false, true, true, false
        ));
    }

    #[test]
    fn vanilla_velocity_scales_with_speed_effect() {
        let settings = SpeedSettings::default();
        let base = vanilla_velocity(&settings, 0.0, true, false, false, false, None);
        let boosted = vanilla_velocity(&settings, 0.0, true, false, false, false, Some(0));
        assert!((boosted[1] / base[1] - 1.205).abs() < 1e-9);
    }

    #[test]
    fn strafe_advances_stages_and_hops() {
        let settings = SpeedSettings::default();
        let mut state = SpeedState::default();
        let first = strafe_step(
            &settings, &mut state, true, true, 1.0, 0.0, 0.0, false, true, 0.2873, None, 0,
        );
        assert_eq!(state.stage, 1);
        assert_eq!(first.velocity_y, None);
        let second = strafe_step(
            &settings, &mut state, true, true, 1.0, 0.0, 0.0, false, true, 0.2873, None, 50,
        );
        assert_eq!(state.stage, 2);
        assert!(second.velocity_y.is_some());
        assert!(state.speed > 0.2873);
    }
}
