//! Hitboxes: widens the entity bounds crosshair picks and attacks ray-test.

use crate::core::settings::Settings;

pub const MODULE: &str = "hitboxes";
const WEAPON_WORDS: [&str; 8] = [
    "sword", "axe", "pickaxe", "shovel", "hoe", "mace", "spear", "trident",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitboxesSettings {
    pub expand: f64,
    pub only_on_weapon: bool,
}

impl Default for HitboxesSettings {
    fn default() -> Self {
        Self {
            expand: 0.5,
            only_on_weapon: false,
        }
    }
}

impl HitboxesSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            expand: settings.number("expand").unwrap_or(defaults.expand),
            only_on_weapon: settings
                .toggle("only-on-weapon")
                .unwrap_or(defaults.only_on_weapon),
        }
    }

    /// What the bounds mixin adds: zero when disabled or the weapon condition is unmet.
    pub fn expansion(&self, holding_weapon: bool) -> f64 {
        if self.expand > 0.0 && (!self.only_on_weapon || holding_weapon) {
            self.expand
        } else {
            0.0
        }
    }
}

/// Whether `item_id` names a weapon the weapon condition accepts.
pub fn is_weapon_item(item_id: &str) -> bool {
    let path = item_id.rsplit(':').next().unwrap_or(item_id);
    path == "trident" || WEAPON_WORDS.iter().any(|word| path.ends_with(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(expand: f64, only_on_weapon: bool) -> HitboxesSettings {
        HitboxesSettings {
            expand,
            only_on_weapon,
        }
    }

    #[test]
    fn expansion_honours_weapon_condition() {
        assert_eq!(settings(0.5, false).expansion(false), 0.5);
        assert_eq!(settings(0.5, true).expansion(false), 0.0);
        assert_eq!(settings(0.5, true).expansion(true), 0.5);
        assert_eq!(settings(0.0, false).expansion(true), 0.0);
    }

    #[test]
    fn weapon_items_are_recognised_by_id() {
        for id in [
            "minecraft:netherite_sword",
            "minecraft:iron_axe",
            "minecraft:diamond_pickaxe",
            "minecraft:stone_shovel",
            "minecraft:golden_hoe",
            "minecraft:mace",
            "minecraft:copper_spear",
            "minecraft:trident",
        ] {
            assert!(is_weapon_item(id), "{id}");
        }
        for id in ["minecraft:apple", "minecraft:bow", "minecraft:crossbow", "minecraft:stick"] {
            assert!(!is_weapon_item(id), "{id}");
        }
    }

    #[test]
    fn settings_come_from_the_registry() {
        let mut raw = Settings::new();
        raw.define("expand", crate::core::settings::Setting::range(0.0, 2.0, 0.05, 0.5))
            .unwrap();
        raw.define("only-on-weapon", crate::core::settings::Setting::toggle(false))
            .unwrap();
        assert_eq!(HitboxesSettings::from_settings(&raw), settings(0.5, false));
        raw.apply_text("expand=0.75\nonly-on-weapon=true\n");
        assert_eq!(HitboxesSettings::from_settings(&raw), settings(0.75, true));
    }
}
