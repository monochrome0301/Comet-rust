//! AutoWeapon's pure decision: which hotbar weapon hits hardest for the chosen type.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_weapon";
pub const WEAPONS: [&str; 2] = ["sword", "axe"];
const ANTI_BREAK_MARGIN: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    Sword,
    Axe,
}

/// Weapon type by item id suffix (`minecraft:iron_sword`, `minecraft:netherite_axe`...).
pub fn weapon_kind(item_id: &str) -> Option<WeaponKind> {
    if item_id.ends_with("_sword") {
        Some(WeaponKind::Sword)
    } else if item_id.ends_with("_axe") {
        Some(WeaponKind::Axe)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeOp {
    Value,
    MultipliedBase,
    MultipliedTotal,
}

/// Attack damage from the player's base and the `minecraft:attack_damage` modifiers.
pub fn attack_damage(base: f32, modifiers: impl IntoIterator<Item = (f64, AttributeOp)>) -> f32 {
    let base = f64::from(base);
    let (mut add, mut mul_base, mut mul_total) = (0.0, 0.0, 1.0);
    for (amount, op) in modifiers {
        match op {
            AttributeOp::Value => add += amount,
            AttributeOp::MultipliedBase => mul_base += amount,
            AttributeOp::MultipliedTotal => mul_total *= 1.0 + amount,
        }
    }
    ((base + add + base * mul_base) * mul_total) as f32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoWeaponSettings {
    pub axe: bool,
    pub threshold: f32,
    pub anti_break: bool,
}

impl Default for AutoWeaponSettings {
    fn default() -> Self {
        Self {
            axe: false,
            threshold: 4.0,
            anti_break: false,
        }
    }
}

impl AutoWeaponSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            axe: settings.choice("weapon").unwrap_or(0) == 1,
            threshold: settings.number("threshold").unwrap_or(defaults.threshold.into()) as f32,
            anti_break: settings
                .toggle("anti-break")
                .unwrap_or(defaults.anti_break),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HotbarWeapon {
    pub slot: u8,
    pub kind: WeaponKind,
    pub damage: f32,
    /// Max damage minus current damage, `None` for an item that cannot break.
    pub remaining_durability: Option<u32>,
}

/// Best slot to switch to, or `None` to leave the current selection alone.
pub fn best_slot(
    selected: u8,
    weapons: &[HotbarWeapon],
    settings: &AutoWeaponSettings,
) -> Option<u8> {
    let mut sword = (selected, 0.0f32);
    let mut axe = (selected, 0.0f32);
    for weapon in weapons {
        if settings.anti_break
            && weapon
                .remaining_durability
                .is_some_and(|left| left <= ANTI_BREAK_MARGIN)
        {
            continue;
        }
        if weapon.damage <= 0.0 {
            continue;
        }
        let pick = match weapon.kind {
            WeaponKind::Sword => &mut sword,
            WeaponKind::Axe => &mut axe,
        };
        if weapon.damage > pick.1 {
            *pick = (weapon.slot, weapon.damage);
        }
    }
    let gap = if settings.axe {
        sword.1 - axe.1
    } else {
        axe.1 - sword.1
    };
    let best = if gap > settings.threshold {
        if settings.axe { sword.0 } else { axe.0 }
    } else if gap < settings.threshold {
        if settings.axe { axe.0 } else { sword.0 }
    } else {
        selected
    };
    (best != selected).then_some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weapon(slot: u8, kind: WeaponKind, damage: f32) -> HotbarWeapon {
        HotbarWeapon {
            slot,
            kind,
            damage,
            remaining_durability: Some(100),
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoWeaponSettings::from_settings(settings),
            AutoWeaponSettings::default()
        );
    }

    #[test]
    fn weapon_kind_matches_ids() {
        assert_eq!(weapon_kind("minecraft:iron_sword"), Some(WeaponKind::Sword));
        assert_eq!(weapon_kind("minecraft:diamond_axe"), Some(WeaponKind::Axe));
        assert_eq!(weapon_kind("minecraft:iron_pickaxe"), None);
        assert_eq!(weapon_kind("minecraft:bow"), None);
    }

    #[test]
    fn attack_damage_applies_modifiers() {
        let plain = attack_damage(1.0, [(7.0, AttributeOp::Value)]);
        assert_eq!(plain, 8.0);
        let scaled = attack_damage(
            1.0,
            [
                (7.0, AttributeOp::Value),
                (0.5, AttributeOp::MultipliedBase),
                (0.1, AttributeOp::MultipliedTotal),
            ],
        );
        assert!((scaled - 9.35).abs() < 1e-4);
    }

    #[test]
    fn prefers_swords_unless_the_axe_is_much_stronger() {
        let settings = AutoWeaponSettings::default();
        let items = [
            weapon(1, WeaponKind::Sword, 7.0),
            weapon(4, WeaponKind::Axe, 10.0),
        ];
        assert_eq!(best_slot(0, &items, &settings), Some(1));

        let items = [
            weapon(1, WeaponKind::Sword, 7.0),
            weapon(4, WeaponKind::Axe, 12.0),
        ];
        assert_eq!(best_slot(0, &items, &settings), Some(4));
        assert_eq!(best_slot(4, &items, &settings), None);

        let axe_first = AutoWeaponSettings {
            axe: true,
            ..AutoWeaponSettings::default()
        };
        assert_eq!(best_slot(0, &items, &axe_first), Some(4));
    }

    #[test]
    fn anti_break_skips_worn_weapons() {
        let settings = AutoWeaponSettings {
            anti_break: true,
            ..AutoWeaponSettings::default()
        };
        let mut items = [
            weapon(1, WeaponKind::Sword, 7.0),
            weapon(2, WeaponKind::Sword, 8.0),
        ];
        items[1].remaining_durability = Some(10);
        assert_eq!(best_slot(0, &items, &settings), Some(1));

        items[0].remaining_durability = Some(11);
        assert_eq!(best_slot(0, &items, &settings), Some(1));

        items[0].remaining_durability = Some(10);
        assert_eq!(best_slot(0, &items, &settings), None);
    }
}
