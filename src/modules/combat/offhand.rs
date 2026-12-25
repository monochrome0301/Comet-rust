//! Offhand's pure decision: which item to hold in the offhand and from which slot.

use crate::core::settings::Settings;

pub const MODULE: &str = "offhand";
pub const ITEMS: [&str; 5] = ["crystal", "gapple", "egap", "totem", "potion"];

pub fn item_id_for(choice: usize) -> &'static str {
    match choice {
        0 => "minecraft:end_crystal",
        1 => "minecraft:golden_apple",
        2 => "minecraft:enchanted_golden_apple",
        3 => "minecraft:totem_of_undying",
        _ => "potion",
    }
}

pub fn matches_item(item_id: &str, choice: usize) -> bool {
    if choice == 4 {
        item_id.contains("potion")
    } else {
        item_id == item_id_for(choice)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffhandSettings {
    pub item: usize,
    pub hotbar: bool,
    pub min_health: f64,
    pub elytra: bool,
    pub falling: bool,
    pub explosion: bool,
    pub delay: u32,
}

impl Default for OffhandSettings {
    fn default() -> Self {
        Self {
            item: 0,
            hotbar: false,
            min_health: 10.0,
            elytra: false,
            falling: false,
            explosion: true,
            delay: 0,
        }
    }
}

impl OffhandSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            item: settings.choice("item").unwrap_or(d.item),
            hotbar: settings.toggle("hotbar").unwrap_or(d.hotbar),
            min_health: settings.number("min-health").unwrap_or(d.min_health),
            elytra: settings.toggle("elytra").unwrap_or(d.elytra),
            falling: settings.toggle("falling").unwrap_or(d.falling),
            explosion: settings.toggle("explosion").unwrap_or(d.explosion),
            delay: settings.number("item-switch-delay").unwrap_or(d.delay.into()) as u32,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OffhandInput {
    /// Id of the item currently in the offhand, if any.
    pub offhand_id: Option<String>,
    /// Preferred item's hotbar slot, if any.
    pub hotbar_item: Option<u8>,
    /// Preferred item's backpack slot, if any.
    pub backpack_item: Option<u8>,
    /// Totem's hotbar slot, if any.
    pub hotbar_totem: Option<u8>,
    /// Totem's backpack slot, if any.
    pub backpack_totem: Option<u8>,
    pub selected: u8,
    pub health: f32,
    pub absorption: f32,
    pub fall_flying: bool,
    pub on_ground: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffhandAction {
    None,
    /// Select `slot`, swap it with the offhand, then put `restore` back.
    SwapOffhand { slot: u8, restore: Option<u8> },
    /// Pull a backpack stack into hotbar slot 0.
    PullToHotbar { slot: u8 },
}

#[derive(Debug, Default)]
pub struct OffhandState {
    cooldown: u32,
}

impl OffhandState {
    pub fn reset(&mut self) {
        self.cooldown = 0;
    }

    pub fn step(&mut self, settings: &OffhandSettings, input: &OffhandInput) -> OffhandAction {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return OffhandAction::None;
        }
        let low = input.health + input.absorption <= settings.min_health as f32;
        let ely = settings.elytra && input.fall_flying;
        let falling = settings.falling && !input.on_ground;
        let want_totem = low || ely || falling;
        let desired_choice = if want_totem { 3 } else { settings.item };
        if input
            .offhand_id
            .as_deref()
            .is_some_and(|id| matches_item(id, desired_choice))
        {
            return OffhandAction::None;
        }
        let (hotbar, backpack) = if want_totem {
            (input.hotbar_totem, input.backpack_totem)
        } else {
            (input.hotbar_item, input.backpack_item)
        };
        self.cooldown = settings.delay.max(1);
        if let Some(slot) = hotbar {
            let restore = (input.selected != slot).then_some(input.selected);
            return OffhandAction::SwapOffhand { slot, restore };
        }
        if let Some(slot) = backpack {
            return OffhandAction::PullToHotbar { slot };
        }
        OffhandAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> OffhandInput {
        OffhandInput {
            offhand_id: None,
            hotbar_item: Some(4),
            backpack_item: Some(20),
            hotbar_totem: Some(7),
            backpack_totem: None,
            selected: 0,
            health: 20.0,
            absorption: 0.0,
            fall_flying: false,
            on_ground: true,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            OffhandSettings::from_settings(settings),
            OffhandSettings::default()
        );
    }

    #[test]
    fn item_ids_match() {
        assert_eq!(item_id_for(0), "minecraft:end_crystal");
        assert!(matches_item("minecraft:splash_potion", 4));
        assert!(matches_item("minecraft:lingering_potion", 4));
        assert!(!matches_item("minecraft:golden_apple", 2));
    }

    #[test]
    fn low_health_switches_to_a_totem() {
        let settings = OffhandSettings::default();
        let mut state = OffhandState::default();
        let mut low = input();
        low.health = 6.0;
        assert_eq!(
            state.step(&settings, &low),
            OffhandAction::SwapOffhand {
                slot: 7,
                restore: Some(0)
            }
        );
    }

    #[test]
    fn healthy_switches_to_the_preferred_item() {
        let settings = OffhandSettings::default();
        let mut state = OffhandState::default();
        assert_eq!(
            state.step(&settings, &input()),
            OffhandAction::SwapOffhand {
                slot: 4,
                restore: Some(0)
            }
        );
    }

    #[test]
    fn elytra_needs_the_toggle() {
        let settings = OffhandSettings::default();
        let mut state = OffhandState::default();
        let mut flying = input();
        flying.fall_flying = true;
        assert_eq!(
            state.step(&settings, &flying),
            OffhandAction::SwapOffhand {
                slot: 4,
                restore: Some(0)
            }
        );
        let settings = OffhandSettings { elytra: true, ..OffhandSettings::default() };
        let mut state = OffhandState::default();
        assert_eq!(
            state.step(&settings, &flying),
            OffhandAction::SwapOffhand {
                slot: 7,
                restore: Some(0)
            }
        );
    }
}
