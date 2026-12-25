//! AutoEXP's pure decision: which Mending gear to repair and which exp bottle to throw.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_exp";
pub const MODES: [&str; 3] = ["armor", "hands", "both"];
pub const MENDING_ID: &str = "minecraft:mending";
pub const EXP_BOTTLE_ID: &str = "minecraft:experience_bottle";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpMode {
    Armor,
    Hands,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairSlot {
    Head,
    Chest,
    Legs,
    Feet,
    MainHand,
    OffHand,
}

impl RepairSlot {
    pub fn is_armor(self) -> bool {
        matches!(self, Self::Head | Self::Chest | Self::Legs | Self::Feet)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepairCandidate {
    pub slot: RepairSlot,
    pub mending: bool,
    pub damage: u32,
    pub max_damage: u32,
}

/// Whether the candidate is a damaged Mending item at or below `threshold` percent.
pub fn needs_repair(candidate: &RepairCandidate, threshold: f32) -> bool {
    candidate.mending
        && candidate.max_damage > 0
        && candidate.max_damage.saturating_sub(candidate.damage) as f32 * 100.0
            / candidate.max_damage as f32
            <= threshold
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoExpSettings {
    pub mode: ExpMode,
    pub replenish: bool,
    pub only_ground: bool,
    /// Hotbar slot (0..=8) backpack bottles are moved into.
    pub exp_slot: u8,
    pub min_threshold: f32,
    pub max_threshold: f32,
}

impl Default for AutoExpSettings {
    fn default() -> Self {
        Self {
            mode: ExpMode::Both,
            replenish: true,
            only_ground: false,
            exp_slot: 5,
            min_threshold: 30.0,
            max_threshold: 80.0,
        }
    }
}

impl AutoExpSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        let mode = match settings.choice("mode").unwrap_or(2) {
            0 => ExpMode::Armor,
            1 => ExpMode::Hands,
            _ => ExpMode::Both,
        };
        Self {
            mode,
            replenish: settings
                .toggle("replenish")
                .unwrap_or(defaults.replenish),
            only_ground: settings
                .toggle("only-on-ground")
                .unwrap_or(defaults.only_ground),
            exp_slot: settings
                .number("exp-slot")
                .unwrap_or(6.0)
                .clamp(1.0, 9.0) as u8
                - 1,
            min_threshold: settings
                .number("min-threshold")
                .unwrap_or(defaults.min_threshold.into()) as f32,
            max_threshold: settings
                .number("max-threshold")
                .unwrap_or(defaults.max_threshold.into()) as f32,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoExpInput {
    pub on_ground: bool,
    pub candidates: Vec<RepairCandidate>,
    pub exp_hotbar: Option<u8>,
    pub exp_backpack: Option<u8>,
    pub selected: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoExpAction {
    None,
    /// Throw the bottle in `slot`; `from` is the backpack slot to move into it first, and
    /// `restore` the selected hotbar slot to put back afterwards.
    Throw {
        slot: u8,
        from: Option<u8>,
        restore: Option<u8>,
    },
}

#[derive(Debug, Default)]
pub struct AutoExpState {
    repairing: Option<RepairSlot>,
}

impl AutoExpState {
    pub fn reset(&mut self) {
        self.repairing = None;
    }

    fn allowed(mode: ExpMode, slot: RepairSlot) -> bool {
        match mode {
            ExpMode::Armor => slot.is_armor(),
            ExpMode::Hands => !slot.is_armor(),
            ExpMode::Both => true,
        }
    }

    pub fn step(&mut self, settings: &AutoExpSettings, input: &AutoExpInput) -> AutoExpAction {
        if settings.only_ground && !input.on_ground {
            return AutoExpAction::None;
        }
        let find = |slot: RepairSlot| input.candidates.iter().find(|c| c.slot == slot);
        if let Some(slot) = self.repairing
            && !find(slot).is_some_and(|c| needs_repair(c, settings.max_threshold))
        {
            self.repairing = None;
        }
        if self.repairing.is_none() {
            self.repairing = input
                .candidates
                .iter()
                .find(|c| {
                    Self::allowed(settings.mode, c.slot)
                        && needs_repair(c, settings.min_threshold)
                })
                .map(|c| c.slot);
        }
        let Some(target) = self.repairing else {
            return AutoExpAction::None;
        };
        if !find(target).is_some_and(|c| needs_repair(c, settings.max_threshold)) {
            self.repairing = None;
            return AutoExpAction::None;
        }
        let (slot, from) = if let Some(hotbar) = input.exp_hotbar {
            (hotbar, None)
        } else if settings.replenish && let Some(backpack) = input.exp_backpack {
            (settings.exp_slot, Some(backpack))
        } else {
            return AutoExpAction::None;
        };
        let restore = (input.selected != slot).then_some(input.selected);
        AutoExpAction::Throw { slot, from, restore }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(slot: RepairSlot, remaining_percent: u32) -> RepairCandidate {
        RepairCandidate {
            slot,
            mending: true,
            damage: 100 - remaining_percent,
            max_damage: 100,
        }
    }

    fn input(candidates: Vec<RepairCandidate>) -> AutoExpInput {
        AutoExpInput {
            on_ground: true,
            candidates,
            exp_hotbar: Some(2),
            exp_backpack: Some(20),
            selected: 0,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoExpSettings::from_settings(settings),
            AutoExpSettings::default()
        );
    }

    #[test]
    fn needs_repair_checks_mending_durability_and_threshold() {
        assert!(needs_repair(&candidate(RepairSlot::Head, 30), 30.0));
        assert!(!needs_repair(&candidate(RepairSlot::Head, 31), 30.0));
        let mut plain = candidate(RepairSlot::Head, 5);
        plain.mending = false;
        assert!(!needs_repair(&plain, 30.0));
        let broken = RepairCandidate {
            slot: RepairSlot::Head,
            mending: true,
            damage: 0,
            max_damage: 0,
        };
        assert!(!needs_repair(&broken, 100.0));
    }

    #[test]
    fn starts_at_min_and_stops_at_max() {
        let settings = AutoExpSettings::default();
        let mut state = AutoExpState::default();

        assert_eq!(
            state.step(&settings, &input(vec![candidate(RepairSlot::Chest, 50)])),
            AutoExpAction::None
        );

        let mut current = input(vec![candidate(RepairSlot::Chest, 20)]);
        assert_eq!(
            state.step(&settings, &current),
            AutoExpAction::Throw {
                slot: 2,
                from: None,
                restore: Some(0),
            }
        );
        assert_eq!(state.repairing, Some(RepairSlot::Chest));

        current.candidates = vec![candidate(RepairSlot::Chest, 60)];
        assert!(matches!(
            state.step(&settings, &current),
            AutoExpAction::Throw { .. }
        ));

        current.candidates = vec![candidate(RepairSlot::Chest, 81)];
        assert_eq!(state.step(&settings, &current), AutoExpAction::None);
        assert_eq!(state.repairing, None);
    }

    #[test]
    fn mode_selects_armor_or_hands() {
        let candidates = vec![
            candidate(RepairSlot::Head, 10),
            candidate(RepairSlot::MainHand, 10),
        ];
        let mut state = AutoExpState::default();
        let hands = AutoExpSettings {
            mode: ExpMode::Hands,
            ..AutoExpSettings::default()
        };
        assert!(matches!(
            state.step(&hands, &input(candidates.clone())),
            AutoExpAction::Throw { .. }
        ));
        assert_eq!(state.repairing, Some(RepairSlot::MainHand));

        state.reset();
        let armor = AutoExpSettings {
            mode: ExpMode::Armor,
            ..AutoExpSettings::default()
        };
        state.step(&armor, &input(candidates));
        assert_eq!(state.repairing, Some(RepairSlot::Head));
    }

    #[test]
    fn backpack_bottles_need_replenish_and_a_hotbar_one_wins() {
        let settings = AutoExpSettings {
            exp_slot: 4,
            ..AutoExpSettings::default()
        };
        let mut state = AutoExpState::default();
        let mut current = input(vec![candidate(RepairSlot::Feet, 5)]);
        current.exp_hotbar = None;
        assert_eq!(
            state.step(&settings, &current),
            AutoExpAction::Throw {
                slot: 4,
                from: Some(20),
                restore: Some(0),
            }
        );

        let no_replenish = AutoExpSettings {
            replenish: false,
            ..settings
        };
        assert_eq!(
            state.step(&no_replenish, &current),
            AutoExpAction::None
        );

        current.exp_hotbar = Some(7);
        assert_eq!(
            state.step(&no_replenish, &current),
            AutoExpAction::Throw {
                slot: 7,
                from: None,
                restore: Some(0),
            }
        );
    }

    #[test]
    fn only_ground_waits_and_missing_bottles_do_nothing() {
        let settings = AutoExpSettings {
            only_ground: true,
            ..AutoExpSettings::default()
        };
        let mut state = AutoExpState::default();
        let mut current = input(vec![candidate(RepairSlot::Legs, 5)]);
        current.on_ground = false;
        assert_eq!(state.step(&settings, &current), AutoExpAction::None);

        current.on_ground = true;
        current.exp_hotbar = None;
        current.exp_backpack = None;
        assert_eq!(state.step(&settings, &current), AutoExpAction::None);
    }
}
