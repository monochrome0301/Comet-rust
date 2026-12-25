//! AutoAnvil's pure decision: where to drop anvils above a target and a button at its feet.

use crate::core::settings::Settings;

pub const MODULE: &str = "auto_anvil";
pub const PRIORITIES: [&str; 2] = ["lowest_health", "closest"];

pub fn is_anvil_item(id: &str) -> bool {
    matches!(
        id,
        "minecraft:anvil" | "minecraft:chipped_anvil" | "minecraft:damaged_anvil"
    )
}

pub fn is_button_or_plate(id: &str) -> bool {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    path.ends_with("_button") || path.ends_with("_pressure_plate") || path == "stone_pressure_plate"
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoAnvilSettings {
    pub target_range: f64,
    pub priority: usize,
    pub height: i32,
    pub delay: u32,
    pub place_at_feet: bool,
    pub multi_place: bool,
    pub toggle_on_break: bool,
    pub rotate: bool,
}

impl Default for AutoAnvilSettings {
    fn default() -> Self {
        Self {
            target_range: 4.0,
            priority: 0,
            height: 2,
            delay: 10,
            place_at_feet: true,
            multi_place: true,
            toggle_on_break: false,
            rotate: true,
        }
    }
}

impl AutoAnvilSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            target_range: settings.number("target-range").unwrap_or(d.target_range),
            priority: settings.choice("target-priority").unwrap_or(d.priority),
            height: settings.number("height").unwrap_or(d.height.into()) as i32,
            delay: settings.number("delay").unwrap_or(d.delay.into()) as u32,
            place_at_feet: settings.toggle("place-at-feet").unwrap_or(d.place_at_feet),
            multi_place: settings.toggle("multi-place").unwrap_or(d.multi_place),
            toggle_on_break: settings.toggle("toggle-on-break").unwrap_or(d.toggle_on_break),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
        }
    }
}

/// Anvil positions above `target_feet`, from high to low, filtered to replaceable air.
pub fn anvil_positions(
    settings: &AutoAnvilSettings,
    target_feet: [i32; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut positions = Vec::new();
    let ceil = settings.height.max(2);
    for above in (2..=ceil).rev() {
        let pos = [target_feet[0], target_feet[1] + above, target_feet[2]];
        if block_at(pos).is_some_and(|id| crate::modules::combat::place::is_air(&id)) {
            positions.push(pos);
        }
    }
    if settings.place_at_feet {
        let below = [target_feet[0], target_feet[1] - 1, target_feet[2]];
        if block_at(below).is_some_and(|id| crate::modules::combat::place::is_air(&id)) {
            positions.push(below);
        }
    }
    positions
}

#[derive(Debug, Default)]
pub struct AutoAnvilState {
    timer: u32,
    target_empty_helmet: bool,
}

impl AutoAnvilState {
    pub fn reset(&mut self) {
        self.timer = 0;
        self.target_empty_helmet = false;
    }

    pub fn set_target_helmet(&mut self, empty: bool) {
        self.target_empty_helmet = empty;
    }

    pub fn should_toggle_off(&self, settings: &AutoAnvilSettings) -> bool {
        settings.toggle_on_break && self.target_empty_helmet
    }

    /// True when the placement delay has elapsed; resets the timer when it has.
    pub fn ready(&mut self, settings: &AutoAnvilSettings) -> bool {
        if self.timer >= settings.delay {
            self.timer = 0;
            true
        } else {
            self.timer += 1;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AutoAnvilSettings::from_settings(settings),
            AutoAnvilSettings::default()
        );
    }

    #[test]
    fn anvil_positions_go_high_to_low_and_include_feet() {
        let settings = AutoAnvilSettings::default();
        let feet = [0, 64, 0];
        let positions = anvil_positions(&settings, feet, |_| Some("minecraft:air".into()));
        assert_eq!(positions, vec![[0, 66, 0], [0, 63, 0]]);
    }

    #[test]
    fn button_and_anvil_ids_match() {
        assert!(is_button_or_plate("minecraft:oak_button"));
        assert!(is_button_or_plate("minecraft:oak_pressure_plate"));
        assert!(!is_button_or_plate("minecraft:stone"));
        assert!(is_anvil_item("minecraft:anvil"));
        assert!(!is_anvil_item("minecraft:iron_block"));
    }

    #[test]
    fn delay_gates_placements() {
        let settings = AutoAnvilSettings { delay: 2, ..AutoAnvilSettings::default() };
        let mut state = AutoAnvilState::default();
        assert!(!state.ready(&settings));
        assert!(!state.ready(&settings));
        assert!(state.ready(&settings));
    }
}
