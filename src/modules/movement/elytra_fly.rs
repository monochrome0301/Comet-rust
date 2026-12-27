//! ElytraFly's pure settings, flight velocity math and flight-mode helpers.

use crate::core::settings::Settings;

pub const MODULE: &str = "elytra_fly";
pub const MODES: [&str; 4] = ["vanilla", "packet", "pitch40", "bounce"];
pub const CHEST_SWAPS: [&str; 3] = ["always", "never", "wait_for_ground"];
pub const YAW_LOCK_MODES: [&str; 3] = ["smart", "simple", "none"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElytraFlySettings {
    pub mode: usize,
    pub auto_take_off: bool,
    pub fall_multiplier: f64,
    pub horizontal_speed: f64,
    pub vertical_speed: f64,
    pub acceleration: bool,
    pub acceleration_step: f64,
    pub acceleration_min: f64,
    pub stop_in_water: bool,
    pub dont_go_into_unloaded_chunks: bool,
    pub auto_hover: bool,
    pub no_crash: bool,
    pub crash_look_ahead: i32,
    pub insta_drop: bool,
    pub pitch40_lower_bounds: f64,
    pub pitch40_upper_bounds: f64,
    pub pitch40_rotation_speed_up: f64,
    pub pitch40_rotation_speed_down: f64,
    pub auto_jump: bool,
    pub yaw_lock_mode: usize,
    pub yaw: f64,
    pub lock_pitch: bool,
    pub pitch: f64,
    pub restart: bool,
    pub restart_delay: i32,
    pub sprint: bool,
    pub manual_takeoff: bool,
    pub replace: bool,
    pub replace_durability: i32,
    pub chest_swap: usize,
    pub auto_replenish: bool,
    pub replenish_slot: i32,
    pub auto_pilot: bool,
    pub use_fireworks: bool,
    pub auto_pilot_firework_delay: f64,
    pub auto_pilot_minimum_height: f64,
}

impl Default for ElytraFlySettings {
    fn default() -> Self {
        Self {
            mode: 0,
            auto_take_off: false,
            fall_multiplier: 0.01,
            horizontal_speed: 1.0,
            vertical_speed: 1.0,
            acceleration: false,
            acceleration_step: 1.0,
            acceleration_min: 0.0,
            stop_in_water: true,
            dont_go_into_unloaded_chunks: true,
            auto_hover: false,
            no_crash: false,
            crash_look_ahead: 5,
            insta_drop: false,
            pitch40_lower_bounds: 180.0,
            pitch40_upper_bounds: 220.0,
            pitch40_rotation_speed_up: 5.45,
            pitch40_rotation_speed_down: 0.90,
            auto_jump: true,
            yaw_lock_mode: 0,
            yaw: 0.0,
            lock_pitch: true,
            pitch: 85.0,
            restart: true,
            restart_delay: 7,
            sprint: true,
            manual_takeoff: false,
            replace: false,
            replace_durability: 2,
            chest_swap: 1,
            auto_replenish: false,
            replenish_slot: 9,
            auto_pilot: false,
            use_fireworks: false,
            auto_pilot_firework_delay: 8.0,
            auto_pilot_minimum_height: 120.0,
        }
    }
}

impl ElytraFlySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            auto_take_off: settings
                .toggle("auto-take-off")
                .unwrap_or(d.auto_take_off),
            fall_multiplier: settings
                .number("fall-multiplier")
                .unwrap_or(d.fall_multiplier),
            horizontal_speed: settings
                .number("horizontal-speed")
                .unwrap_or(d.horizontal_speed),
            vertical_speed: settings
                .number("vertical-speed")
                .unwrap_or(d.vertical_speed),
            acceleration: settings.toggle("acceleration").unwrap_or(d.acceleration),
            acceleration_step: settings
                .number("acceleration-step")
                .unwrap_or(d.acceleration_step),
            acceleration_min: settings
                .number("acceleration-start")
                .unwrap_or(d.acceleration_min),
            stop_in_water: settings
                .toggle("stop-in-water")
                .unwrap_or(d.stop_in_water),
            dont_go_into_unloaded_chunks: settings
                .toggle("no-unloaded-chunks")
                .unwrap_or(d.dont_go_into_unloaded_chunks),
            auto_hover: settings.toggle("auto-hover").unwrap_or(d.auto_hover),
            no_crash: settings.toggle("no-crash").unwrap_or(d.no_crash),
            crash_look_ahead: settings
                .number("crash-look-ahead")
                .unwrap_or(d.crash_look_ahead as f64) as i32,
            insta_drop: settings.toggle("insta-drop").unwrap_or(d.insta_drop),
            pitch40_lower_bounds: settings
                .number("pitch40-lower-bounds")
                .unwrap_or(d.pitch40_lower_bounds),
            pitch40_upper_bounds: settings
                .number("pitch40-upper-bounds")
                .unwrap_or(d.pitch40_upper_bounds),
            pitch40_rotation_speed_up: settings
                .number("pitch40-rotate-speed-up")
                .unwrap_or(d.pitch40_rotation_speed_up),
            pitch40_rotation_speed_down: settings
                .number("pitch40-rotate-speed-down")
                .unwrap_or(d.pitch40_rotation_speed_down),
            auto_jump: settings.toggle("auto-jump").unwrap_or(d.auto_jump),
            yaw_lock_mode: settings.choice("yaw-lock").unwrap_or(d.yaw_lock_mode),
            yaw: settings.number("yaw").unwrap_or(d.yaw),
            lock_pitch: settings.toggle("pitch-lock").unwrap_or(d.lock_pitch),
            pitch: settings.number("pitch").unwrap_or(d.pitch),
            restart: settings.toggle("restart").unwrap_or(d.restart),
            restart_delay: settings
                .number("restart-delay")
                .unwrap_or(d.restart_delay as f64) as i32,
            sprint: settings
                .toggle("sprint-constantly")
                .unwrap_or(d.sprint),
            manual_takeoff: settings
                .toggle("manual-takeoff")
                .unwrap_or(d.manual_takeoff),
            replace: settings
                .toggle("elytra-replace")
                .unwrap_or(d.replace),
            replace_durability: settings
                .number("replace-durability")
                .unwrap_or(d.replace_durability as f64) as i32,
            chest_swap: settings.choice("chest-swap").unwrap_or(d.chest_swap),
            auto_replenish: settings
                .toggle("replenish-fireworks")
                .unwrap_or(d.auto_replenish),
            replenish_slot: settings
                .number("replenish-slot")
                .unwrap_or(d.replenish_slot as f64) as i32,
            auto_pilot: settings.toggle("auto-pilot").unwrap_or(d.auto_pilot),
            use_fireworks: settings
                .toggle("use-fireworks")
                .unwrap_or(d.use_fireworks),
            auto_pilot_firework_delay: settings
                .number("firework-delay")
                .unwrap_or(d.auto_pilot_firework_delay),
            auto_pilot_minimum_height: settings
                .number("minimum-height")
                .unwrap_or(d.auto_pilot_minimum_height),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ElytraFlyState {
    pub last_jump_pressed: bool,
    pub increment_jump_timer: bool,
    pub last_forward_pressed: bool,
    pub jump_timer: i32,
    pub vel_x: f64,
    pub vel_y: f64,
    pub vel_z: f64,
    pub ticks_left: f64,
    pub acceleration: f64,
    pub pitch40_pitching_down: bool,
    pub pitch40_pitch: f32,
    pub bounce_rubberbanded: bool,
    pub bounce_tick_delay: i32,
}

impl Default for ElytraFlyState {
    fn default() -> Self {
        Self {
            last_jump_pressed: false,
            increment_jump_timer: false,
            last_forward_pressed: false,
            jump_timer: 0,
            vel_x: 0.0,
            vel_y: 0.0,
            vel_z: 0.0,
            ticks_left: 0.0,
            acceleration: 0.0,
            pitch40_pitching_down: true,
            pitch40_pitch: 37.72,
            bounce_rubberbanded: false,
            bounce_tick_delay: 7,
        }
    }
}

impl ElytraFlyState {
    pub fn reset_mode_state(&mut self) {
        self.last_jump_pressed = false;
        self.increment_jump_timer = false;
        self.last_forward_pressed = false;
        self.jump_timer = 0;
        self.vel_x = 0.0;
        self.vel_y = 0.0;
        self.vel_z = 0.0;
        self.ticks_left = 0.0;
        self.acceleration = 0.0;
    }

    pub fn set_velocity(&mut self, velocity: [f64; 3]) {
        self.vel_x = velocity[0];
        self.vel_y = velocity[1];
        self.vel_z = velocity[2];
    }

    pub fn velocity(&self) -> [f64; 3] {
        [self.vel_x, self.vel_y, self.vel_z]
    }
}

/// Runs Meteor's takeoff timer; true when a takeoff has to be sent this tick.
pub fn auto_takeoff(
    settings: &ElytraFlySettings,
    state: &mut ElytraFlyState,
    fall_flying: bool,
    jump_pressed: bool,
) -> bool {
    if state.increment_jump_timer {
        state.jump_timer += 1;
    }
    let enabled = (settings.auto_take_off && settings.mode != 2 && settings.mode != 3)
        || (!settings.manual_takeoff && settings.mode == 3);
    let mut takeoff = false;
    if enabled && jump_pressed {
        if !state.last_jump_pressed && !fall_flying {
            state.jump_timer = 0;
            state.increment_jump_timer = true;
        }
        if state.jump_timer >= 8 {
            state.jump_timer = 0;
            state.increment_jump_timer = false;
            takeoff = true;
        }
    }
    state.last_jump_pressed = jump_pressed;
    takeoff
}

/// Adds forward/back/left/right controls to the horizontal flight velocity.
pub fn handle_horizontal_speed(
    settings: &ElytraFlySettings,
    state: &mut ElytraFlyState,
    yaw: f32,
    forward_key: bool,
    backward_key: bool,
    left_key: bool,
    right_key: bool,
) {
    let forward = crate::modules::movement::yaw_axes(yaw).0;
    let right = crate::modules::movement::yaw_axes(yaw).1;
    let speed = if settings.acceleration {
        state.acceleration
    } else {
        settings.horizontal_speed
    };
    let mut a = false;
    let mut b = false;
    if forward_key {
        state.vel_x += forward[0] * speed * 10.0;
        state.vel_z += forward[2] * speed * 10.0;
        a = true;
    } else if backward_key {
        state.vel_x -= forward[0] * speed * 10.0;
        state.vel_z -= forward[2] * speed * 10.0;
        a = true;
    }
    if right_key {
        state.vel_x += right[0] * speed * 10.0;
        state.vel_z += right[2] * speed * 10.0;
        b = true;
    } else if left_key {
        state.vel_x -= right[0] * speed * 10.0;
        state.vel_z -= right[2] * speed * 10.0;
        b = true;
    }
    if a && b {
        let diagonal = 1.0 / 2.0_f64.sqrt();
        state.vel_x *= diagonal;
        state.vel_z *= diagonal;
    }
}

/// Applies vertical controls and the fall multiplier as Meteor does.
pub fn handle_vertical_speed(
    settings: &ElytraFlySettings,
    state: &mut ElytraFlyState,
    jump_key: bool,
    shift_key: bool,
) {
    if state.vel_y < 0.0 {
        state.vel_y *= settings.fall_multiplier;
    } else if state.vel_y > 0.0 {
        state.vel_y = 0.0;
    }
    if jump_key {
        state.vel_y += 0.5 * settings.vertical_speed;
    } else if shift_key {
        state.vel_y -= 0.5 * settings.vertical_speed;
    }
}

/// Advances the acceleration ramp.
pub fn handle_acceleration(
    settings: &ElytraFlySettings,
    state: &mut ElytraFlyState,
    moving: bool,
) {
    if settings.acceleration {
        if !moving {
            state.acceleration = 0.0;
        }
        state.acceleration = (state.acceleration
            + settings.acceleration_min
            + settings.acceleration_step * 0.1)
            .min(settings.horizontal_speed);
    } else {
        state.acceleration = 0.0;
    }
}

/// Bounce-mode yaw lock.
pub fn bounce_yaw(settings: &ElytraFlySettings, current_yaw: f32) -> f32 {
    match settings.yaw_lock_mode {
        0 => ((current_yaw + 1.0) / 45.0).round() * 45.0,
        1 => settings.yaw as f32,
        _ => current_yaw,
    }
}

/// Advances Pitch40's pitch control; returns the new pitch in degrees.
pub fn pitch40_step(
    settings: &ElytraFlySettings,
    state: &mut ElytraFlyState,
    y: f64,
    rand_up: f32,
    rand_down: f32,
) -> f32 {
    if state.pitch40_pitching_down && y <= settings.pitch40_lower_bounds {
        state.pitch40_pitching_down = false;
    } else if !state.pitch40_pitching_down && y >= settings.pitch40_upper_bounds {
        state.pitch40_pitching_down = true;
    }
    if !state.pitch40_pitching_down {
        let speed = settings.pitch40_rotation_speed_up as f32;
        state.pitch40_pitch -= speed + (rand_up - 0.5);
        if state.pitch40_pitch < -54.77 {
            state.pitch40_pitch = -54.77;
            state.pitch40_pitching_down = true;
        }
    } else if state.pitch40_pitch < 37.72 {
        let speed = settings.pitch40_rotation_speed_down as f32;
        state.pitch40_pitch += speed + 0.5 * (rand_down - 0.5);
    }
    state.pitch40_pitch
}

/// Bounce mode's start-condition check (no flight abilities, passenger, climb or liquid).
pub fn bounce_conditions(
    abilities_flying: bool,
    passenger: bool,
    climbing: bool,
    in_water: bool,
    levitation: bool,
) -> bool {
    !abilities_flying && !passenger && !climbing && !in_water && !levitation
}

/// Auto-hover vertical override while holding shift over a ledge/block.
pub fn auto_hover_y(under_collidable: bool, under2_collidable: bool) -> Option<f64> {
    if under_collidable {
        Some(-0.03)
    } else if under2_collidable {
        Some(-0.1)
    } else {
        None
    }
}

/// Whether Pitch40's start height requirements are met.
pub fn pitch40_start_allowed(settings: &ElytraFlySettings, y: f64) -> bool {
    y >= settings.pitch40_upper_bounds && y - 40.0 >= settings.pitch40_lower_bounds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            ElytraFlySettings::from_settings(settings),
            ElytraFlySettings::default()
        );
    }

    #[test]
    fn auto_takeoff_waits_eight_ticks() {
        let settings = ElytraFlySettings {
            auto_take_off: true,
            ..ElytraFlySettings::default()
        };
        let mut state = ElytraFlyState::default();
        let mut took_off = false;
        for _ in 0..10 {
            took_off |= auto_takeoff(&settings, &mut state, false, true);
        }
        assert!(took_off);
    }

    #[test]
    fn horizontal_speed_normalizes_diagonals() {
        let settings = ElytraFlySettings::default();
        let mut state = ElytraFlyState::default();
        handle_horizontal_speed(&settings, &mut state, 0.0, true, false, false, false);
        assert!(state.vel_x.abs() < 1e-9);
        assert!((state.vel_z - 10.0).abs() < 1e-9);
        let mut diagonal = ElytraFlyState::default();
        handle_horizontal_speed(&settings, &mut diagonal, 0.0, true, false, false, true);
        assert!((diagonal.vel_x + 10.0 / 2.0_f64.sqrt()).abs() < 1e-9);
        assert!((diagonal.vel_z - 10.0 / 2.0_f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn vertical_speed_applies_fall_multiplier() {
        let settings = ElytraFlySettings::default();
        let mut state = ElytraFlyState {
            vel_y: -1.0,
            ..ElytraFlyState::default()
        };
        handle_vertical_speed(&settings, &mut state, false, false);
        assert!((state.vel_y + 0.01).abs() < 1e-9);
        let mut up = ElytraFlyState {
            vel_y: 1.0,
            ..ElytraFlyState::default()
        };
        handle_vertical_speed(&settings, &mut up, true, false);
        assert_eq!(up.vel_y, 0.5);
    }

    #[test]
    fn bounce_yaw_modes() {
        let mut settings = ElytraFlySettings::default();
        assert_eq!(bounce_yaw(&settings, 50.0), 45.0);
        settings.yaw_lock_mode = 1;
        settings.yaw = 12.0;
        assert_eq!(bounce_yaw(&settings, 50.0), 12.0);
        settings.yaw_lock_mode = 2;
        assert_eq!(bounce_yaw(&settings, 50.0), 50.0);
    }

    #[test]
    fn pitch40_clamps_and_switches_direction() {
        let settings = ElytraFlySettings::default();
        let mut state = ElytraFlyState::default();
        for _ in 0..100 {
            pitch40_step(&settings, &mut state, 150.0, 0.5, 0.5);
        }
        assert_eq!(state.pitch40_pitch, -54.77);
        assert!(state.pitch40_pitching_down);
        for _ in 0..1000 {
            pitch40_step(&settings, &mut state, 250.0, 0.5, 0.5);
        }
        assert!(state.pitch40_pitch > 30.0 && state.pitch40_pitch < 40.0);
    }

    #[test]
    fn auto_hover_values() {
        assert_eq!(auto_hover_y(true, true), Some(-0.03));
        assert_eq!(auto_hover_y(false, true), Some(-0.1));
        assert_eq!(auto_hover_y(false, false), None);
        assert!(!pitch40_start_allowed(
            &ElytraFlySettings::default(),
            200.0
        ));
        assert!(pitch40_start_allowed(
            &ElytraFlySettings::default(),
            220.0
        ));
    }
}
