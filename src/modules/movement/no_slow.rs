//! NoSlow's pure settings and slowdown selection.

use crate::core::settings::Settings;

pub const MODULE: &str = "no_slow";
pub const WEB_MODES: [&str; 3] = ["vanilla", "timer", "none"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoSlowSettings {
    pub items: bool,
    pub web: usize,
    pub web_timer: f64,
    pub honey_block: bool,
    pub soul_sand: bool,
    pub slime_block: bool,
    pub berry_bush: bool,
    pub air_strict: bool,
    pub fluid_drag: bool,
    pub sneaking: bool,
    pub hunger: bool,
    pub slowness: bool,
}

impl Default for NoSlowSettings {
    fn default() -> Self {
        Self {
            items: true,
            web: 0,
            web_timer: 10.0,
            honey_block: true,
            soul_sand: true,
            slime_block: true,
            berry_bush: true,
            air_strict: false,
            fluid_drag: false,
            sneaking: false,
            hunger: false,
            slowness: false,
        }
    }
}

impl NoSlowSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            items: settings.toggle("items").unwrap_or(d.items),
            web: settings.choice("web").unwrap_or(d.web),
            web_timer: settings.number("web-timer").unwrap_or(d.web_timer),
            honey_block: settings.toggle("honey-block").unwrap_or(d.honey_block),
            soul_sand: settings.toggle("soul-sand").unwrap_or(d.soul_sand),
            slime_block: settings.toggle("slime-block").unwrap_or(d.slime_block),
            berry_bush: settings.toggle("berry-bush").unwrap_or(d.berry_bush),
            air_strict: settings.toggle("air-strict").unwrap_or(d.air_strict),
            fluid_drag: settings.toggle("fluid-drag").unwrap_or(d.fluid_drag),
            sneaking: settings.toggle("sneaking").unwrap_or(d.sneaking),
            hunger: settings.toggle("hunger").unwrap_or(d.hunger),
            slowness: settings.toggle("slowness").unwrap_or(d.slowness),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoSlowState {
    pub timer_overridden: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlowFlags {
    pub using_item: bool,
    pub in_web: bool,
    pub on_honey: bool,
    pub on_soul_sand: bool,
    pub on_slime: bool,
    pub in_berry_bush: bool,
    pub in_fluid: bool,
    pub sneaking: bool,
    pub hungry: bool,
    pub has_slowness: bool,
    pub on_ground: bool,
}

/// Whether a slowdown that NoSlow is configured to bypass is active.
pub fn bypass_active(settings: &NoSlowSettings, flags: &SlowFlags) -> bool {
    let items = settings.items && flags.using_item && (!settings.air_strict || !flags.on_ground);
    let web = flags.in_web && settings.web != 2;
    let honey = settings.honey_block && flags.on_honey;
    let soul_sand = settings.soul_sand && flags.on_soul_sand;
    let slime = settings.slime_block && flags.on_slime;
    let berry = settings.berry_bush && flags.in_berry_bush;
    let fluid = settings.fluid_drag && flags.in_fluid;
    let sneaking = settings.sneaking && flags.sneaking;
    let hunger = settings.hunger && flags.hungry;
    let slowness = settings.slowness && flags.has_slowness;
    items
        || web
        || honey
        || soul_sand
        || slime
        || berry
        || fluid
        || sneaking
        || hunger
        || slowness
}

/// Horizontal speed in blocks per tick to restore while a slowdown is bypassed.
pub fn bypass_speed(sprinting: bool) -> f64 {
    if sprinting {
        0.13
    } else {
        0.1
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
            NoSlowSettings::from_settings(settings),
            NoSlowSettings::default()
        );
    }

    #[test]
    fn item_bypass_respects_air_strict() {
        let mut settings = NoSlowSettings::default();
        let flags = SlowFlags {
            using_item: true,
            on_ground: true,
            ..SlowFlags::default()
        };
        assert!(bypass_active(&settings, &flags));
        settings.air_strict = true;
        assert!(!bypass_active(&settings, &flags));
        assert!(bypass_active(
            &settings,
            &SlowFlags {
                on_ground: false,
                ..flags
            }
        ));
    }

    #[test]
    fn web_none_does_not_bypass() {
        let settings = NoSlowSettings {
            web: 2,
            items: false,
            honey_block: false,
            soul_sand: false,
            slime_block: false,
            berry_bush: false,
            ..NoSlowSettings::default()
        };
        let flags = SlowFlags {
            in_web: true,
            ..SlowFlags::default()
        };
        assert!(!bypass_active(&settings, &flags));
    }
}
