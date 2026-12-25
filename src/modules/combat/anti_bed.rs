//! AntiBed's pure decision: cover your head when a bed is placed nearby.

use crate::core::settings::Settings;
use crate::modules::combat::bed_aura::is_bed;
use crate::modules::combat::place;

pub const MODULE: &str = "anti_bed";
pub const STRING_ID: &str = "minecraft:string";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AntiBedSettings {
    pub rotate: bool,
    pub place_string: bool,
    pub break_bed: bool,
}

impl Default for AntiBedSettings {
    fn default() -> Self {
        Self {
            rotate: true,
            place_string: true,
            break_bed: true,
        }
    }
}

impl AntiBedSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            place_string: settings.toggle("place-string").unwrap_or(d.place_string),
            break_bed: settings.toggle("break-bed").unwrap_or(d.break_bed),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiBedAction {
    None,
    /// Place string in the air block above the player's head.
    PlaceString { pos: [i32; 3] },
    /// Attack the bed block at `pos`.
    BreakBed { pos: [i32; 3] },
}

/// `block_at` returns the id at a position. The player's feet block is `feet`.
pub fn target(
    settings: &AntiBedSettings,
    feet: [i32; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> AntiBedAction {
    let head = [feet[0], feet[1] + 1, feet[2]];
    if settings.break_bed && block_at(feet).as_deref().is_some_and(is_bed) {
        return AntiBedAction::BreakBed { pos: feet };
    }
    if !settings.place_string {
        return AntiBedAction::None;
    }
    if !block_at(head).as_deref().is_some_and(place::is_air) {
        return AntiBedAction::None;
    }
    let near_bed = (-2..=2).any(|dx| {
        (-2..=2).any(|dz| {
            (-1..=1).any(|dy| {
                block_at([feet[0] + dx, feet[1] + dy, feet[2] + dz])
                    .as_deref()
                    .is_some_and(is_bed)
            })
        })
    });
    if near_bed {
        AntiBedAction::PlaceString { pos: head }
    } else {
        AntiBedAction::None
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
            AntiBedSettings::from_settings(settings),
            AntiBedSettings::default()
        );
    }

    #[test]
    fn strings_the_head_when_a_bed_is_nearby() {
        let settings = AntiBedSettings::default();
        let feet = [0, 64, 0];
        let action = target(&settings, feet, |pos| {
            Some(if pos == [2, 64, 0] {
                "minecraft:red_bed".into()
            } else {
                "minecraft:air".into()
            })
        });
        assert_eq!(action, AntiBedAction::PlaceString { pos: [0, 65, 0] });
    }

    #[test]
    fn breaks_a_bed_standing_in() {
        let settings = AntiBedSettings::default();
        let feet = [0, 64, 0];
        let action = target(&settings, feet, |pos| {
            Some(if pos == feet {
                "minecraft:red_bed".into()
            } else {
                "minecraft:air".into()
            })
        });
        assert_eq!(action, AntiBedAction::BreakBed { pos: feet });
    }

    #[test]
    fn ignores_when_no_bed_is_near() {
        let settings = AntiBedSettings::default();
        assert_eq!(
            target(&settings, [0, 64, 0], |_| Some("minecraft:air".into())),
            AntiBedAction::None
        );
    }
}
