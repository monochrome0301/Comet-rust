//! Surround's pure decision: which blocks to place around your feet.

use crate::core::settings::Settings;
use crate::modules::combat::place;

pub const MODULE: &str = "surround";
pub const CENTERS: [&str; 3] = ["never", "incomplete", "always"];

pub fn is_block_item(id: &str) -> bool {
    matches!(
        id,
        "minecraft:obsidian" | "minecraft:crying_obsidian" | "minecraft:netherite_block"
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurroundSettings {
    pub delay: u32,
    pub blocks_per_tick: u32,
    pub center: usize,
    pub double_height: bool,
    pub only_on_ground: bool,
    pub air_place: bool,
    pub rotate: bool,
    pub protect: bool,
    pub toggle_on_y_change: bool,
    pub toggle_on_complete: bool,
}

impl Default for SurroundSettings {
    fn default() -> Self {
        Self {
            delay: 0,
            blocks_per_tick: 1,
            center: 1,
            double_height: false,
            only_on_ground: true,
            air_place: true,
            rotate: true,
            protect: true,
            toggle_on_y_change: true,
            toggle_on_complete: false,
        }
    }
}

impl SurroundSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            delay: settings.number("delay").unwrap_or(d.delay.into()) as u32,
            blocks_per_tick: settings.number("blocks-per-tick").unwrap_or(d.blocks_per_tick.into()) as u32,
            center: settings.choice("center").unwrap_or(d.center),
            double_height: settings.toggle("double-height").unwrap_or(d.double_height),
            only_on_ground: settings.toggle("only-on-ground").unwrap_or(d.only_on_ground),
            air_place: settings.toggle("air-place").unwrap_or(d.air_place),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            protect: settings.toggle("protect").unwrap_or(d.protect),
            toggle_on_y_change: settings.toggle("toggle-on-y-change").unwrap_or(d.toggle_on_y_change),
            toggle_on_complete: settings.toggle("toggle-on-complete").unwrap_or(d.toggle_on_complete),
        }
    }
}

/// Missing surround positions around `feet`, in placement order (feet first, then head).
pub fn surround_positions(
    settings: &SurroundSettings,
    feet: [i32; 3],
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for offset in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        let pos = [feet[0] + offset[0], feet[1], feet[2] + offset[2]];
        if block_at(pos).is_some_and(|id| place::is_air(&id)) {
            out.push(pos);
        }
    }
    if settings.double_height {
        for offset in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
            let pos = [feet[0] + offset[0], feet[1] + 1, feet[2] + offset[2]];
            if block_at(pos).is_some_and(|id| place::is_air(&id)) {
                out.push(pos);
            }
        }
    }
    out
}

#[derive(Debug, Default)]
pub struct SurroundState {
    start_y: Option<i32>,
    timer: u32,
}

impl SurroundState {
    pub fn reset(&mut self) {
        self.start_y = None;
        self.timer = 0;
    }

    /// Records the starting y level on the first call; true when it changed since.
    pub fn y_changed(&mut self, feet_y: i32) -> bool {
        match self.start_y {
            None => {
                self.start_y = Some(feet_y);
                false
            }
            Some(start) => start != feet_y,
        }
    }

    pub fn ready(&mut self, settings: &SurroundSettings) -> bool {
        if self.timer < settings.delay {
            self.timer += 1;
            false
        } else {
            self.timer = 0;
            true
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
            SurroundSettings::from_settings(settings),
            SurroundSettings::default()
        );
    }

    #[test]
    fn lists_missing_feet_and_head_positions() {
        let settings = SurroundSettings {
            double_height: true,
            ..SurroundSettings::default()
        };
        let positions = surround_positions(&settings, [0, 64, 0], |pos| {
            Some(if pos == [1, 64, 0] {
                "minecraft:obsidian".into()
            } else {
                "minecraft:air".into()
            })
        });
        assert_eq!(positions.len(), 7);
        assert!(!positions.contains(&[1, 64, 0]));
        assert!(positions.contains(&[1, 65, 0]));
    }

    #[test]
    fn y_change_detection_and_delay() {
        let mut state = SurroundState::default();
        assert!(!state.y_changed(64));
        assert!(!state.y_changed(64));
        assert!(state.y_changed(65));

        let settings = SurroundSettings { delay: 1, ..SurroundSettings::default() };
        let mut state = SurroundState::default();
        assert!(!state.ready(&settings));
        assert!(state.ready(&settings));
    }
}
