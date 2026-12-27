//! Movement-category modules and their pure logic.

pub mod air_jump;
pub mod anchor;
pub mod anti_void;
pub mod auto_jump;
pub mod auto_walk;
pub mod auto_wasp;
pub mod blink;
pub mod click_tp;
pub mod elytra_boost;
pub mod elytra_fly;
pub mod entity_control;
pub mod fast_climb;
pub mod flight;
pub mod gui_move;
pub mod high_jump;
pub mod jesus;
pub mod long_jump;
pub mod no_fall;
pub mod no_slow;
pub mod parkour;
pub mod reverse_step;
pub mod safe_walk;
pub mod scaffold;
pub mod slippy;
pub mod sneak;
pub mod speed;
pub mod spider;
pub mod sprint;
pub mod step;
pub mod trident_boost;
pub mod velocity;

/// The forward and right unit vectors for a yaw in degrees (`Vec3.directionFromRotation(0, yaw)`).
pub fn yaw_axes(yaw: f32) -> ([f64; 3], [f64; 3]) {
    let yaw = f64::from(yaw).to_radians();
    let forward = [-yaw.sin(), 0.0, yaw.cos()];
    let right_yaw = yaw + std::f64::consts::FRAC_PI_2;
    let right = [-right_yaw.sin(), 0.0, right_yaw.cos()];
    (forward, right)
}

/// `PlayerUtils.getHorizontalVelocity(bps)` from the current movement keys.
pub fn horizontal_velocity(
    yaw: f32,
    forward: bool,
    backward: bool,
    left: bool,
    right: bool,
    bps: f64,
) -> [f64; 2] {
    let (fwd, rgt) = yaw_axes(yaw);
    let mut x = 0.0;
    let mut z = 0.0;
    let mut a = false;
    let mut b = false;
    if forward {
        x += fwd[0] / 20.0 * bps;
        z += fwd[2] / 20.0 * bps;
        a = true;
    }
    if backward {
        x -= fwd[0] / 20.0 * bps;
        z -= fwd[2] / 20.0 * bps;
        a = true;
    }
    if right {
        x += rgt[0] / 20.0 * bps;
        z += rgt[2] / 20.0 * bps;
        b = true;
    }
    if left {
        x -= rgt[0] / 20.0 * bps;
        z -= rgt[2] / 20.0 * bps;
        b = true;
    }
    if a && b {
        let diagonal = 1.0 / 2.0_f64.sqrt();
        x *= diagonal;
        z *= diagonal;
    }
    [x, z]
}

/// `Strafe.transformStrafe(speed)` for discrete forward/side signs (+1 forward, +1 left).
pub fn transform_strafe(yaw: f32, forward: f64, side: f64, speed: f64) -> [f64; 2] {
    if forward == 0.0 && side == 0.0 {
        return [0.0, 0.0];
    }
    let mut strafe = 90.0 * side;
    if forward != 0.0 {
        strafe *= forward * 0.5;
    }
    let mut yaw = f64::from(yaw) - strafe;
    if forward < 0.0 {
        yaw -= 180.0;
    }
    let rad = yaw.to_radians();
    [-rad.sin() * speed, rad.cos() * speed]
}

/// `Vec3.directionFromRotation(pitch, yaw)`.
pub fn rotation_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let yaw = f64::from(yaw).to_radians();
    let pitch = f64::from(pitch).to_radians();
    let mut xz = pitch.cos();
    let y = -pitch.sin();
    if xz.abs() < 1.0e-4 {
        xz = 0.0;
    }
    [-yaw.sin() * xz, y, yaw.cos() * xz]
}

pub fn is_air_id(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ) || id.ends_with(":air")
}

pub fn is_water_block(id: &str) -> bool {
    id == "minecraft:water" || id.ends_with(":water")
}

pub fn is_lava_block(id: &str) -> bool {
    id == "minecraft:lava" || id.ends_with(":lava")
}

pub fn is_bed_block(id: &str) -> bool {
    id.ends_with("_bed")
}

pub fn is_powder_snow(id: &str) -> bool {
    id == "minecraft:powder_snow"
}

pub fn is_cobweb(id: &str) -> bool {
    id == "minecraft:cobweb"
}

pub fn is_climbable_id(id: &str) -> bool {
    id == "minecraft:ladder"
        || id == "minecraft:vine"
        || id == "minecraft:scaffolding"
        || id.ends_with(":ladder")
        || id.ends_with(":vine")
}

/// Per-tick state shared by the movement hooks.
#[derive(Default)]
pub struct MovementState {
    pub air_jump: air_jump::AirJumpState,
    pub anchor: anchor::AnchorState,
    pub anti_void: anti_void::AntiVoidState,
    pub auto_walk: auto_walk::AutoWalkState,
    pub blink: blink::BlinkState,
    pub elytra_fly: elytra_fly::ElytraFlyState,
    pub flight: flight::FlightState,
    pub gui_move: gui_move::GuiMoveState,
    pub jesus: jesus::JesusState,
    pub long_jump: long_jump::LongJumpState,
    pub no_fall: no_fall::NoFallState,
    pub no_slow: no_slow::NoSlowState,
    pub scaffold: scaffold::ScaffoldState,
    pub speed: speed::SpeedState,
    pub last_forward: f32,
    pub last_strafe: f32,
    pub was_elytra_boost_down: bool,
    pub last_yaw: f32,
    pub prev_pos: [f64; 3],
    pub prev_on_ground: bool,
    pub placement_pose: Option<(Option<u8>, Option<[f32; 2]>)>,
    pub local_entity_id: Option<u32>,
    pub blink_pass: bool,
    pub safe_walk_clip: bool,
    pub safe_walk_sneak: bool,
    pub riptide_trident: bool,
    pub no_slow_item: bool,
    pub auto_wasp_target: Option<u32>,
}

impl MovementState {
    /// Clears per-world runtime state.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
