//! EntityControl's pure settings and anti-fly-kick decisions.
// shortcut: no Hooks entry controls a ridden vehicle's motion, so this stays pure logic.
#![allow(dead_code)]

use crate::core::settings::Settings;

pub const MODULE: &str = "entity_control";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityControlSettings {
    pub spoof_saddle: bool,
    pub max_jump: bool,
    pub lock_yaw: bool,
    pub cancel_server_packets: bool,
    pub speed: bool,
    pub horizontal_speed: f64,
    pub only_on_ground: bool,
    pub in_water: bool,
    pub fly: bool,
    pub vertical_speed: f64,
    pub fall_speed: f64,
    pub anti_kick: bool,
    pub delay: i32,
}

impl Default for EntityControlSettings {
    fn default() -> Self {
        Self {
            spoof_saddle: false,
            max_jump: true,
            lock_yaw: true,
            cancel_server_packets: false,
            speed: false,
            horizontal_speed: 10.0,
            only_on_ground: false,
            in_water: true,
            fly: false,
            vertical_speed: 6.0,
            fall_speed: 0.0,
            anti_kick: true,
            delay: 40,
        }
    }
}

impl EntityControlSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            spoof_saddle: settings.toggle("spoof-saddle").unwrap_or(d.spoof_saddle),
            max_jump: settings.toggle("max-jump").unwrap_or(d.max_jump),
            lock_yaw: settings.toggle("lock-yaw").unwrap_or(d.lock_yaw),
            cancel_server_packets: settings
                .toggle("cancel-server-packets")
                .unwrap_or(d.cancel_server_packets),
            speed: settings.toggle("speed").unwrap_or(d.speed),
            horizontal_speed: settings
                .number("horizontal-speed")
                .unwrap_or(d.horizontal_speed),
            only_on_ground: settings
                .toggle("only-on-ground")
                .unwrap_or(d.only_on_ground),
            in_water: settings.toggle("in-water").unwrap_or(d.in_water),
            fly: settings.toggle("fly").unwrap_or(d.fly),
            vertical_speed: settings
                .number("vertical-speed")
                .unwrap_or(d.vertical_speed),
            fall_speed: settings.number("fall-speed").unwrap_or(d.fall_speed),
            anti_kick: settings.toggle("anti-fly-kick").unwrap_or(d.anti_kick),
            delay: settings.number("delay").unwrap_or(d.delay as f64) as i32,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntityControlState {
    pub delay_left: i32,
    pub last_packet_y: f64,
    pub sent_packet: bool,
}

impl Default for EntityControlState {
    fn default() -> Self {
        Self {
            delay_left: 0,
            last_packet_y: f64::MAX,
            sent_packet: false,
        }
    }
}

/// Whether horizontal speed mode applies to the ridden entity.
pub fn speed_applies(
    settings: &EntityControlSettings,
    on_ground: bool,
    is_flying_vehicle: bool,
    in_water: bool,
) -> bool {
    settings.speed
        && (!settings.only_on_ground || on_ground || is_flying_vehicle)
        && (settings.in_water || !in_water)
}

/// The vertical velocity EntityControl writes while flying a mount.
pub fn fly_velocity(
    settings: &EntityControlSettings,
    jump: bool,
    sprint: bool,
) -> f64 {
    if !settings.fly {
        return 0.0;
    }
    let mut y = 0.0;
    if jump {
        y += settings.vertical_speed / 20.0;
    }
    if sprint {
        y -= settings.vertical_speed / 20.0;
    } else {
        y -= settings.fall_speed / 20.0;
    }
    y
}

/// The anti-kick packet Y adjustment: true when the packet should fly down a bit.
pub fn should_fly_down(current_y: f64, last_y: f64) -> bool {
    if current_y >= last_y {
        true
    } else {
        last_y - current_y < 0.03130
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
            EntityControlSettings::from_settings(settings),
            EntityControlSettings::default()
        );
    }

    #[test]
    fn mount_fly_velocity_follows_keys() {
        let settings = EntityControlSettings {
            fly: true,
            ..EntityControlSettings::default()
        };
        assert_eq!(fly_velocity(&settings, true, false), 0.3);
        assert_eq!(fly_velocity(&settings, false, true), -0.3);
        assert_eq!(fly_velocity(&settings, false, false), 0.0);
    }

    #[test]
    fn anti_kick_triggers_when_level_or_small_drop() {
        assert!(should_fly_down(64.0, 64.0));
        assert!(should_fly_down(63.99, 64.0));
        assert!(!should_fly_down(63.0, 64.0));
    }
}
