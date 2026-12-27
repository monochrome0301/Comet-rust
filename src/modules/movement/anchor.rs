//! Anchor's pure logic: find holes below and pull toward them.

use crate::core::settings::Settings;
use crate::modules::movement::{is_air_id, is_bed_block};

pub const MODULE: &str = "anchor";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorSettings {
    pub max_height: f64,
    pub min_pitch: f64,
    pub cancel_move: bool,
    pub pull: bool,
    pub pull_speed: f64,
}

impl Default for AnchorSettings {
    fn default() -> Self {
        Self {
            max_height: 10.0,
            min_pitch: 0.0,
            cancel_move: false,
            pull: false,
            pull_speed: 0.3,
        }
    }
}

impl AnchorSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            max_height: settings.number("max-height").unwrap_or(d.max_height),
            min_pitch: settings.number("min-pitch").unwrap_or(d.min_pitch),
            cancel_move: settings
                .toggle("cancel-jump-in-hole")
                .unwrap_or(d.cancel_move),
            pull: settings.toggle("pull").unwrap_or(d.pull),
            pull_speed: settings.number("pull-speed").unwrap_or(d.pull_speed),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnchorState {
    pub was_in_hole: bool,
    pub hole_x: i32,
    pub hole_z: i32,
    pub found_hole: bool,
    pub cancel_jump: bool,
    pub control_movement: bool,
    pub delta_x: f64,
    pub delta_z: f64,
}

fn is_hole_block(id: &str) -> bool {
    matches!(
        id,
        "minecraft:bedrock" | "minecraft:obsidian" | "minecraft:crying_obsidian"
    )
}

/// A hole at `(x, y, z)`: solid floor below and four solid walls around the feet level.
pub fn is_hole(block_at: impl Fn([i32; 3]) -> Option<String>, x: i32, y: i32, z: i32) -> bool {
    let solid = |p: [i32; 3]| block_at(p).is_some_and(|id| is_hole_block(&id));
    solid([x, y - 1, z])
        && solid([x + 1, y, z])
        && solid([x - 1, y, z])
        && solid([x, y, z + 1])
        && solid([x, y, z - 1])
}

/// The first hole under `feet` through air within `max_height`, if any.
pub fn find_hole(
    settings: &AnchorSettings,
    feet: [i32; 3],
    min_y: i32,
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Option<[i32; 2]> {
    let mut y = feet[1];
    for _ in 0..(settings.max_height as i32).max(0) {
        y -= 1;
        if y <= min_y {
            break;
        }
        let id = block_at([feet[0], y, feet[2]])?;
        if !is_air_id(&id) {
            break;
        }
        if is_hole(&block_at, feet[0], y, feet[2]) {
            return Some([feet[0], feet[2]]);
        }
    }
    None
}

/// Updates the hole state and returns the horizontal pull delta when over a hole.
pub fn step(
    settings: &AnchorSettings,
    state: &mut AnchorState,
    pos: [f64; 3],
    pitch: f32,
    min_y: i32,
    block_at: impl Fn([i32; 3]) -> Option<String>,
) -> Option<[f64; 2]> {
    let x = pos[0].floor() as i32;
    let y = pos[1].floor() as i32;
    let z = pos[2].floor() as i32;
    state.cancel_jump = false;
    state.control_movement = false;
    if is_hole(&block_at, x, y, z) {
        state.was_in_hole = true;
        state.hole_x = x;
        state.hole_z = z;
        return None;
    }
    if state.was_in_hole && state.hole_x == x && state.hole_z == z {
        return None;
    }
    if state.was_in_hole {
        state.was_in_hole = false;
    }
    if f64::from(pitch) < settings.min_pitch {
        state.found_hole = false;
        return None;
    }
    let hole = find_hole(settings, [x, y, z], min_y, block_at);
    state.found_hole = hole.is_some();
    let hole = hole?;
    let target_x = f64::from(hole[0]) + 0.5;
    let target_z = f64::from(hole[1]) + 0.5;
    state.control_movement = true;
    state.delta_x = (target_x - pos[0]).clamp(-0.05, 0.05);
    state.delta_z = (target_z - pos[2]).clamp(-0.05, 0.05);
    state.cancel_jump = settings.cancel_move && f64::from(pitch) >= settings.min_pitch;
    Some([state.delta_x, state.delta_z])
}

/// Whether a block id is a bed, used by ReverseStep's shared bed check.
pub fn _bed(id: &str) -> bool {
    is_bed_block(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hole_world(p: [i32; 3]) -> Option<String> {
        if p == [0, 63, 0]
            || p == [1, 64, 0]
            || p == [-1, 64, 0]
            || p == [0, 64, 1]
            || p == [0, 64, -1]
        {
            Some("minecraft:obsidian".into())
        } else if p[1] >= 64 {
            Some("minecraft:air".into())
        } else {
            Some("minecraft:stone".into())
        }
    }

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            AnchorSettings::from_settings(settings),
            AnchorSettings::default()
        );
    }

    #[test]
    fn finds_and_pulls_toward_hole() {
        let settings = AnchorSettings::default();
        let mut state = AnchorState::default();
        let delta = step(
            &settings,
            &mut state,
            [0.2, 65.0, 0.8],
            10.0,
            -64,
            hole_world,
        )
        .unwrap();
        assert!((delta[0] - 0.05).abs() < 1e-9);
        assert!((delta[1] + 0.05).abs() < 1e-9);
        assert!(state.found_hole);
    }

    #[test]
    fn pitch_below_min_ignores_hole() {
        let settings = AnchorSettings::default();
        let mut state = AnchorState::default();
        assert_eq!(
            step(&settings, &mut state, [0.2, 65.0, 0.2], -5.0, -64, hole_world),
            None
        );
    }
}
