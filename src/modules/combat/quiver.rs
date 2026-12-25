//! Quiver's pure decision: hold a bow aimed at your own feet to apply tipped arrows.

use crate::core::settings::Settings;

pub const MODULE: &str = "quiver";
pub const BOW_ID: &str = "minecraft:bow";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuiverSettings {
    pub cooldown: u32,
    pub check_effects: bool,
    pub silent_bow: bool,
    pub only_in_holes: bool,
    pub only_on_ground: bool,
    pub min_health: f64,
}

impl Default for QuiverSettings {
    fn default() -> Self {
        Self {
            cooldown: 10,
            check_effects: true,
            silent_bow: true,
            only_in_holes: true,
            only_on_ground: true,
            min_health: 10.0,
        }
    }
}

impl QuiverSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            cooldown: settings.number("cooldown").unwrap_or(d.cooldown.into()) as u32,
            check_effects: settings.toggle("check-effects").unwrap_or(d.check_effects),
            silent_bow: settings.toggle("silent-bow").unwrap_or(d.silent_bow),
            only_in_holes: settings.toggle("only-in-holes").unwrap_or(d.only_in_holes),
            only_on_ground: settings.toggle("only-on-ground").unwrap_or(d.only_on_ground),
            min_health: settings.number("min-health").unwrap_or(d.min_health),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuiverInput {
    pub bow_slot: Option<u8>,
    pub has_tipped_arrow: bool,
    pub health: f32,
    pub on_ground: bool,
    pub in_hole: bool,
    pub using_ticks: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuiverAction {
    None,
    /// Select the bow and hold use.
    Hold { slot: u8 },
    /// Let go so the drawn arrow fires.
    Release,
}

#[derive(Debug, Default)]
pub struct QuiverState {
    cooldown: u32,
}

impl QuiverState {
    pub fn reset(&mut self) {
        self.cooldown = 0;
    }

    pub fn step(&mut self, settings: &QuiverSettings, input: &QuiverInput) -> QuiverAction {
        let Some(slot) = input.bow_slot else {
            return QuiverAction::None;
        };
        if !input.has_tipped_arrow
            || (input.health as f64) < settings.min_health
            || (settings.only_on_ground && !input.on_ground)
            || (settings.only_in_holes && !input.in_hole)
        {
            return QuiverAction::None;
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return QuiverAction::None;
        }
        if input.using_ticks.is_some_and(|ticks| ticks >= 4) {
            self.cooldown = settings.cooldown.max(1);
            return QuiverAction::Release;
        }
        QuiverAction::Hold { slot }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> QuiverInput {
        QuiverInput {
            bow_slot: Some(2),
            has_tipped_arrow: true,
            health: 20.0,
            on_ground: true,
            in_hole: true,
            using_ticks: None,
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            QuiverSettings::from_settings(settings),
            QuiverSettings::default()
        );
    }

    #[test]
    fn holds_and_releases_after_charging() {
        let settings = QuiverSettings::default();
        let mut state = QuiverState::default();
        assert_eq!(state.step(&settings, &input()), QuiverAction::Hold { slot: 2 });
        let mut charged = input();
        charged.using_ticks = Some(5);
        assert_eq!(state.step(&settings, &charged), QuiverAction::Release);
        for _ in 0..settings.cooldown {
            assert_eq!(state.step(&settings, &input()), QuiverAction::None);
        }
        assert_eq!(state.step(&settings, &input()), QuiverAction::Hold { slot: 2 });
    }

    #[test]
    fn safety_checks_pause_it() {
        let settings = QuiverSettings::default();
        let mut state = QuiverState::default();
        let mut not_in_hole = input();
        not_in_hole.in_hole = false;
        assert_eq!(state.step(&settings, &not_in_hole), QuiverAction::None);

        let mut low = input();
        low.health = 4.0;
        assert_eq!(state.step(&settings, &low), QuiverAction::None);

        let mut no_arrow = input();
        no_arrow.has_tipped_arrow = false;
        assert_eq!(state.step(&settings, &no_arrow), QuiverAction::None);
    }
}
