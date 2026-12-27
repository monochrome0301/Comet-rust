//! Slippy's pure settings and friction selection.
//!
//! The block lists are list settings in Meteor; here their default empty
//! state is represented by a `listed` argument on each lookup.
// shortcut: friction is only a BlockPart hook, not reachable from Hooks; logic stays pure.
#![allow(dead_code)]

use crate::core::settings::Settings;

pub const MODULE: &str = "slippy";
pub const LIST_MODES: [&str; 2] = ["blacklist", "whitelist"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlippySettings {
    pub friction: f64,
    pub list_mode: usize,
}

impl Default for SlippySettings {
    fn default() -> Self {
        Self {
            friction: 1.0,
            list_mode: 0,
        }
    }
}

impl SlippySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            friction: settings.number("friction").unwrap_or(d.friction),
            list_mode: settings.choice("list-mode").unwrap_or(d.list_mode),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlippyState;

/// Friction for a block; `listed` says whether the block is in the configured list.
pub fn friction_for(settings: &SlippySettings, base: f32, listed: bool) -> f32 {
    let use_override = match settings.list_mode {
        0 => !listed,
        _ => listed,
    };
    if use_override {
        settings.friction as f32
    } else {
        base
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
            SlippySettings::from_settings(settings),
            SlippySettings::default()
        );
    }

    #[test]
    fn blacklist_and_whitelist_select_friction() {
        let blacklist = SlippySettings::default();
        assert_eq!(friction_for(&blacklist, 0.6, false), 1.0);
        assert_eq!(friction_for(&blacklist, 0.6, true), 0.6);
        let whitelist = SlippySettings {
            list_mode: 1,
            ..SlippySettings::default()
        };
        assert_eq!(friction_for(&whitelist, 0.6, true), 1.0);
        assert_eq!(friction_for(&whitelist, 0.6, false), 0.6);
    }
}
