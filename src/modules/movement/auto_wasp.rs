//! AutoWasp's pure logic: elytra chase velocity toward a target.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_wasp";
pub const ACTIONS: [&str; 3] = ["toggle", "choose_new_target", "disconnect"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoWaspSettings {
    pub horizontal_speed: f64,
    pub vertical_speed: f64,
    pub avoid_landing: bool,
    pub predict_movement: bool,
    pub only_friends: bool,
    pub action: usize,
    pub offset: [f64; 3],
}

impl Default for AutoWaspSettings {
    fn default() -> Self {
        Self {
            horizontal_speed: 2.0,
            vertical_speed: 3.0,
            avoid_landing: true,
            predict_movement: true,
            only_friends: false,
            action: 0,
            offset: [0.0, 0.0, 0.0],
        }
    }
}

impl AutoWaspSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            horizontal_speed: settings
                .number("horizontal-speed")
                .unwrap_or(d.horizontal_speed),
            vertical_speed: settings
                .number("vertical-speed")
                .unwrap_or(d.vertical_speed),
            avoid_landing: settings
                .toggle("avoid-landing")
                .unwrap_or(d.avoid_landing),
            predict_movement: settings
                .toggle("predict-movement")
                .unwrap_or(d.predict_movement),
            only_friends: settings.toggle("only-friends").unwrap_or(d.only_friends),
            action: settings
                .choice("action-on-target-loss")
                .unwrap_or(d.action),
            offset: [
                settings.number("offset-x").unwrap_or(d.offset[0]),
                settings.number("offset-y").unwrap_or(d.offset[1]),
                settings.number("offset-z").unwrap_or(d.offset[2]),
            ],
        }
    }
}

/// Raises a target above a block it would land on within a quarter block.
pub fn avoid_landing(
    target: [f64; 3],
    half_width: f64,
    block_at: impl Fn([i32; 3]) -> Option<bool>,
) -> [f64; 3] {
    for (dx, dz) in [
        (half_width, half_width),
        (half_width, -half_width),
        (-half_width, half_width),
        (-half_width, -half_width),
    ] {
        let x = (target[0] + dx).floor() as i32;
        let z = (target[2] + dz).floor() as i32;
        let y = target[1].floor() as i32 - 1;
        if block_at([x, y, z]).unwrap_or(false) && (target[1] - (y as f64 + 1.0)).abs() <= 0.25 {
            return [target[0], y as f64 + 1.25, target[2]];
        }
    }
    target
}

/// The velocity that moves from `pos` toward `target`, clamped per axis.
pub fn wasp_velocity(
    settings: &AutoWaspSettings,
    pos: [f64; 3],
    target: [f64; 3],
) -> [f64; 3] {
    let dx = target[0] - pos[0];
    let dy = target[1] - pos[1];
    let dz = target[2] - pos[2];
    let ax = dx.abs();
    let az = dz.abs();
    let mut x = 0.0;
    let mut y = 0.0;
    let mut z = 0.0;
    let diag = if ax > 1.0e-5 && az > 1.0e-5 {
        1.0 / (ax * ax + az * az).sqrt()
    } else {
        0.0
    };
    if ax > 1.0e-5 {
        x = if ax < settings.horizontal_speed {
            dx
        } else {
            settings.horizontal_speed * dx.signum()
        };
        if diag != 0.0 {
            x *= ax * diag;
        }
    }
    if az > 1.0e-5 {
        z = if az < settings.horizontal_speed {
            dz
        } else {
            settings.horizontal_speed * dz.signum()
        };
        if diag != 0.0 {
            z *= az * diag;
        }
    }
    if dy.abs() > 0.5e-5 {
        y = if dy.abs() < settings.vertical_speed {
            dy
        } else {
            settings.vertical_speed * dy.signum()
        };
    }
    [x, y, z]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoWaspSettings::from_settings(settings),
            AutoWaspSettings::default()
        );
    }

    #[test]
    fn clamps_speed_and_diagonal() {
        let settings = AutoWaspSettings::default();
        let v = wasp_velocity(&settings, [0.0; 3], [10.0, 10.0, 10.0]);
        assert!((v[0].abs() - 2.0 / 2.0_f64.sqrt()).abs() < 1e-6);
        assert!((v[2].abs() - 2.0 / 2.0_f64.sqrt()).abs() < 1e-6);
        assert_eq!(v[1], 3.0);
        let near = wasp_velocity(&settings, [0.0; 3], [0.5, -0.2, 0.0]);
        assert_eq!(near, [0.5, -0.2, 0.0]);
    }

    #[test]
    fn avoids_landing_on_ground_block() {
        let raised = avoid_landing([0.5, 64.0, 0.5], 0.3, |p| Some(p[1] == 63));
        assert!((raised[1] - 64.25).abs() < 1e-9);
    }
}
