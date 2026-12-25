//! KillAura's pure decision: which entities to attack and when.

use crate::core::settings::Settings;

pub const MODULE: &str = "kill_aura";
pub const HOLDING_MODES: [&str; 2] = ["weapons", "anything"];
pub const PRIORITIES: [&str; 3] = ["closest_angle", "lowest_health", "closest"];

pub fn is_weapon(item_id: &str) -> bool {
    let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    path.ends_with("_sword")
        || path.ends_with("_axe")
        || path == "mace"
        || path == "trident"
        || path.ends_with("_spear")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KillAuraSettings {
    pub only_weapons: bool,
    pub rotate: usize,
    pub auto_switch: bool,
    pub range: f64,
    pub walls_range: f64,
    pub max_targets: usize,
    pub priority: usize,
    pub only_on_click: bool,
    pub only_on_look: bool,
    pub pause_on_use: bool,
    pub custom_delay: bool,
    pub hit_delay: u32,
    pub attack_scale: f32,
}

impl Default for KillAuraSettings {
    fn default() -> Self {
        Self {
            only_weapons: true,
            rotate: 0,
            auto_switch: false,
            range: 4.5,
            walls_range: 3.5,
            max_targets: 1,
            priority: 0,
            only_on_click: false,
            only_on_look: false,
            pause_on_use: false,
            custom_delay: false,
            hit_delay: 11,
            attack_scale: 0.9,
        }
    }
}

impl KillAuraSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            only_weapons: settings.choice("attack-when-holding").unwrap_or(0) == 0,
            rotate: settings.choice("rotate").unwrap_or(d.rotate),
            auto_switch: settings.toggle("auto-switch").unwrap_or(d.auto_switch),
            range: settings.number("range").unwrap_or(d.range),
            walls_range: settings.number("walls-range").unwrap_or(d.walls_range),
            max_targets: settings.number("max-targets").unwrap_or(d.max_targets as f64) as usize,
            priority: settings.choice("priority").unwrap_or(d.priority),
            only_on_click: settings.toggle("only-on-click").unwrap_or(d.only_on_click),
            only_on_look: settings.toggle("only-on-look").unwrap_or(d.only_on_look),
            pause_on_use: settings.toggle("pause-on-use").unwrap_or(d.pause_on_use),
            custom_delay: settings.toggle("custom-delay").unwrap_or(d.custom_delay),
            hit_delay: settings.number("hit-delay").unwrap_or(d.hit_delay.into()) as u32,
            attack_scale: d.attack_scale,
        }
    }
}

/// A candidate entity, reused from the shared target type.
pub use crate::modules::combat::target::Target;

/// Targets within range, sorted by the chosen priority and truncated to `max_targets`.
pub fn select_targets(settings: &KillAuraSettings, candidates: &[Target]) -> Vec<Target> {
    let mut targets: Vec<Target> = candidates
        .iter()
        .filter(|target| target.distance <= settings.range)
        .cloned()
        .collect();
    targets.sort_by(|a, b| match settings.priority {
        1 => a.health.total_cmp(&b.health),
        _ => a.distance.total_cmp(&b.distance),
    });
    targets.truncate(settings.max_targets.max(1));
    targets
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackInput {
    pub holding_weapon: bool,
    pub attack_down: bool,
    pub looking_at_target: bool,
    pub using_item: bool,
    pub attack_scale: f32,
}

#[derive(Debug, Default)]
pub struct KillAuraState {
    cooldown: u32,
}

impl KillAuraState {
    pub fn reset(&mut self) {
        self.cooldown = 0;
    }

    pub fn can_attack(&mut self, settings: &KillAuraSettings, input: &AttackInput) -> bool {
        if settings.only_weapons && !input.holding_weapon {
            return false;
        }
        if settings.only_on_click && !input.attack_down {
            return false;
        }
        if settings.only_on_look && !input.looking_at_target {
            return false;
        }
        if settings.pause_on_use && input.using_item {
            return false;
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return false;
        }
        if settings.custom_delay {
            self.cooldown = settings.hit_delay;
            return true;
        }
        input.attack_scale >= settings.attack_scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidates() -> Vec<Target> {
        vec![
            Target {
                id: 1,
                pos: [0.0, 64.0, 3.0],
                health: 20.0,
                distance: 3.0,
            },
            Target {
                id: 2,
                pos: [0.0, 64.0, 1.0],
                health: 6.0,
                distance: 1.0,
            },
            Target {
                id: 3,
                pos: [0.0, 64.0, 10.0],
                health: 10.0,
                distance: 10.0,
            },
        ]
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            KillAuraSettings::from_settings(settings),
            KillAuraSettings::default()
        );
    }

    #[test]
    fn selects_in_range_and_sorts() {
        let settings = KillAuraSettings {
            max_targets: 2,
            ..KillAuraSettings::default()
        };
        let closest = select_targets(&settings, &candidates());
        assert_eq!(closest[0].id, 2);
        assert_eq!(closest.len(), 2);

        let health = KillAuraSettings {
            priority: 1,
            max_targets: 3,
            ..settings
        };
        let sorted = select_targets(&health, &candidates());
        assert_eq!(sorted[0].id, 2);
        assert_eq!(sorted[1].id, 1);
    }

    #[test]
    fn attack_gating_checks_weapon_and_cooldown() {
        let settings = KillAuraSettings {
            custom_delay: false,
            ..KillAuraSettings::default()
        };
        let mut state = KillAuraState::default();
        let input = AttackInput {
            holding_weapon: true,
            attack_down: true,
            looking_at_target: true,
            using_item: false,
            attack_scale: 1.0,
        };
        assert!(state.can_attack(&settings, &input));
        let mut empty = input;
        empty.holding_weapon = false;
        assert!(!state.can_attack(&settings, &empty));
        let mut charging = input;
        charging.attack_scale = 0.2;
        assert!(!state.can_attack(&settings, &charging));
    }

    #[test]
    fn custom_delay_rests_between_hits() {
        let settings = KillAuraSettings {
            custom_delay: true,
            hit_delay: 2,
            ..KillAuraSettings::default()
        };
        let mut state = KillAuraState::default();
        let input = AttackInput {
            holding_weapon: true,
            attack_down: true,
            looking_at_target: true,
            using_item: false,
            attack_scale: 0.1,
        };
        assert!(state.can_attack(&settings, &input));
        assert!(!state.can_attack(&settings, &input));
        assert!(!state.can_attack(&settings, &input));
        assert!(state.can_attack(&settings, &input));
    }
}
