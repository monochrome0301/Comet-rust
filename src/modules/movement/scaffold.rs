//! Scaffold's pure settings and block-target/placement helpers.
//!
//! Meteor's block list is a list setting; here it is a small choice with
//! "all" as the default, matching Meteor's empty blacklist (all blocks allowed).

use crate::core::settings::Settings;

pub const MODULE: &str = "scaffold";
pub const BLOCKS: [&str; 6] = [
    "all",
    "obsidian",
    "netherite_block",
    "cobblestone",
    "end_stone",
    "netherrack",
];
pub const BLOCK_FILTERS: [&str; 2] = ["blacklist", "whitelist"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaffoldSettings {
    pub blocks: usize,
    pub blocks_filter: usize,
    pub fast_tower: bool,
    pub tower_speed: f64,
    pub while_moving: bool,
    pub only_on_click: bool,
    pub swing: bool,
    pub auto_switch: bool,
    pub rotate: bool,
    pub air_place: bool,
    pub ahead_distance: f64,
    pub place_range: f64,
    pub radius: f64,
    pub blocks_per_tick: i32,
    pub render: bool,
    pub shape_mode: usize,
    pub side_color: u32,
    pub line_color: u32,
}

impl Default for ScaffoldSettings {
    fn default() -> Self {
        Self {
            blocks: 0,
            blocks_filter: 0,
            fast_tower: false,
            tower_speed: 0.5,
            while_moving: false,
            only_on_click: false,
            swing: false,
            auto_switch: true,
            rotate: true,
            air_place: false,
            ahead_distance: 0.0,
            place_range: 4.0,
            radius: 0.0,
            blocks_per_tick: 3,
            render: true,
            shape_mode: 2,
            side_color: 0xC589E8,
            line_color: 0xC589E8,
        }
    }
}

impl ScaffoldSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            blocks: settings.choice("blocks").unwrap_or(d.blocks),
            blocks_filter: settings
                .choice("blocks-filter")
                .unwrap_or(d.blocks_filter),
            fast_tower: settings.toggle("fast-tower").unwrap_or(d.fast_tower),
            tower_speed: settings
                .number("tower-speed")
                .unwrap_or(d.tower_speed),
            while_moving: settings
                .toggle("while-moving")
                .unwrap_or(d.while_moving),
            only_on_click: settings
                .toggle("only-on-click")
                .unwrap_or(d.only_on_click),
            swing: settings.toggle("swing").unwrap_or(d.swing),
            auto_switch: settings.toggle("auto-switch").unwrap_or(d.auto_switch),
            rotate: settings.toggle("rotate").unwrap_or(d.rotate),
            air_place: settings.toggle("air-place").unwrap_or(d.air_place),
            ahead_distance: settings
                .number("ahead-distance")
                .unwrap_or(d.ahead_distance),
            place_range: settings
                .number("closest-block-range")
                .unwrap_or(d.place_range),
            radius: settings.number("radius").unwrap_or(d.radius),
            blocks_per_tick: settings
                .number("blocks-per-tick")
                .unwrap_or(d.blocks_per_tick as f64) as i32,
            render: settings.toggle("render").unwrap_or(d.render),
            shape_mode: settings.choice("shape-mode").unwrap_or(d.shape_mode),
            side_color: settings.color("side-color").unwrap_or(d.side_color),
            line_color: settings.color("line-color").unwrap_or(d.line_color),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScaffoldState {
    pub tower_grounded: bool,
    pub target: Option<[i32; 3]>,
}

/// Whether a stack's block may be used by Scaffold.
pub fn valid_block(
    settings: &ScaffoldSettings,
    id: &str,
    full_block: bool,
    falling: bool,
    free_falling: bool,
) -> bool {
    if !full_block || id == "minecraft:air" {
        return false;
    }
    if falling && free_falling {
        return false;
    }
    let selected = match settings.blocks {
        1 => id == "minecraft:obsidian",
        2 => id == "minecraft:netherite_block",
        3 => id == "minecraft:cobblestone",
        4 => id == "minecraft:end_stone",
        5 => id == "minecraft:netherrack",
        _ => true,
    };
    if settings.blocks == 0 {
        true
    } else if settings.blocks_filter == 0 {
        !selected
    } else {
        selected
    }
}

/// The target block position for this tick, mirroring Meteor's tick target.
#[allow(clippy::too_many_arguments)]
pub fn target_position(
    settings: &ScaffoldSettings,
    pos: [f64; 3],
    velocity: [f64; 3],
    yaw: f32,
    player_block_y: i32,
    key_forward: bool,
    key_backward: bool,
    key_left: bool,
    key_right: bool,
    key_shift: bool,
    key_jump: bool,
    below_solid: bool,
    towering: bool,
) -> [i32; 3] {
    let vec = [
        pos[0] + velocity[0],
        pos[1] + velocity[1] - 0.75,
        pos[2] + velocity[2],
    ];
    let (bx, mut by, bz) = if settings.air_place {
        (vec[0].floor() as i32, vec[1].floor() as i32, vec[2].floor() as i32)
    } else {
        let mut x = pos[0];
        let mut z = pos[2];
        if settings.ahead_distance != 0.0
            && !towering
            && below_solid
            && (key_forward || key_backward || key_left || key_right)
        {
            let yaw = f64::from(yaw).to_radians();
            let dx = -yaw.sin() * settings.ahead_distance;
            let dz = yaw.cos() * settings.ahead_distance;
            if key_forward {
                x += dx;
                z += dz;
            }
            if key_backward {
                x -= dx;
                z -= dz;
            }
            if key_left {
                x += dz;
                z -= dx;
            }
            if key_right {
                x -= dz;
                z += dx;
            }
        }
        (x.floor() as i32, vec[1].floor() as i32, z.floor() as i32)
    };
    if key_shift && !key_jump && pos[1] + vec[1] > -1.0 {
        by -= 1;
    }
    if by >= player_block_y {
        by = player_block_y - 1;
    }
    [bx, by, bz]
}

/// Air-place candidate blocks around `center`, sorted near the player first.
pub fn radius_blocks(
    settings: &ScaffoldSettings,
    center: [i32; 3],
    player_pos: [f64; 3],
) -> Vec<[i32; 3]> {
    let r = settings.radius.floor() as i32;
    let mut blocks = Vec::new();
    for x in (center[0] - r)..=(center[0] + r) {
        for z in (center[2] - r)..=(center[2] + r) {
            let p = [x, center[1], z];
            let cx = f64::from(x) + 0.5;
            let cy = f64::from(center[1]) + 0.5;
            let cz = f64::from(z) + 0.5;
            let dist = ((player_pos[0] - cx).powi(2)
                + (player_pos[1] - cy).powi(2)
                + (player_pos[2] - cz).powi(2))
            .sqrt();
            if dist <= settings.radius || (x == center[0] && z == center[2]) {
                blocks.push(p);
            }
        }
    }
    blocks.sort_by(|a, b| {
        let da = squared_distance(player_pos, *a);
        let db = squared_distance(player_pos, *b);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });
    blocks
}

fn squared_distance(pos: [f64; 3], block: [i32; 3]) -> f64 {
    let dx = pos[0] - (f64::from(block[0]) + 0.5);
    let dy = pos[1] - (f64::from(block[1]) + 0.5);
    let dz = pos[2] - (f64::from(block[2]) + 0.5);
    dx * dx + dy * dy + dz * dz
}

/// Result of Scaffold's fast-tower velocity override.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerStep {
    pub velocity_y: f64,
    pub set_on_ground: bool,
}

/// Fast-tower velocity adjustment; `None` leaves velocity untouched.
pub fn fast_tower_step(
    settings: &ScaffoldSettings,
    jump_down: bool,
    shift_down: bool,
    has_valid_item: bool,
    moving: bool,
    collision_above: bool,
    player_y: f64,
) -> Option<TowerStep> {
    if !(settings.fast_tower
        && jump_down
        && !shift_down
        && has_valid_item
        && (settings.while_moving || !moving))
    {
        return None;
    }
    if !collision_above {
        Some(TowerStep {
            velocity_y: settings.tower_speed,
            set_on_ground: false,
        })
    } else {
        Some(TowerStep {
            velocity_y: player_y.ceil() - player_y,
            set_on_ground: true,
        })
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
            ScaffoldSettings::from_settings(settings),
            ScaffoldSettings::default()
        );
    }

    #[test]
    fn all_blocks_allowed_by_default() {
        let settings = ScaffoldSettings::default();
        assert!(valid_block(
            &settings,
            "minecraft:obsidian",
            true,
            false,
            false
        ));
        assert!(!valid_block(
            &settings,
            "minecraft:obsidian",
            false,
            false,
            false
        ));
        assert!(!valid_block(
            &settings,
            "minecraft:sand",
            true,
            true,
            true
        ));
    }

    #[test]
    fn filter_choice_selects_blocks() {
        let settings = ScaffoldSettings {
            blocks: 1,
            blocks_filter: 1,
            ..ScaffoldSettings::default()
        };
        assert!(valid_block(
            &settings,
            "minecraft:obsidian",
            true,
            false,
            false
        ));
        assert!(!valid_block(
            &settings,
            "minecraft:stone",
            true,
            false,
            false
        ));
        let blacklist = ScaffoldSettings {
            blocks: 1,
            blocks_filter: 0,
            ..ScaffoldSettings::default()
        };
        assert!(!valid_block(
            &blacklist,
            "minecraft:obsidian",
            true,
            false,
            false
        ));
        assert!(valid_block(
            &blacklist,
            "minecraft:stone",
            true,
            false,
            false
        ));
    }

    #[test]
    fn target_clamps_to_below_player() {
        let settings = ScaffoldSettings::default();
        let target = target_position(
            &settings,
            [10.5, 64.2, 10.5],
            [0.0, -0.1, 0.0],
            0.0,
            64,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            false,
        );
        assert_eq!(target, [10, 63, 10]);
    }

    #[test]
    fn radius_blocks_include_center() {
        let settings = ScaffoldSettings {
            radius: 1.0,
            ..ScaffoldSettings::default()
        };
        let blocks = radius_blocks(&settings, [0, 63, 0], [0.5, 64.0, 0.5]);
        assert!(blocks.contains(&[0, 63, 0]));
        assert!(!blocks.is_empty());
    }

    #[test]
    fn fast_tower_overrides_y() {
        let settings = ScaffoldSettings {
            fast_tower: true,
            ..ScaffoldSettings::default()
        };
        assert_eq!(
            fast_tower_step(&settings, true, false, true, false, false, 64.0),
            Some(TowerStep {
                velocity_y: 0.5,
                set_on_ground: false
            })
        );
        let over = fast_tower_step(&settings, true, false, true, false, true, 64.2).unwrap();
        assert!((over.velocity_y - 0.8).abs() < 1e-9);
        assert!(over.set_on_ground);
        assert_eq!(
            fast_tower_step(&settings, false, false, true, false, false, 64.0),
            None
        );
    }
}
