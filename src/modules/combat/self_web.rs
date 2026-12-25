//! SelfWeb's pure decision: whether and where to web yourself.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "self_web";
pub const COBWEB_ID: &str = "minecraft:cobweb";
pub const MODES: [&str; 2] = ["normal", "smart"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfWebSettings {
    pub smart: bool,
    pub range: f64,
    pub double_place: bool,
    pub auto_toggle: bool,
    pub rotate: bool,
}

impl Default for SelfWebSettings {
    fn default() -> Self {
        Self {
            smart: false,
            range: 3.0,
            double_place: false,
            auto_toggle: true,
            rotate: true,
        }
    }
}

impl SelfWebSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            smart: settings.choice("mode").unwrap_or(0) == 1,
            range: settings.number("range").unwrap_or(d.range),
            double_place: settings.toggle("double-place").unwrap_or(d.double_place),
            auto_toggle: settings.toggle("auto-toggle").unwrap_or(d.auto_toggle),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// The cells to fill with cobweb at the player's feet, or empty when a smart check finds
/// no enemy within `range`.
pub fn web_positions(
    settings: &SelfWebSettings,
    feet: [i32; 3],
    nearest_enemy: Option<f64>,
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    if settings.smart && !nearest_enemy.is_some_and(|d| d <= settings.range) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if block_at(feet).is_some_and(|id| place::is_air(&id)) {
        out.push(feet);
    }
    if settings.double_place {
        let above = [feet[0], feet[1] + 1, feet[2]];
        if block_at(above).is_some_and(|id| place::is_air(&id)) {
            out.push(above);
        }
    }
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
            SelfWebSettings::from_settings(settings),
            SelfWebSettings::default()
        );
    }

    #[test]
    fn normal_webs_your_feet_and_head_when_doubled() {
        let settings = SelfWebSettings {
            double_place: true,
            ..SelfWebSettings::default()
        };
        assert_eq!(
            web_positions(&settings, [1, 64, 2], None, |_| Some("minecraft:air".into())),
            vec![[1, 64, 2], [1, 65, 2]]
        );
    }

    #[test]
    fn smart_needs_an_enemy_in_range() {
        let settings = SelfWebSettings {
            smart: true,
            range: 3.0,
            ..SelfWebSettings::default()
        };
        assert!(
            web_positions(&settings, [0, 64, 0], Some(4.0), |_| Some("minecraft:air".into()))
                .is_empty()
        );
        assert_eq!(
            web_positions(&settings, [0, 64, 0], Some(2.0), |_| Some("minecraft:air".into())),
            vec![[0, 64, 0]]
        );
    }
}
