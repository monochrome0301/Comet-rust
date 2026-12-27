//! LongJump's pure settings and movement math for its three modes.

use crate::core::settings::Settings;

pub const MODULE: &str = "long_jump";
pub const MODES: [&str; 3] = ["vanilla", "burst", "glide"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongJumpSettings {
    pub mode: usize,
    pub vanilla_boost_factor: f64,
    pub burst_initial_speed: f64,
    pub burst_boost_factor: f64,
    pub only_on_ground: bool,
    pub on_jump: bool,
    pub glide_multiplier: f64,
    pub timer: f64,
    pub auto_disable: bool,
    pub disable_on_rubberband: bool,
}

impl Default for LongJumpSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            vanilla_boost_factor: 1.261,
            burst_initial_speed: 6.0,
            burst_boost_factor: 2.149,
            only_on_ground: true,
            on_jump: false,
            glide_multiplier: 1.0,
            timer: 1.0,
            auto_disable: true,
            disable_on_rubberband: true,
        }
    }
}

impl LongJumpSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            vanilla_boost_factor: settings
                .number("vanilla-boost-factor")
                .unwrap_or(d.vanilla_boost_factor),
            burst_initial_speed: settings
                .number("burst-initial-speed")
                .unwrap_or(d.burst_initial_speed),
            burst_boost_factor: settings
                .number("burst-boost-factor")
                .unwrap_or(d.burst_boost_factor),
            only_on_ground: settings
                .toggle("only-on-ground")
                .unwrap_or(d.only_on_ground),
            on_jump: settings.toggle("on-jump").unwrap_or(d.on_jump),
            glide_multiplier: settings
                .number("glide-multiplier")
                .unwrap_or(d.glide_multiplier),
            timer: settings.number("timer").unwrap_or(d.timer),
            auto_disable: settings
                .toggle("auto-disable")
                .unwrap_or(d.auto_disable),
            disable_on_rubberband: settings
                .toggle("disable-on-rubberband")
                .unwrap_or(d.disable_on_rubberband),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LongJumpState {
    pub stage: i32,
    pub move_speed: f64,
    pub jumping: bool,
    pub air_ticks: i32,
    pub ground_ticks: i32,
    pub jumped: bool,
    pub prev_pos: Option<[f64; 3]>,
}

impl Default for LongJumpState {
    fn default() -> Self {
        Self {
            stage: 0,
            move_speed: 0.0,
            jumping: false,
            air_ticks: 0,
            ground_ticks: -5,
            jumped: false,
            prev_pos: None,
        }
    }
}

impl LongJumpState {
    pub fn reset(&mut self) {
        let prev_pos = self.prev_pos;
        *self = Self {
            prev_pos,
            ..Self::default()
        };
    }
}

#[allow(clippy::approx_constant)]
pub const GLIDE_MOTION: [f32; 77] = [
    0.4206065, 0.4179245, 0.41525924, 0.41261, 0.409978, 0.407361, 0.404761, 0.402178,
    0.399611, 0.39706, 0.394525, 0.392, 0.3894, 0.38644, 0.383655, 0.381105, 0.37867,
    0.37625, 0.37384, 0.37145, 0.369, 0.3666, 0.3642, 0.3618, 0.35945, 0.357, 0.354,
    0.351, 0.348, 0.345, 0.342, 0.339, 0.336, 0.333, 0.33, 0.327, 0.324, 0.321, 0.318,
    0.315, 0.312, 0.309, 0.307, 0.305, 0.303, 0.3, 0.297, 0.295, 0.293, 0.291, 0.289,
    0.287, 0.285, 0.283, 0.281, 0.279, 0.277, 0.275, 0.273, 0.271, 0.269, 0.267, 0.265,
    0.263, 0.261, 0.259, 0.257, 0.255, 0.253, 0.251, 0.249, 0.247, 0.245, 0.243, 0.241,
    0.239, 0.237,
];

pub const GLIDE_FACTORS: [f32; 9] = [
    0.3425, 0.5445, 0.65425, 0.685, 0.675, 0.2, 0.895, 0.719, 0.76,
];

/// Meter's base move speed with Speed potion applied.
pub fn default_move_speed(speed_amplifier: Option<i32>) -> f64 {
    let mut base = 0.2873;
    if let Some(amplifier) = speed_amplifier {
        base *= 1.0 + 0.2 * f64::from(amplifier + 1);
    }
    base
}

/// Meteor's `getDir()`: facing direction adjusted for strafe/backwards input.
pub fn move_dir(yaw: f32, forward: f32, strafe: f32) -> f64 {
    let mut dir = f64::from(yaw) + if forward < 0.0 { 180.0 } else { 0.0 };
    let factor = if forward < 0.0 {
        -0.5
    } else if forward > 0.0 {
        0.5
    } else {
        1.0
    };
    if strafe > 0.0 {
        dir -= 90.0 * factor;
    } else if strafe < 0.0 {
        dir += 90.0 * factor;
    }
    dir
}

/// Meteor's `setMoveSpeed` vector.
pub fn set_move_speed(
    yaw: f32,
    mut forward: f64,
    mut strafe: f64,
    speed: f64,
) -> [f64; 2] {
    if forward == 0.0 && strafe == 0.0 {
        return [0.0, 0.0];
    }
    let mut yaw = f64::from(yaw);
    if forward != 0.0 {
        if strafe > 0.0 {
            yaw += if forward > 0.0 { -45.0 } else { 45.0 };
        } else if strafe < 0.0 {
            yaw += if forward > 0.0 { 45.0 } else { -45.0 };
        }
    }
    strafe = 0.0;
    if forward > 0.0 {
        forward = 1.0;
    } else if forward < 0.0 {
        forward = -1.0;
    }
    let rad = (yaw + 90.0).to_radians();
    let cos = rad.cos();
    let sin = rad.sin();
    [
        forward * speed * cos + strafe * speed * sin,
        forward * speed * sin + strafe * speed * cos,
    ]
}

pub const GLIDE_FALLBACK_Y: f64 = 0.42399999499320984;
pub const GLIDE_GROUND_XZ: f64 = 0.009999999776482582;
pub const GLIDE_GROUND_SPEED: f64 = 0.30000001192092896;

/// Advances Burst's stage and returns `(move_speed, jump_y)`.
#[allow(clippy::too_many_arguments)]
pub fn burst_step(
    settings: &LongJumpSettings,
    state: &mut LongJumpState,
    moving: bool,
    on_ground: bool,
    in_fluid: bool,
    jump_down: bool,
    default_speed: f64,
    last_dist: f64,
) -> Option<f64> {
    if state.stage != 0 && !on_ground && settings.auto_disable {
        state.jumping = true;
    }
    if settings.only_on_ground && !on_ground && state.stage == 0 {
        return None;
    }
    if !moving || (settings.on_jump && !jump_down) || in_fluid {
        return None;
    }
    let mut jump_y = None;
    match state.stage {
        0 => state.move_speed = default_speed * settings.burst_initial_speed,
        1 => {
            jump_y = Some(0.42);
            state.move_speed *= settings.burst_boost_factor;
        }
        2 => state.move_speed = default_speed,
        _ => state.move_speed = last_dist - last_dist / 159.0,
    }
    state.move_speed = state.move_speed.max(default_speed);
    state.stage += 1;
    jump_y
}

/// Outcome of Glide's per-tick velocity update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlideStep {
    pub velocity: [f64; 3],
    pub disable: bool,
}

/// Advances Glide and returns the velocity to write, if moving.
pub fn glide_step(
    settings: &LongJumpSettings,
    state: &mut LongJumpState,
    yaw: f32,
    forward: f32,
    airborne: bool,
    vertical_collision: bool,
    velocity_y: f64,
) -> Option<GlideStep> {
    if forward == 0.0 {
        return None;
    }
    let forward = if forward > 0.0 { 1.0 } else { -1.0 };
    let mult = settings.glide_multiplier;
    let cos = ((f64::from(yaw) + 90.0).to_radians()).cos();
    let sin = ((f64::from(yaw) + 90.0).to_radians()).sin();
    if !vertical_collision && airborne {
        state.jumped = true;
        state.air_ticks += 1;
        state.ground_ticks = -5;
        let mut vy = velocity_y;
        let air = state.air_ticks;
        if (6..6 + GLIDE_FACTORS.len() as i32).contains(&air) {
            vy *= f64::from(GLIDE_FACTORS[(air - 6) as usize]) * mult;
        }
        if vy < -0.2 && vy > -0.24 {
            vy *= 0.7 * mult;
        } else if vy < -0.25 && vy > -0.32 {
            vy *= 0.8 * mult;
        } else if vy < -0.35 && vy > -0.8 {
            vy *= 0.98 * mult;
        }
        let (vx, vz) = if (1..=GLIDE_MOTION.len() as i32).contains(&air) {
            let m = f64::from(GLIDE_MOTION[(air - 1) as usize]);
            (
                forward * m * 3.0 * cos * mult,
                forward * m * 3.0 * sin * mult,
            )
        } else {
            (0.0, 0.0)
        };
        Some(GlideStep {
            velocity: [vx, vy, vz],
            disable: false,
        })
    } else {
        let disable = settings.auto_disable && state.jumped;
        state.jumped = false;
        state.air_ticks = 0;
        state.ground_ticks += 1;
        let velocity = if state.ground_ticks <= 2 {
            [
                forward * GLIDE_GROUND_XZ * cos * mult,
                velocity_y,
                forward * GLIDE_GROUND_XZ * sin * mult,
            ]
        } else {
            [
                forward * GLIDE_GROUND_SPEED * cos * mult,
                GLIDE_FALLBACK_Y,
                forward * GLIDE_GROUND_SPEED * sin * mult,
            ]
        };
        Some(GlideStep { velocity, disable })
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
            LongJumpSettings::from_settings(settings),
            LongJumpSettings::default()
        );
    }

    #[test]
    fn speed_scales_with_effect() {
        assert!((default_move_speed(None) - 0.2873).abs() < 1e-12);
        assert!((default_move_speed(Some(0)) - 0.2873 * 1.2).abs() < 1e-12);
    }

    #[test]
    fn move_dir_turns_for_strafe() {
        assert_eq!(move_dir(0.0, 1.0, 0.0), 0.0);
        assert_eq!(move_dir(0.0, 1.0, 1.0), -45.0);
        assert_eq!(move_dir(0.0, -1.0, 0.0), 180.0);
    }

    #[test]
    fn set_move_speed_normalizes_virtual_strafe() {
        let v = set_move_speed(0.0, 1.0, 0.0, 1.0);
        assert!(v[0].abs() < 1e-9);
        assert!((v[1] - 1.0).abs() < 1e-9);
        let diag = set_move_speed(0.0, 1.0, 1.0, 1.0);
        assert!((diag[0] - 0.5_f64.sqrt()).abs() < 1e-9);
        assert!((diag[1] - 0.5_f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn burst_stages_advance() {
        let settings = LongJumpSettings::default();
        let mut state = LongJumpState::default();
        assert_eq!(
            burst_step(&settings, &mut state, true, true, false, false, 0.2873, 0.0),
            None
        );
        assert_eq!(state.stage, 1);
        assert!((state.move_speed - 0.2873 * 6.0).abs() < 1e-9);
        assert_eq!(
            burst_step(&settings, &mut state, true, true, false, false, 0.2873, 0.0),
            Some(0.42)
        );
        assert_eq!(state.stage, 2);
    }

    #[test]
    fn glide_uses_tables_in_air() {
        let settings = LongJumpSettings::default();
        let mut state = LongJumpState::default();
        let first = glide_step(&settings, &mut state, 0.0, 1.0, true, false, -0.1).unwrap();
        assert_eq!(state.air_ticks, 1);
        assert!(first.velocity[0].abs() < 1e-9);
        assert!((first.velocity[2] - f64::from(GLIDE_MOTION[0]) * 3.0).abs() < 1e-5);
        assert!(first.velocity[1] < 0.0);
        assert!(!first.disable);
    }
}
