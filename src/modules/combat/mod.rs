//! Combat-category modules.

pub mod anti_anchor;
pub mod anti_anvil;
pub mod anti_bed;
pub mod anchor_aura;
pub mod arrow_dodge;
pub mod attribute_swap;
pub mod auto_anvil;
pub mod auto_armor;
pub mod auto_city;
pub mod auto_exp;
pub mod auto_log;
pub mod auto_totem;
pub mod auto_trap;
pub mod auto_weapon;
pub mod auto_web;
pub mod bed_aura;
pub mod bow_aimbot;
pub mod bow_spam;
pub mod burrow;
pub mod criticals;
pub mod crystal_aura;
pub mod hitboxes;
pub mod hole_filler;
pub mod kill_aura;
pub mod offhand;
pub mod place;
pub mod quiver;
pub mod self_anvil;
pub mod self_trap;
pub mod self_web;
pub mod surround;
pub mod target;

/// Ticks between queueing a selection-dependent click and putting the hotbar slot back.
const RESTORE_TICKS: u8 = 2;

/// A hotbar slot to restore a couple of ticks after `select_hotbar_slot` fed a queued click.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RestoreSlot {
    pending: Option<(u8, u8)>,
}

impl RestoreSlot {
    pub fn schedule(&mut self, slot: u8) {
        self.pending = Some((slot, RESTORE_TICKS));
    }

    /// The slot to restore once the wait is over.
    pub fn tick(&mut self) -> Option<u8> {
        let (slot, left) = self.pending?;
        if left <= 1 {
            self.pending = None;
            Some(slot)
        } else {
            self.pending = Some((slot, left - 1));
            None
        }
    }
}

/// A hotbar slot and/or view to put back a couple of ticks after a queued click used them.
#[derive(Debug, Default, PartialEq)]
pub struct RestorePose {
    pending: Option<(Option<u8>, Option<[f32; 2]>, u8)>,
}

impl RestorePose {
    pub fn schedule(&mut self, slot: Option<u8>, look: Option<[f32; 2]>) {
        self.pending = Some((slot, look, RESTORE_TICKS));
    }

    pub fn tick(&mut self) -> Option<(Option<u8>, Option<[f32; 2]>)> {
        let (slot, look, left) = self.pending?;
        if left <= 1 {
            self.pending = None;
            Some((slot, look))
        } else {
            self.pending = Some((slot, look, left - 1));
            None
        }
    }
}

/// Per-tick state the combat hooks keep across frames.
#[derive(Default)]
pub struct CombatState {
    pub auto_totem_restore: RestoreSlot,
    pub bow_spam_restore: RestoreSlot,
    pub auto_exp_pose: RestorePose,
    pub anti_anvil_pose: RestorePose,
    pub anti_anchor_pose: RestorePose,
    pub self_anvil_pose: RestorePose,
    pub auto_anvil_pose: RestorePose,
    pub auto_trap_pose: RestorePose,
    pub self_trap_pose: RestorePose,
    pub self_web_pose: RestorePose,
    pub surround_pose: RestorePose,
    pub burrow_pose: RestorePose,
    pub anchor_aura_pose: RestorePose,
    pub bed_aura_pose: RestorePose,
    pub auto_web_pose: RestorePose,
    pub anti_bed_pose: RestorePose,
    pub auto_city_pose: RestorePose,
    pub hole_filler_pose: RestorePose,
    pub crystal_aura_pose: RestorePose,
    pub offhand_restore: RestoreSlot,
    pub attack_held: bool,
    pub quiver_holding: bool,
    pub burrow_start_y: Option<i32>,
    pub auto_totem: auto_totem::AutoTotemState,
    pub auto_log: auto_log::AutoLogState,
    pub bow_spam: bow_spam::BowSpamState,
    pub auto_exp: auto_exp::AutoExpState,
    pub anchor_aura: anchor_aura::AnchorAuraState,
    pub bed_aura: bed_aura::BedAuraState,
    pub attribute_swap: attribute_swap::AttributeSwapState,
    pub auto_anvil: auto_anvil::AutoAnvilState,
    pub offhand: offhand::OffhandState,
    pub quiver: quiver::QuiverState,
    pub crystal_aura: crystal_aura::CrystalAuraState,
    pub kill_aura: kill_aura::KillAuraState,
    pub surround: surround::SurroundState,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_waits_the_fixed_ticks() {
        let mut slot = RestoreSlot::default();
        assert_eq!(slot.tick(), None);
        slot.schedule(4);
        for _ in 0..RESTORE_TICKS - 1 {
            assert_eq!(slot.tick(), None);
        }
        assert_eq!(slot.tick(), Some(4));
        assert_eq!(slot.tick(), None);
    }

    #[test]
    fn pose_restores_slot_and_look_together() {
        let mut pose = RestorePose::default();
        assert_eq!(pose.tick(), None);
        pose.schedule(Some(3), Some([45.0, -20.0]));
        for _ in 0..RESTORE_TICKS - 1 {
            assert_eq!(pose.tick(), None);
        }
        assert_eq!(pose.tick(), Some((Some(3), Some([45.0, -20.0]))));
        assert_eq!(pose.tick(), None);
    }
}
