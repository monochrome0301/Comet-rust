//! Freecam's pure state: detached camera movement and its auto-disable rules.

use crate::core::settings::Settings;

pub const MODULE: &str = "freecam";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreecamSettings {
    pub speed: f64,
    pub speed_scroll_sensitivity: f64,
    pub stay_sneaking: bool,
    pub toggle_on_damage: bool,
    pub toggle_on_death: bool,
    pub toggle_on_log: bool,
    pub reload_chunks: bool,
    pub show_hands: bool,
    pub rotate: bool,
    pub static_view: bool,
    pub click_to_path: bool,
    pub double_click: bool,
}

impl Default for FreecamSettings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            speed_scroll_sensitivity: 0.0,
            stay_sneaking: true,
            toggle_on_damage: false,
            toggle_on_death: false,
            toggle_on_log: true,
            reload_chunks: true,
            show_hands: true,
            rotate: false,
            static_view: true,
            click_to_path: false,
            double_click: false,
        }
    }
}

impl FreecamSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            speed: settings.number("speed").unwrap_or(defaults.speed),
            speed_scroll_sensitivity: settings
                .number("speed-scroll-sensitivity")
                .unwrap_or(defaults.speed_scroll_sensitivity),
            stay_sneaking: settings
                .toggle("stay-sneaking")
                .unwrap_or(defaults.stay_sneaking),
            toggle_on_damage: settings
                .toggle("toggle-on-damage")
                .unwrap_or(defaults.toggle_on_damage),
            toggle_on_death: settings
                .toggle("toggle-on-death")
                .unwrap_or(defaults.toggle_on_death),
            toggle_on_log: settings
                .toggle("toggle-on-log")
                .unwrap_or(defaults.toggle_on_log),
            reload_chunks: settings
                .toggle("reload-chunks")
                .unwrap_or(defaults.reload_chunks),
            show_hands: settings.toggle("show-hands").unwrap_or(defaults.show_hands),
            rotate: settings.toggle("rotate").unwrap_or(defaults.rotate),
            static_view: settings.toggle("static").unwrap_or(defaults.static_view),
            click_to_path: settings
                .toggle("click-to-path")
                .unwrap_or(defaults.click_to_path),
            double_click: settings
                .toggle("double-click")
                .unwrap_or(defaults.double_click),
        }
    }

    pub fn should_disable(&self, damaged: bool, died: bool, logged_out: bool) -> bool {
        (damaged && self.toggle_on_damage)
            || (died && self.toggle_on_death)
            || (logged_out && self.toggle_on_log)
    }

    /// Wheel adjustment of the movement speed; no-op when sensitivity is zero.
    pub fn scroll_speed(&self, speed: f64, steps: f32) -> f64 {
        if self.speed_scroll_sensitivity <= 0.0 || steps == 0.0 {
            return speed;
        }
        (speed * (1.0 + steps as f64 * self.speed_scroll_sensitivity * 0.1)).clamp(0.0, 20.0)
    }
}

/// Movement in blocks per tick: `forward`/`strafe` in -1..1, `up` in -1..1.
pub fn movement(forward: f64, strafe: f64, up: f64, yaw: f32, pitch: f32, speed: f64) -> [f64; 3] {
    let yaw = yaw.to_radians() as f64;
    let pitch = pitch.to_radians() as f64;
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let mut dir = [
        -sy * cp * forward - cy * strafe,
        -sp * forward + up,
        cy * cp * forward - sy * strafe,
    ];
    let length = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if length > 1.0 {
        for value in &mut dir {
            *value /= length;
        }
    }
    [dir[0] * speed, dir[1] * speed, dir[2] * speed]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            FreecamSettings::from_settings(settings),
            FreecamSettings::default()
        );
    }

    #[test]
    fn movement_and_toggles_behave() {
        let settings = FreecamSettings::default();
        let mv = movement(1.0, 0.0, 0.0, 0.0, 0.0, 2.0);
        assert!((mv[0]).abs() < 1e-9);
        assert!((mv[1]).abs() < 1e-9);
        assert!((mv[2] - 2.0).abs() < 1e-9);
        let up = movement(0.0, 0.0, 1.0, 0.0, 0.0, 1.0);
        assert_eq!(up, [0.0, 1.0, 0.0]);
        assert_eq!(settings.scroll_speed(1.0, 1.0), 1.0);
        assert!(settings.should_disable(false, false, true));
        assert!(!settings.should_disable(true, false, false));
        let damage = FreecamSettings {
            toggle_on_damage: true,
            ..settings
        };
        assert!(damage.should_disable(true, false, false));
    }
}
