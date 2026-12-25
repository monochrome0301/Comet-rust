//! CrystalAura's pure decision: which crystal to break or where to place one.

use crate::core::settings::Settings;

pub const MODULE: &str = "crystal_aura";
pub const CRYSTAL_ID: &str = "minecraft:end_crystal";
pub const AUTO_SWITCH: [&str; 3] = ["normal", "none", "silent"];

pub fn is_crystal_kind(kind: &str) -> bool {
    kind == "minecraft:end_crystal"
}

pub fn supports_crystal(block_id: &str) -> bool {
    matches!(block_id, "minecraft:obsidian" | "minecraft:bedrock")
}

/// Rough post-armor crystal explosion damage at `distance` blocks.
pub fn crystal_damage(distance: f64) -> f64 {
    if distance >= 10.0 {
        return 0.0;
    }
    (1.0 - distance / 10.0) * 8.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrystalAuraSettings {
    pub target_range: f64,
    pub min_damage: f64,
    pub max_damage: f64,
    pub anti_suicide: bool,
    pub ignore_nakeds: bool,
    pub rotate: bool,
    pub auto_switch: usize,
    pub place: bool,
    pub place_delay: u32,
    pub place_range: f64,
    pub face_place: bool,
    pub face_place_health: f64,
    pub break_crystals: bool,
    pub break_delay: u32,
    pub break_range: f64,
    pub only_own: bool,
}

impl Default for CrystalAuraSettings {
    fn default() -> Self {
        Self {
            target_range: 10.0,
            min_damage: 6.0,
            max_damage: 6.0,
            anti_suicide: true,
            ignore_nakeds: false,
            rotate: true,
            auto_switch: 0,
            place: true,
            place_delay: 0,
            place_range: 4.5,
            face_place: true,
            face_place_health: 8.0,
            break_crystals: true,
            break_delay: 0,
            break_range: 4.5,
            only_own: false,
        }
    }
}

impl CrystalAuraSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            min_damage: settings.number("min-damage").unwrap_or(d.min_damage),
            max_damage: settings.number("max-damage").unwrap_or(d.max_damage),
            anti_suicide: settings.toggle("anti-suicide").unwrap_or(d.anti_suicide),
            ignore_nakeds: settings.toggle("ignore-nakeds").unwrap_or(d.ignore_nakeds),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            auto_switch: settings.choice("auto-switch").unwrap_or(d.auto_switch),
            place: settings.toggle("place").unwrap_or(d.place),
            place_delay: settings.number("place-delay").unwrap_or(d.place_delay.into()) as u32,
            place_range: settings.number("place-range").unwrap_or(d.place_range),
            face_place: settings.toggle("face-place").unwrap_or(d.face_place),
            face_place_health: settings.number("face-place-health").unwrap_or(d.face_place_health),
            break_crystals: settings.toggle("break").unwrap_or(d.break_crystals),
            break_delay: settings.number("break-delay").unwrap_or(d.break_delay.into()) as u32,
            break_range: settings.number("break-range").unwrap_or(d.break_range),
            only_own: settings.toggle("only-own").unwrap_or(d.only_own),
        }
    }

    /// Face placing lowers the damage requirement for badly hurt targets.
    pub fn required_damage(&self, target_health: f32) -> f64 {
        if self.face_place && target_health as f64 <= self.face_place_health {
            1.0
        } else {
            self.min_damage
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub pos: [i32; 3],
    pub damage: f64,
    pub self_damage: f64,
}

/// Picks the highest-damage crystal position among `supports` (blocks that can hold a crystal).
pub fn best_place(
    settings: &CrystalAuraSettings,
    target_pos: [f64; 3],
    target_health: f32,
    self_pos: [f64; 3],
    own_health: f32,
    supports: &[[i32; 3]],
) -> Option<[i32; 3]> {
    let required = settings.required_damage(target_health);
    let mut best: Option<Candidate> = None;
    for &support in supports {
        let pos = [support[0], support[1] + 1, support[2]];
        let center = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
        let damage = crystal_damage(dist(center, add_y(target_pos, 0.9)));
        let self_damage = crystal_damage(dist(center, add_y(self_pos, 0.9)));
        if damage < required {
            continue;
        }
        if settings.anti_suicide
            && (self_damage > settings.max_damage || own_health as f64 - self_damage <= 0.0)
        {
            continue;
        }
        if best.is_none_or(|b| damage > b.damage) {
            best = Some(Candidate { pos, damage, self_damage });
        }
    }
    best.map(|c| c.pos)
}

/// The closest crystal near the target that can be broken from the player's position.
pub fn best_break(
    settings: &CrystalAuraSettings,
    target_pos: [f64; 3],
    self_pos: [f64; 3],
    crystals: &[[f64; 3]],
) -> Option<[f64; 3]> {
    if !settings.break_crystals {
        return None;
    }
    let mut best: Option<([f64; 3], f64)> = None;
    for &crystal in crystals {
        if dist(crystal, add_y(self_pos, 1.6)) > settings.break_range {
            continue;
        }
        if dist(crystal, add_y(target_pos, 0.9)) > settings.target_range {
            continue;
        }
        let d = dist(crystal, target_pos);
        if best.is_none_or(|(_, current)| d < current) {
            best = Some((crystal, d));
        }
    }
    best.map(|(pos, _)| pos)
}

#[derive(Debug, Default)]
pub struct CrystalAuraState {
    place_timer: u32,
    break_timer: u32,
}

impl CrystalAuraState {
    pub fn reset(&mut self) {
        self.place_timer = 0;
        self.break_timer = 0;
    }

    pub fn place_ready(&mut self, settings: &CrystalAuraSettings) -> bool {
        if self.place_timer > 0 {
            self.place_timer -= 1;
            return false;
        }
        self.place_timer = settings.place_delay;
        true
    }

    pub fn break_ready(&mut self, settings: &CrystalAuraSettings) -> bool {
        if self.break_timer > 0 {
            self.break_timer -= 1;
            return false;
        }
        self.break_timer = settings.break_delay;
        true
    }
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
            CrystalAuraSettings::from_settings(settings),
            CrystalAuraSettings::default()
        );
    }

    #[test]
    fn face_place_lowers_the_damage_requirement() {
        let settings = CrystalAuraSettings::default();
        assert_eq!(settings.required_damage(20.0), 6.0);
        assert_eq!(settings.required_damage(4.0), 1.0);
    }

    #[test]
    fn picks_the_closest_support_to_the_target() {
        let settings = CrystalAuraSettings::default();
        let target = [2.5, 64.0, 0.5];
        let self_pos = [-0.5, 64.0, 0.5];
        let best = best_place(
            &settings,
            target,
            20.0,
            self_pos,
            20.0,
            &[[2, 63, 0], [8, 63, 0]],
        );
        assert_eq!(best, Some([2, 64, 0]));
    }

    #[test]
    fn skips_supports_that_would_kill_you() {
        let settings = CrystalAuraSettings::default();
        let best = best_place(
            &settings,
            [2.5, 64.0, 0.5],
            20.0,
            [2.5, 63.0, 0.5],
            2.0,
            &[[2, 63, 0]],
        );
        assert_eq!(best, None);
    }

    #[test]
    fn breaks_the_closest_crystal_in_range() {
        let settings = CrystalAuraSettings::default();
        let crystals = [[2.5, 65.0, 0.5], [3.5, 65.0, 0.5], [20.0, 65.0, 0.5]];
        assert_eq!(
            best_break(&settings, [2.5, 64.0, 0.5], [1.5, 64.0, 0.5], &crystals),
            Some([2.5, 65.0, 0.5])
        );
    }
}
