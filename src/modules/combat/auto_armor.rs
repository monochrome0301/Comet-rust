//! AutoArmor's pure decision: score armor pieces and pick the best one per slot.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_armor";
pub const PROTECTIONS: [&str; 4] = ["protection", "blast_protection", "fire_protection", "projectile_protection"];
pub const SLOTS: [ArmorSlot; 4] = [ArmorSlot::Head, ArmorSlot::Chest, ArmorSlot::Legs, ArmorSlot::Feet];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmorSlot {
    Head,
    Chest,
    Legs,
    Feet,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoArmorSettings {
    pub preferred_protection: usize,
    pub swap_delay: u32,
    pub blast_leggings: bool,
    pub anti_break: bool,
    pub ignore_elytra: bool,
}

impl Default for AutoArmorSettings {
    fn default() -> Self {
        Self {
            preferred_protection: 0,
            swap_delay: 1,
            blast_leggings: true,
            anti_break: false,
            ignore_elytra: true,
        }
    }
}

impl AutoArmorSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            preferred_protection: settings.choice("preferred-protection").unwrap_or(d.preferred_protection),
            swap_delay: settings.number("swap-delay").unwrap_or(d.swap_delay.into()) as u32,
            blast_leggings: settings.toggle("blast-prot-leggings").unwrap_or(d.blast_leggings),
            anti_break: settings.toggle("anti-break").unwrap_or(d.anti_break),
            ignore_elytra: settings.toggle("ignore-elytra").unwrap_or(d.ignore_elytra),
        }
    }
}

/// Maps an armor item id to its slot. Returns None for non-armor items.
pub fn armor_slot(item_id: &str) -> Option<ArmorSlot> {
    let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    if path.ends_with("_helmet") || path.ends_with("_head") || path == "turtle_helmet" {
        Some(ArmorSlot::Head)
    } else if path.ends_with("_chestplate") || path == "elytra" {
        Some(ArmorSlot::Chest)
    } else if path.ends_with("_leggings") {
        Some(ArmorSlot::Legs)
    } else if path.ends_with("_boots") {
        Some(ArmorSlot::Feet)
    } else {
        None
    }
}

/// A candidate piece as the module sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub inventory_slot: u8,
    pub item_id: String,
    pub slot: ArmorSlot,
    pub damage: u32,
    pub max_damage: u32,
    /// Enchantment ids and levels.
    pub enchantments: Vec<(String, u32)>,
}

fn level(piece: &Piece, id: &str) -> i32 {
    piece
        .enchantments
        .iter()
        .find(|(eid, _)| eid == id)
        .map_or(0, |(_, lvl)| *lvl as i32)
}

/// Scores a piece the way AutoArmor does: protection enchants, unbreaking, mending and raw
/// armor points approximated from the material name.
pub fn score(settings: &AutoArmorSettings, piece: &Piece) -> i32 {
    let preferred = match settings.preferred_protection {
        1 => "minecraft:blast_protection",
        2 => "minecraft:fire_protection",
        3 => "minecraft:projectile_protection",
        _ => "minecraft:protection",
    };
    let protection = if settings.blast_leggings && piece.slot == ArmorSlot::Legs {
        "minecraft:blast_protection"
    } else {
        preferred
    };
    let mut score = 3 * level(piece, protection);
    for id in [
        "minecraft:protection",
        "minecraft:blast_protection",
        "minecraft:fire_protection",
        "minecraft:projectile_protection",
        "minecraft:unbreaking",
    ] {
        score += level(piece, id);
    }
    score += 2 * level(piece, "minecraft:mending");
    let path = piece.item_id.strip_prefix("minecraft:").unwrap_or(&piece.item_id);
    score += match path.split('_').next().unwrap_or("") {
        "netherite" => 20,
        "diamond" => 16,
        "iron" => 12,
        "chainmail" => 10,
        "golden" => 8,
        "leather" => 4,
        "turtle" => 14,
        _ => 0,
    };
    score
}

/// The best piece for each slot, from the candidates. `None` means nothing to equip.
pub fn best_pieces(settings: &AutoArmorSettings, pieces: &[Piece]) -> Vec<Piece> {
    let mut best: [Option<Piece>; 4] = [None, None, None, None];
    for piece in pieces {
        if settings.anti_break
            && piece.max_damage > 0
            && piece.max_damage.saturating_sub(piece.damage) <= 10
        {
            continue;
        }
        if piece.item_id == "minecraft:elytra" && settings.ignore_elytra {
            continue;
        }
        let index = SLOTS.iter().position(|&slot| slot == piece.slot).unwrap_or(0);
        let better = best[index]
            .as_ref()
            .is_none_or(|current| score(settings, piece) > score(settings, current));
        if better {
            best[index] = Some(piece.clone());
        }
    }
    best.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(slot: ArmorSlot, id: &str, enchants: &[(&str, u32)]) -> Piece {
        Piece {
            inventory_slot: 10,
            item_id: id.into(),
            slot,
            damage: 0,
            max_damage: 500,
            enchantments: enchants
                .iter()
                .map(|(e, l)| ((*e).to_string(), *l))
                .collect(),
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoArmorSettings::from_settings(settings),
            AutoArmorSettings::default()
        );
    }

    #[test]
    fn armor_slots_match() {
        assert_eq!(armor_slot("minecraft:diamond_helmet"), Some(ArmorSlot::Head));
        assert_eq!(armor_slot("minecraft:netherite_chestplate"), Some(ArmorSlot::Chest));
        assert_eq!(armor_slot("minecraft:iron_leggings"), Some(ArmorSlot::Legs));
        assert_eq!(armor_slot("minecraft:golden_boots"), Some(ArmorSlot::Feet));
        assert_eq!(armor_slot("minecraft:stone"), None);
    }

    #[test]
    fn picks_the_highest_scoring_piece_per_slot() {
        let settings = AutoArmorSettings::default();
        let pieces = vec![
            piece(ArmorSlot::Head, "minecraft:iron_helmet", &[]),
            piece(ArmorSlot::Head, "minecraft:diamond_helmet", &[("minecraft:protection", 2)]),
            piece(ArmorSlot::Feet, "minecraft:diamond_boots", &[]),
        ];
        let best = best_pieces(&settings, &pieces);
        assert_eq!(best.len(), 2);
        assert_eq!(best[0].item_id, "minecraft:diamond_helmet");
        assert_eq!(best[1].item_id, "minecraft:diamond_boots");
    }

    #[test]
    fn anti_break_skips_nearly_broken_pieces() {
        let settings = AutoArmorSettings { anti_break: true, ..AutoArmorSettings::default() };
        let mut worn = piece(ArmorSlot::Head, "minecraft:diamond_helmet", &[]);
        worn.damage = 495;
        assert!(best_pieces(&settings, &[worn]).is_empty());
    }
}
