//! BedAura's pure decision: when to place and explode beds near a target.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "bed_aura";
pub const PRIORITIES: [&str; 2] = ["lowest_health", "closest"];

pub fn is_bed(item_or_block_id: &str) -> bool {
    item_or_block_id.starts_with("minecraft:") && item_or_block_id.ends_with("_bed")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedAuraSettings {
    pub delay: u32,
    pub target_range: f64,
    pub priority: usize,
    pub min_damage: f64,
    pub max_self_damage: f64,
    pub anti_suicide: bool,
    pub auto_move: bool,
    pub auto_switch: bool,
}

impl Default for BedAuraSettings {
    fn default() -> Self {
        Self {
            delay: 9,
            target_range: 4.0,
            priority: 0,
            min_damage: 7.0,
            max_self_damage: 7.0,
            anti_suicide: true,
            auto_move: false,
            auto_switch: true,
        }
    }
}

impl BedAuraSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            delay: settings.number("delay").unwrap_or(d.delay.into()) as u32,
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            priority: settings.choice("target-priority").unwrap_or(d.priority),
            min_damage: settings.number("min-damage").unwrap_or(d.min_damage),
            max_self_damage: settings.number("max-self-damage").unwrap_or(d.max_self_damage),
            anti_suicide: settings.toggle("anti-suicide").unwrap_or(d.anti_suicide),
            auto_move: settings.toggle("auto-move").unwrap_or(d.auto_move),
            auto_switch: settings.toggle("auto-switch").unwrap_or(d.auto_switch),
        }
    }
}

pub fn bed_damage(distance: f64) -> f64 {
    if distance >= 10.0 {
        return 0.0;
    }
    (1.0 - distance / 10.0) * 12.0
}

pub fn damage_ok(settings: &BedAuraSettings, target_damage: f64, self_damage: f64, health: f64) -> bool {
    target_damage >= settings.min_damage
        && (!settings.anti_suicide
            || (self_damage <= settings.max_self_damage && health - self_damage > 0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BedAction {
    None,
    Place { pos: [i32; 3] },
    Explode { pos: [i32; 3] },
}

#[derive(Debug, Default)]
pub struct BedAuraState {
    timer: u32,
}

impl BedAuraState {
    pub fn reset(&mut self) {
        self.timer = 0;
    }

    pub fn step(
        &mut self,
        settings: &BedAuraSettings,
        target: Option<[f64; 3]>,
        self_pos: [f64; 3],
        health: f64,
        block_at: impl Fn([i32; 3]) -> Option<String>,
    ) -> BedAction {
        let Some(target) = target else {
            return BedAction::None;
        };
        if self.timer > 0 {
            self.timer -= 1;
            return BedAction::None;
        }
        let base = [target[0].floor() as i32, target[1].floor() as i32, target[2].floor() as i32];
        let neighbors = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];

        // An existing bed next to the target is exploded first.
        for offset in neighbors {
            let pos = [base[0] + offset[0], base[1], base[2] + offset[2]];
            if block_at(pos).as_deref().is_some_and(is_bed) {
                let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
                let td = bed_damage(dist(center, target));
                let sd = bed_damage(dist(center, self_pos));
                if damage_ok(settings, td, sd, health) {
                    self.timer = settings.delay;
                    return BedAction::Explode { pos };
                }
            }
        }

        // Otherwise place a bed in an air spot next to the target.
        for offset in neighbors {
            let pos = [base[0] + offset[0], base[1], base[2] + offset[2]];
            if !block_at(pos).as_deref().is_some_and(place::is_air) {
                continue;
            }
            let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            let td = bed_damage(dist(center, target));
            let sd = bed_damage(dist(center, self_pos));
            if damage_ok(settings, td, sd, health) {
                self.timer = settings.delay;
                return BedAction::Place { pos };
            }
        }
        BedAction::None
    }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BedAuraSettings::from_settings(settings),
            BedAuraSettings::default()
        );
    }

    #[test]
    fn bed_ids_match() {
        assert!(is_bed("minecraft:red_bed"));
        assert!(is_bed("minecraft:white_bed"));
        assert!(!is_bed("minecraft:bedrock"));
    }

    #[test]
    fn explodes_an_existing_bed_before_placing() {
        let settings = BedAuraSettings::default();
        let mut state = BedAuraState::default();
        let target = [4.5, 64.0, 0.5];
        let self_pos = [0.5, 64.0, 0.5];
        let action = state.step(&settings, Some(target), self_pos, 20.0, |pos| {
            Some(if pos == [5, 64, 0] {
                "minecraft:red_bed".into()
            } else {
                "minecraft:air".into()
            })
        });
        assert_eq!(action, BedAction::Explode { pos: [5, 64, 0] });
    }

    #[test]
    fn places_when_no_bed_exists_and_the_target_is_close() {
        let settings = BedAuraSettings { delay: 0, ..BedAuraSettings::default() };
        let mut state = BedAuraState::default();
        let action = state.step(
            &settings,
            Some([4.5, 64.0, 0.5]),
            [0.5, 64.0, 0.5],
            20.0,
            |_| Some("minecraft:air".into()),
        );
        assert!(matches!(action, BedAction::Place { .. }));
    }
}
