//! FreeLook's pure state: independent camera rotation for third person.

use crate::core::settings::Settings;

pub const MODULE: &str = "free_look";
pub const MODES: [&str; 2] = ["player", "camera"];
pub const MOUSE_GAIN: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeLookSettings {
    pub mode: usize,
    pub toggle_perspective: bool,
    pub camera_sensitivity: f64,
    pub arrows_control_opposite: bool,
    pub arrow_speed: f64,
}

impl Default for FreeLookSettings {
    fn default() -> Self {
        Self {
            mode: 0,
            toggle_perspective: true,
            camera_sensitivity: 8.0,
            arrows_control_opposite: true,
            arrow_speed: 4.0,
        }
    }
}

impl FreeLookSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(defaults.mode),
            toggle_perspective: settings
                .toggle("toggle-perspective")
                .unwrap_or(defaults.toggle_perspective),
            camera_sensitivity: settings
                .number("camera-sensitivity")
                .unwrap_or(defaults.camera_sensitivity),
            arrows_control_opposite: settings
                .toggle("arrows-control-opposite")
                .unwrap_or(defaults.arrows_control_opposite),
            arrow_speed: settings
                .number("arrow-speed")
                .unwrap_or(defaults.arrow_speed),
        }
    }

    /// Player mode rotates the view while the body keeps facing; camera mode is
    /// the opposite.
    pub fn rotates_camera(&self) -> bool {
        self.mode == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeLookState {
    pub camera_yaw: f32,
    pub camera_pitch: f32,
}

impl FreeLookState {
    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            camera_yaw: yaw,
            camera_pitch: pitch.clamp(-90.0, 90.0),
        }
    }

    pub fn mouse(&mut self, delta_x: f32, delta_y: f32, sensitivity: f64) {
        let gain = MOUSE_GAIN * sensitivity as f32;
        self.camera_yaw += delta_x * gain;
        self.camera_pitch = (self.camera_pitch + delta_y * gain).clamp(-90.0, 90.0);
    }

    /// Arrow-key rotation per tick (`arrow_speed` degrees), in order
    /// `(left, right, up, down)`. Returns the delta to apply to the controlled
    /// rotation, or `None` when no arrow is held.
    pub fn arrows(
        &mut self,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        settings: &FreeLookSettings,
        camera_controlled: bool,
    ) -> Option<(f32, f32)> {
        if !(left || right || up || down) || settings.arrow_speed <= 0.0 {
            return None;
        }
        let step = settings.arrow_speed as f32;
        let dyaw = if left { -step } else { 0.0 } + if right { step } else { 0.0 };
        let dpitch = if up { -step } else { 0.0 } + if down { step } else { 0.0 };
        if camera_controlled {
            self.camera_yaw += dyaw;
            self.camera_pitch = (self.camera_pitch + dpitch).clamp(-90.0, 90.0);
            None
        } else {
            Some((dyaw, dpitch))
        }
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
            FreeLookSettings::from_settings(settings),
            FreeLookSettings::default()
        );
        assert!(FreeLookSettings::default().rotates_camera());
    }

    #[test]
    fn mouse_and_arrows_rotate_the_right_target() {
        let settings = FreeLookSettings::default();
        let mut state = FreeLookState::new(10.0, 0.0);
        state.mouse(2.0, 100.0, 8.0);
        assert!((state.camera_yaw - 12.4).abs() < 1e-4);
        assert_eq!(state.camera_pitch, 90.0);
        assert_eq!(
            state.arrows(true, false, false, false, &settings, false),
            Some((-4.0, 0.0))
        );
        assert!(state.arrows(true, false, false, false, &settings, true).is_none());
        assert!((state.camera_yaw - 8.4).abs() < 1e-4);
    }
}
