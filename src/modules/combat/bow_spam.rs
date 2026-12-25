//! BowSpam's pure decision: charge and release bows, fire loaded crossbows.

use crate::core::settings::Settings;

pub const MODULE: &str = "bow_spam";
pub const BOW_ID: &str = "minecraft:bow";
pub const CROSSBOW_ID: &str = "minecraft:crossbow";

/// Vanilla arrows: `minecraft:arrow`, `minecraft:spectral_arrow`, `minecraft:tipped_arrow`.
pub fn is_arrow(item_id: &str) -> bool {
    item_id.ends_with("arrow")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowSpamSettings {
    pub charge: i32,
    pub when_holding_right_click: bool,
    pub spam_crossbows: bool,
    pub crossbow_delay: u32,
    pub search_inventory: bool,
}

impl Default for BowSpamSettings {
    fn default() -> Self {
        Self {
            charge: 5,
            when_holding_right_click: false,
            spam_crossbows: true,
            crossbow_delay: 10,
            search_inventory: true,
        }
    }
}

impl BowSpamSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            charge: settings.number("charge").unwrap_or(defaults.charge.into()) as i32,
            when_holding_right_click: settings
                .toggle("when-holding-right-click")
                .unwrap_or(defaults.when_holding_right_click),
            spam_crossbows: settings
                .toggle("spam-crossbows")
                .unwrap_or(defaults.spam_crossbows),
            crossbow_delay: settings
                .number("crossbow-delay")
                .unwrap_or(defaults.crossbow_delay.into()) as u32,
            search_inventory: settings
                .toggle("search-inventory")
                .unwrap_or(defaults.search_inventory),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BowSpamInput {
    /// Loaded crossbow slot: hotbar, or anywhere in the inventory when searching.
    pub crossbow_slot: Option<u8>,
    /// Hotbar slot that may hold a backpack crossbow (empty, crossbow or arrow).
    pub crossbow_target: Option<u8>,
    pub bow_in_hands: bool,
    pub using_ticks: Option<i32>,
    pub use_down: bool,
    pub has_arrows: bool,
    pub selected: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BowSpamAction {
    None,
    /// Select `slot` and click use; swap `from` into it first and restore `restore` after.
    ShootCrossbow {
        slot: u8,
        from: Option<u8>,
        restore: Option<u8>,
    },
    /// Hold the vanilla use key down.
    HoldUse,
    /// Let the use key up, releasing the drawn bow.
    ReleaseUse,
}

#[derive(Debug, Default)]
pub struct BowSpamState {
    was_holding: bool,
    cooldown: u32,
}

impl BowSpamState {
    pub fn reset(&mut self) {
        self.was_holding = false;
        self.cooldown = 0;
    }

    pub fn was_holding(&self) -> bool {
        self.was_holding
    }

    fn release(&mut self) -> BowSpamAction {
        if self.was_holding {
            self.was_holding = false;
            BowSpamAction::ReleaseUse
        } else {
            BowSpamAction::None
        }
    }

    pub fn step(&mut self, settings: &BowSpamSettings, input: &BowSpamInput) -> BowSpamAction {
        if settings.spam_crossbows
            && let Some(slot) = input.crossbow_slot
        {
            if self.cooldown > 0 {
                self.cooldown -= 1;
                return BowSpamAction::None;
            }
            let (slot, from) = if slot < 9 {
                (slot, None)
            } else {
                match input
                    .crossbow_target
                    .filter(|&target| target < 9)
                {
                    Some(target) => (target, Some(slot)),
                    None => return BowSpamAction::None,
                }
            };
            // At least a tick of rest: the queued use click runs on the next client tick.
            self.cooldown = settings.crossbow_delay.max(1);
            return BowSpamAction::ShootCrossbow {
                slot,
                from,
                restore: (input.selected != slot).then_some(input.selected),
            };
        }
        if !input.has_arrows {
            return self.release();
        }
        if settings.when_holding_right_click && !input.use_down {
            return self.release();
        }
        if !input.bow_in_hands {
            return self.release();
        }
        if input
            .using_ticks
            .is_some_and(|ticks| ticks >= settings.charge)
        {
            self.was_holding = false;
            return BowSpamAction::ReleaseUse;
        }
        self.was_holding = true;
        BowSpamAction::HoldUse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> BowSpamInput {
        BowSpamInput {
            crossbow_slot: None,
            crossbow_target: None,
            bow_in_hands: true,
            using_ticks: None,
            use_down: true,
            has_arrows: true,
            selected: 0,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BowSpamSettings::from_settings(settings),
            BowSpamSettings::default()
        );
    }

    #[test]
    fn arrow_ids_match() {
        assert!(is_arrow("minecraft:arrow"));
        assert!(is_arrow("minecraft:spectral_arrow"));
        assert!(is_arrow("minecraft:tipped_arrow"));
        assert!(!is_arrow("minecraft:bow"));
    }

    #[test]
    fn charges_then_releases_at_the_charge_ticks() {
        let settings = BowSpamSettings::default();
        let mut state = BowSpamState::default();
        let mut current = input();
        assert_eq!(state.step(&settings, &current), BowSpamAction::HoldUse);
        assert!(state.was_holding());

        current.using_ticks = Some(4);
        assert_eq!(state.step(&settings, &current), BowSpamAction::HoldUse);

        current.using_ticks = Some(5);
        assert_eq!(state.step(&settings, &current), BowSpamAction::ReleaseUse);
        assert!(!state.was_holding());

        current.using_ticks = None;
        assert_eq!(state.step(&settings, &current), BowSpamAction::HoldUse);
    }

    #[test]
    fn without_arrows_or_bow_it_lets_use_go() {
        let settings = BowSpamSettings::default();
        let mut state = BowSpamState::default();
        assert_eq!(state.step(&settings, &input()), BowSpamAction::HoldUse);

        let mut no_arrows = input();
        no_arrows.has_arrows = false;
        assert_eq!(
            state.step(&settings, &no_arrows),
            BowSpamAction::ReleaseUse
        );
        assert!(!state.was_holding());

        let mut no_bow = input();
        no_bow.bow_in_hands = false;
        assert_eq!(state.step(&settings, &no_bow), BowSpamAction::None);
    }

    #[test]
    fn when_holding_right_click_needs_the_key() {
        let settings = BowSpamSettings {
            when_holding_right_click: true,
            ..BowSpamSettings::default()
        };
        let mut state = BowSpamState::default();
        let mut current = input();
        current.use_down = false;
        assert_eq!(state.step(&settings, &current), BowSpamAction::None);

        current.use_down = true;
        assert_eq!(state.step(&settings, &current), BowSpamAction::HoldUse);

        current.use_down = false;
        assert_eq!(state.step(&settings, &current), BowSpamAction::ReleaseUse);
    }

    #[test]
    fn loaded_crossbows_shoot_first_with_a_delay() {
        let settings = BowSpamSettings {
            crossbow_delay: 2,
            ..BowSpamSettings::default()
        };
        let mut state = BowSpamState::default();
        let mut current = input();
        current.crossbow_slot = Some(2);
        assert_eq!(
            state.step(&settings, &current),
            BowSpamAction::ShootCrossbow {
                slot: 2,
                from: None,
                restore: Some(0),
            }
        );
        for _ in 0..2 {
            assert_eq!(state.step(&settings, &current), BowSpamAction::None);
        }
        assert!(matches!(
            state.step(&settings, &current),
            BowSpamAction::ShootCrossbow { .. }
        ));
    }

    #[test]
    fn a_backpack_crossbow_needs_a_free_hotbar_slot() {
        let settings = BowSpamSettings::default();
        let mut state = BowSpamState::default();
        let mut current = input();
        current.crossbow_slot = Some(20);
        assert_eq!(state.step(&settings, &current), BowSpamAction::None);

        current.crossbow_target = Some(4);
        assert_eq!(
            state.step(&settings, &current),
            BowSpamAction::ShootCrossbow {
                slot: 4,
                from: Some(20),
                restore: Some(0),
            }
        );
    }

    #[test]
    fn loaded_crossbow_takes_priority_over_the_bow() {
        let settings = BowSpamSettings::default();
        let mut state = BowSpamState::default();
        let mut current = input();
        current.crossbow_slot = Some(2);
        current.selected = 2;
        assert_eq!(
            state.step(&settings, &current),
            BowSpamAction::ShootCrossbow {
                slot: 2,
                from: None,
                restore: None,
            }
        );
    }
}
