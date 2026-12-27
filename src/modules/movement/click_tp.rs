//! ClickTP's pure geometry: the block-click landing position.

pub const MODULE: &str = "click_tp";

/// Landing position beside/above the clicked block, as Meteor's ClickTP builds it.
pub fn landing_position(
    block: [i32; 3],
    side: [i32; 3],
    collision_top: f64,
    has_collision: bool,
) -> [f64; 3] {
    let height = if has_collision { collision_top } else { 1.0 };
    [
        f64::from(block[0]) + 0.5 + f64::from(side[0]),
        f64::from(block[1]) + height,
        f64::from(block[2]) + 0.5 + f64::from(side[2]),
    ]
}

/// The horizontal chunk delta is limited to 64-block moves per call.
pub fn clamp_step(delta: [f64; 3]) -> [f64; 3] {
    [
        delta[0].clamp(-64.0, 64.0),
        delta[1].clamp(-64.0, 64.0),
        delta[2].clamp(-64.0, 64.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_uses_side_offset_and_height() {
        assert_eq!(
            landing_position([10, 64, 10], [1, 0, 0], 1.0, true),
            [11.5, 65.0, 10.5]
        );
        assert_eq!(
            landing_position([10, 64, 10], [0, 0, 0], 0.5, false),
            [10.5, 65.0, 10.5]
        );
    }

    #[test]
    fn clamps_large_moves() {
        assert_eq!(
            clamp_step([100.0, -2.0, 200.0]),
            [64.0, -2.0, 64.0]
        );
    }
}
