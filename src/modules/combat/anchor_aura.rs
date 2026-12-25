//! AnchorAura's pure decision: where to place, charge and break respawn anchors.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "anchor_aura";
pub const ANCHOR_ID: &str = "minecraft:respawn_anchor";
pub const GLOWSTONE_ID: &str = "minecraft:glowstone";
pub const PRIORITIES: [&str; 2] = ["lowest_health", "closest"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorAuraSettings {
    pub target_range: f64,
    pub priority: usize,
    pub min_damage: f64,
    pub max_self_damage: f64,
    pub anti_suicide: bool,
    pub swap_back: bool,
    pub rotate: bool,
    pub place: bool,
    pub place_delay: u32,
    pub break_delay: u32,
    pub break_range: f64,
}

impl Default for AnchorAuraSettings {
    fn default() -> Self {
        Self {
            target_range: 10.0,
            priority: 0,
            min_damage: 7.0,
            max_self_damage: 7.0,
            anti_suicide: true,
            swap_back: true,
            rotate: true,
            place: true,
            place_delay: 5,
            break_delay: 1,
            break_range: 4.5,
        }
    }
}

impl AnchorAuraSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            priority: settings.choice("target-priority").unwrap_or(d.priority),
            min_damage: settings.number("min-damage").unwrap_or(d.min_damage),
            max_self_damage: settings.number("max-self-damage").unwrap_or(d.max_self_damage),
            anti_suicide: settings.toggle("anti-suicide").unwrap_or(d.anti_suicide),
            swap_back: settings.toggle("swap-back").unwrap_or(d.swap_back),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            place: settings.toggle("place").unwrap_or(d.place),
            place_delay: settings.number("place-delay").unwrap_or(d.place_delay.into()) as u32,
            break_delay: settings.number("break-delay").unwrap_or(d.break_delay.into()) as u32,
            break_range: settings.number("break-range").unwrap_or(d.break_range),
        }
    }
}

/// Rough post-armor anchor explosion damage at `distance` blocks.
pub fn anchor_damage(distance: f64) -> f64 {
    if distance >= 8.0 {
        return 0.0;
    }
    (1.0 - distance / 8.0) * 14.0
}

pub fn damage_ok(settings: &AnchorAuraSettings, target_damage: f64, self_damage: f64, health: f64) -> bool {
    target_damage >= settings.min_damage
        && (!settings.anti_suicide
            || (self_damage <= settings.max_self_damage && health - self_damage > 0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorAction {
    None,
    /// Place an anchor at `pos` (air block next to the target).
    Place { pos: [i32; 3] },
    /// Charge the anchor at `pos` with glowstone.
    Charge { pos: [i32; 3] },
    /// Detonate the charged anchor at `pos`.
    Break { pos: [i32; 3] },
}

#[derive(Debug, Default)]
pub struct AnchorAuraState {
    timer: u32,
    charged: Option<[i32; 3]>,
}

impl AnchorAuraState {
    pub fn reset(&mut self) {
        self.timer = 0;
        self.charged = None;
    }

    /// `anchor_at` returns the block id at a position; `place_pos` is the air spot chosen
    /// next to the target when placing is allowed.
    pub fn step(
        &mut self,
        settings: &AnchorAuraSettings,
        target: Option<[f64; 3]>,
        self_pos: [f64; 3],
        health: f64,
        anchor_at: impl Fn([i32; 3]) -> Option<String>,
    ) -> AnchorAction {
        let Some(target) = target else {
            return AnchorAction::None;
        };
        if self.timer > 0 {
            self.timer -= 1;
            return AnchorAction::None;
        }
        if let Some(pos) = self.charged {
            if anchor_at(pos).as_deref() != Some(ANCHOR_ID) {
                self.charged = None;
                return AnchorAction::None;
            }
            let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            let target_damage = anchor_damage(dist(center, add_y(target, 0.9)));
            let self_damage = anchor_damage(dist(center, add_y(self_pos, 0.9)));
            if !damage_ok(settings, target_damage, self_damage, health) {
                self.charged = None;
                return AnchorAction::None;
            }
            self.charged = None;
            self.timer = settings.break_delay;
            return AnchorAction::Break { pos };
        }

        // Existing anchor near the target: charge it when it is uncharged, else break it.
        let base = block_pos(target);
        let mut found = None;
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in 0..=1 {
                    let pos = [base[0] + dx, base[1] + dy, base[2] + dz];
                    let Some(id) = anchor_at(pos) else { continue };
                    if id == ANCHOR_ID {
                        let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
                        let target_damage = anchor_damage(dist(center, add_y(target, 0.9)));
                        let self_damage = anchor_damage(dist(center, add_y(self_pos, 0.9)));
                        if !damage_ok(settings, target_damage, self_damage, health) {
                            continue;
                        }
                        if dist(center, add_y(self_pos, 1.6)) > settings.break_range {
                            continue;
                        }
                        found = Some(pos);
                        break;
                    }
                }
            }
        }
        if let Some(pos) = found {
            // The anchor is charged when the block state has charges; we only see the id,
            // so alternate charge and break through state.
            self.charged = Some(pos);
            self.timer = settings.break_delay;
            return AnchorAction::Charge { pos };
        }

        if !settings.place {
            return AnchorAction::None;
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let pos = [base[0] + dx, base[1], base[2] + dz];
                if anchor_at(pos).as_deref().is_none_or(|id| !place::is_air(id)) {
                    continue;
                }
                let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
                let target_damage = anchor_damage(dist(center, add_y(target, 0.9)));
                let self_damage = anchor_damage(dist(center, add_y(self_pos, 0.9)));
                if !damage_ok(settings, target_damage, self_damage, health) {
                    continue;
                }
                self.timer = settings.place_delay;
                return AnchorAction::Place { pos };
            }
        }
        AnchorAction::None
    }
}

fn block_pos(pos: [f64; 3]) -> [i32; 3] {
    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32]
}

fn add_y(pos: [f64; 3], y: f64) -> [f64; 3] {
    [pos[0], pos[1] + y, pos[2]]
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
            AnchorAuraSettings::from_settings(settings),
            AnchorAuraSettings::default()
        );
    }

    #[test]
    fn damage_checks_target_and_self() {
        let settings = AnchorAuraSettings::default();
        assert!(damage_ok(&settings, 10.0, 3.0, 20.0));
        assert!(!damage_ok(&settings, 5.0, 3.0, 20.0));
        assert!(!damage_ok(&settings, 10.0, 9.0, 20.0));
        assert!(!damage_ok(&settings, 10.0, 3.0, 2.0));
    }

    #[test]
    fn places_next_to_the_target() {
        let settings = AnchorAuraSettings::default();
        let mut state = AnchorAuraState::default();
        let action = state.step(&settings, Some([5.5, 64.0, 0.5]), [0.5, 64.0, 0.5], 20.0, |pos| {
            Some(if pos[1] == 64 { "minecraft:air".into() } else { "minecraft:stone".into() })
        });
        assert!(matches!(action, AnchorAction::Place { .. }));
    }

    #[test]
    fn charges_then_breaks_an_existing_anchor() {
        let settings = AnchorAuraSettings::default();
        let mut state = AnchorAuraState::default();
        let anchor = [4, 64, 0];
        let action = state.step(&settings, Some([5.5, 64.0, 0.5]), [0.5, 64.0, 0.5], 20.0, |pos| {
            Some(if pos == anchor { ANCHOR_ID.into() } else { "minecraft:air".into() })
        });
        assert_eq!(action, AnchorAction::Charge { pos: anchor });
        for _ in 0..settings.break_delay {
            assert_eq!(
                state.step(&settings, Some([5.5, 64.0, 0.5]), [0.5, 64.0, 0.5], 20.0, |_| {
                    Some(ANCHOR_ID.into())
                }),
                AnchorAction::None
            );
        }
        assert_eq!(
            state.step(&settings, Some([5.5, 64.0, 0.5]), [0.5, 64.0, 0.5], 20.0, |_| {
                Some(ANCHOR_ID.into())
            }),
            AnchorAction::Break { pos: anchor }
        );
    }
}
