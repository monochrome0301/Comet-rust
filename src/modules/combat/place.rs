//! Shared placement math: neighbour faces and look angles toward a block.

/// Neighbour offsets for faces `0..=5`: down, up, north, south, west, east.
pub const NEIGHBOR_OFFSETS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// The neighbour block to click and the face on it (`0..=5`) when placing into `target`
/// through `index` (the direction from the target to its supporting block).
pub fn face_toward(target: [i32; 3], index: usize) -> ([i32; 3], u8) {
    let offset = NEIGHBOR_OFFSETS[index % 6];
    let neighbor = [
        target[0] + offset[0],
        target[1] + offset[1],
        target[2] + offset[2],
    ];
    let face = match index % 6 {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 2,
        4 => 5,
        _ => 4,
    };
    (neighbor, face)
}

/// Yaw and pitch (degrees) from `eye` to the centre of `target`, in the form
/// `set_local_rotation` takes.
pub fn look_at(eye: [f64; 3], target: [i32; 3]) -> [f32; 2] {
    let dx = target[0] as f64 + 0.5 - eye[0];
    let dy = target[1] as f64 + 0.5 - eye[1];
    let dz = target[2] as f64 + 0.5 - eye[2];
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = -(dy.atan2(dx.hypot(dz)).to_degrees()) as f32;
    [yaw, pitch]
}

pub fn is_air(id: &str) -> bool {
    matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_point_back_at_the_target() {
        let target = [10, 64, -3];
        let (below, face) = face_toward(target, 0);
        assert_eq!(below, [10, 63, -3]);
        assert_eq!(face, 1);
        let (above, face) = face_toward(target, 1);
        assert_eq!(above, [10, 65, -3]);
        assert_eq!(face, 0);
        let (east, face) = face_toward(target, 5);
        assert_eq!(east, [11, 64, -3]);
        assert_eq!(face, 4);
    }

    #[test]
    fn look_at_uses_minecraft_angles() {
        let eye = [0.5, 100.62, 0.5];
        let down = look_at(eye, [0, 63, 0]);
        assert_eq!(down[0], 0.0);
        assert!((down[1] - 90.0).abs() < 0.001, "pitch {}", down[1]);

        let east = look_at([0.5, 64.62, 0.5], [1, 64, 0]);
        assert!((east[0] + 90.0).abs() < 0.001, "yaw {}", east[0]);

        let south = look_at([0.5, 64.62, 0.5], [0, 64, 1]);
        assert!(south[0].abs() < 0.001, "yaw {}", south[0]);
    }

    #[test]
    fn air_ids_match() {
        assert!(is_air("minecraft:air"));
        assert!(is_air("minecraft:cave_air"));
        assert!(!is_air("minecraft:stone"));
    }
}
