//! Criticals' pure decision: whether an attack should be a critical hit.

use crate::core::settings::Settings;

pub const MODULE: &str = "criticals";
pub const MODES: [&str; 6] = ["none", "packet", "updated_ncp", "old_ncp", "jump", "mini_jump"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CriticalsSettings {
    pub mode: usize,
    pub only_killaura: bool,
    pub smash_attack: bool,
    pub additional_height: f64,
}

impl Default for CriticalsSettings {
    fn default() -> Self {
        Self {
            mode: 1,
            only_killaura: false,
            smash_attack: true,
            additional_height: 0.0,
        }
    }
}

impl CriticalsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            mode: settings.choice("mode").unwrap_or(d.mode),
            only_killaura: settings.toggle("only-killaura").unwrap_or(d.only_killaura),
            smash_attack: settings.toggle("smash-attack").unwrap_or(d.smash_attack),
            additional_height: settings.number("additional-height").unwrap_or(d.additional_height),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CritInput {
    pub on_ground: bool,
    pub in_water: bool,
    pub in_lava: bool,
    pub on_climbable: bool,
    pub in_cobweb: bool,
    pub holding_mace: bool,
    pub fall_flying: bool,
    pub target_living: bool,
}

/// Whether the next attack should spoof a fall. Jump-based modes need real air and skip
/// cobwebs; packet modes skip water, lava and climbable blocks.
pub fn should_crit(settings: &CriticalsSettings, input: &CritInput) -> bool {
    if settings.mode == 0 || !input.target_living {
        return false;
    }
    if settings.mode >= 4 && input.in_cobweb {
        return false;
    }
    if input.on_ground || input.in_water || input.in_lava || input.on_climbable {
        return false;
    }
    if input.holding_mace && settings.smash_attack {
        return !input.fall_flying;
    }
    true
}

/// How high the client spoofs its Y position for each mode.
pub fn spoof_height(settings: &CriticalsSettings) -> f64 {
    match settings.mode {
        0 => 0.0,
        1 => 0.0625,
        2 => 0.000_000_8,
        3 => 0.11,
        _ => 0.2,
    }
}

/// Whether the module should also give the player an upward nudge before the attack, so the
/// server sees them off the ground.
pub fn needs_airborne(settings: &CriticalsSettings) -> bool {
    settings.mode == 1 || settings.mode >= 4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grounded() -> CritInput {
        CritInput {
            on_ground: true,
            in_water: false,
            in_lava: false,
            on_climbable: false,
            in_cobweb: false,
            holding_mace: false,
            fall_flying: false,
            target_living: true,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            CriticalsSettings::from_settings(settings),
            CriticalsSettings::default()
        );
    }

    #[test]
    fn blocks_crits_off_the_ground() {
        let settings = CriticalsSettings::default();
        assert!(!should_crit(&settings, &grounded()));
        let mut airborne = grounded();
        airborne.on_ground = false;
        assert!(should_crit(&settings, &airborne));
        airborne.in_water = true;
        assert!(!should_crit(&settings, &airborne));
        let mut mace = grounded();
        mace.holding_mace = true;
        mace.fall_flying = false;
        // Mace smash attacks work even while standing.
        airborne = mace;
        airborne.on_ground = false;
        assert!(should_crit(&settings, &airborne));
    }

    #[test]
    fn mode_none_never_crits() {
        let settings = CriticalsSettings {
            mode: 0,
            ..CriticalsSettings::default()
        };
        let mut airborne = grounded();
        airborne.on_ground = false;
        assert!(!should_crit(&settings, &airborne));
        assert_eq!(spoof_height(&settings), 0.0);
    }

    #[test]
    fn heights_match_the_modes() {
        let base = CriticalsSettings::default();
        assert_eq!(spoof_height(&CriticalsSettings { mode: 1, ..base }), 0.0625);
        assert_eq!(spoof_height(&CriticalsSettings { mode: 3, ..base }), 0.11);
        assert!(needs_airborne(&CriticalsSettings { mode: 4, ..base }));
        assert!(!needs_airborne(&CriticalsSettings { mode: 3, ..base }));
    }
}
