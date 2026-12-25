//! SelfAnvil's pure decision: the placement spot and the anvil screen to cancel.

pub const MODULE: &str = "self_anvil";

pub fn is_anvil_block(id: &str) -> bool {
    matches!(
        id,
        "minecraft:anvil" | "minecraft:chipped_anvil" | "minecraft:damaged_anvil"
    )
}

pub fn is_anvil_screen(menu: Option<&str>) -> bool {
    menu == Some("minecraft:anvil")
}

pub fn placement_target(player_pos: [i32; 3]) -> [i32; 3] {
    [player_pos[0], player_pos[1] + 2, player_pos[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anvil_blocks_and_screens_match() {
        assert!(is_anvil_block("minecraft:anvil"));
        assert!(is_anvil_block("minecraft:chipped_anvil"));
        assert!(is_anvil_block("minecraft:damaged_anvil"));
        assert!(!is_anvil_block("minecraft:obsidian"));

        assert!(is_anvil_screen(Some("minecraft:anvil")));
        assert!(!is_anvil_screen(Some("minecraft:generic_9x3")));
        assert!(!is_anvil_screen(None));
    }

    #[test]
    fn placement_is_two_blocks_above_the_player() {
        assert_eq!(placement_target([3, 64, -5]), [3, 66, -5]);
    }
}
