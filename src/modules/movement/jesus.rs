//! Jesus' pure fluid decisions and ascending counters.

use crate::core::settings::Settings;

pub const MODULE: &str = "jesus";
pub const MODES: [&str; 2] = ["solid", "ignore"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JesusSettings {
    pub powder_snow: bool,
    pub ncp_bypass: bool,
    pub slow_down: bool,
    pub water_mode: usize,
    pub water_dip_if_burning: bool,
    pub water_dip_on_sneak: bool,
    pub water_dip_on_fall: bool,
    pub water_dip_fall_height: i32,
    pub lava_mode: usize,
    pub lava_dip_if_fire_resistant: bool,
    pub lava_dip_on_sneak: bool,
    pub lava_dip_on_fall: bool,
    pub lava_dip_fall_height: i32,
}

impl Default for JesusSettings {
    fn default() -> Self {
        Self {
            powder_snow: true,
            ncp_bypass: false,
            slow_down: false,
            water_mode: 0,
            water_dip_if_burning: true,
            water_dip_on_sneak: true,
            water_dip_on_fall: true,
            water_dip_fall_height: 4,
            lava_mode: 0,
            lava_dip_if_fire_resistant: true,
            lava_dip_on_sneak: true,
            lava_dip_on_fall: true,
            lava_dip_fall_height: 4,
        }
    }
}

impl JesusSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            powder_snow: settings.toggle("powder-snow").unwrap_or(d.powder_snow),
            ncp_bypass: settings.toggle("ncp-bypass").unwrap_or(d.ncp_bypass),
            slow_down: settings.toggle("slow-down").unwrap_or(d.slow_down),
            water_mode: settings.choice("water-mode").unwrap_or(d.water_mode),
            water_dip_if_burning: settings
                .toggle("water-dip-if-burning")
                .unwrap_or(d.water_dip_if_burning),
            water_dip_on_sneak: settings
                .toggle("water-dip-on-sneak")
                .unwrap_or(d.water_dip_on_sneak),
            water_dip_on_fall: settings
                .toggle("water-dip-on-fall")
                .unwrap_or(d.water_dip_on_fall),
            water_dip_fall_height: settings
                .number("water-dip-fall-height")
                .unwrap_or(d.water_dip_fall_height as f64) as i32,
            lava_mode: settings.choice("lava-mode").unwrap_or(d.lava_mode),
            lava_dip_if_fire_resistant: settings
                .toggle("lava-dip-if-resistant")
                .unwrap_or(d.lava_dip_if_fire_resistant),
            lava_dip_on_sneak: settings
                .toggle("lava-dip-on-sneak")
                .unwrap_or(d.lava_dip_on_sneak),
            lava_dip_on_fall: settings
                .toggle("lava-dip-on-fall")
                .unwrap_or(d.lava_dip_on_fall),
            lava_dip_fall_height: settings
                .number("lava-dip-fall-height")
                .unwrap_or(d.lava_dip_fall_height as f64) as i32,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JesusState {
    pub ascending: i32,
    pub swimming_ticks: i32,
}

impl Default for JesusState {
    fn default() -> Self {
        Self {
            ascending: 10,
            swimming_ticks: 0,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn water_solid(
    settings: &JesusSettings,
    spectator: bool,
    flying: bool,
    in_boat: bool,
    flight_active: bool,
    on_fire: bool,
    sneak: bool,
    fall_distance: f64,
) -> bool {
    if spectator || flying || in_boat || flight_active {
        return false;
    }
    if settings.water_dip_if_burning && on_fire {
        return false;
    }
    if settings.water_dip_on_sneak && sneak {
        return false;
    }
    if settings.water_dip_on_fall && fall_distance > f64::from(settings.water_dip_fall_height) {
        return false;
    }
    settings.water_mode == 0
}

#[allow(clippy::too_many_arguments)]
pub fn lava_solid(
    settings: &JesusSettings,
    spectator: bool,
    flying: bool,
    on_strider: bool,
    has_fire_resistance: bool,
    short_fire_resistance: bool,
    sneak: bool,
    fall_distance: f64,
) -> bool {
    if spectator || flying || on_strider {
        return false;
    }
    let dangerous = !settings.lava_dip_if_fire_resistant
        || !has_fire_resistance
        || short_fire_resistance;
    if dangerous && settings.lava_mode == 0 {
        return true;
    }
    if settings.lava_dip_on_sneak && sneak {
        return false;
    }
    if settings.lava_dip_on_fall && fall_distance > f64::from(settings.lava_dip_fall_height) {
        return false;
    }
    settings.lava_mode == 0
}

/// The next `ascending` counter and Y velocity override for the surface walk.
/// `None` leaves Y velocity alone.
pub fn ascending_step(
    state: &mut JesusState,
    in_liquid: bool,
    block_below_liquid: bool,
) -> Option<f64> {
    if in_liquid {
        state.ascending = 0;
        return Some(0.11);
    }
    let out = if state.ascending == 0 {
        Some(0.11)
    } else if state.ascending == 1 && block_below_liquid {
        Some(0.0)
    } else {
        None
    };
    state.ascending += 1;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            JesusSettings::from_settings(settings),
            JesusSettings::default()
        );
    }

    #[test]
    fn water_solid_respects_dips() {
        let settings = JesusSettings::default();
        assert!(water_solid(
            &settings, false, false, false, false, false, false, 0.0
        ));
        assert!(!water_solid(
            &settings, false, false, false, false, true, false, 0.0
        ));
        assert!(!water_solid(
            &settings, false, false, false, false, false, false, 5.0
        ));
        assert!(!water_solid(
            &settings, false, false, false, true, false, false, 0.0
        ));
    }

    #[test]
    fn climbing_ascends_while_on_surface() {
        let mut state = JesusState {
            ascending: 0,
            ..JesusState::default()
        };
        assert_eq!(ascending_step(&mut state, false, true), Some(0.11));
        assert_eq!(ascending_step(&mut state, false, true), Some(0.0));
        assert_eq!(ascending_step(&mut state, false, true), None);
        assert_eq!(ascending_step(&mut state, true, true), Some(0.11));
        assert_eq!(state.ascending, 0);
    }
}
