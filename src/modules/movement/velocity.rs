//! Velocity's pure settings and external-velocity scaling math.
// shortcut: incoming packet bodies cannot be edited from Hooks; logic stays pure except sinking.
#![allow(dead_code)]

use crate::core::settings::Settings;

pub const MODULE: &str = "velocity";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VelocitySettings {
    pub knockback: bool,
    pub knockback_horizontal: f64,
    pub knockback_vertical: f64,
    pub explosions: bool,
    pub explosions_horizontal: f64,
    pub explosions_vertical: f64,
    pub liquids: bool,
    pub liquids_horizontal: f64,
    pub liquids_vertical: f64,
    pub entity_push: bool,
    pub entity_push_amount: f64,
    pub blocks: bool,
    pub sinking: bool,
    pub fishing: bool,
}

impl Default for VelocitySettings {
    fn default() -> Self {
        Self {
            knockback: true,
            knockback_horizontal: 0.0,
            knockback_vertical: 0.0,
            explosions: true,
            explosions_horizontal: 0.0,
            explosions_vertical: 0.0,
            liquids: true,
            liquids_horizontal: 0.0,
            liquids_vertical: 0.0,
            entity_push: true,
            entity_push_amount: 0.0,
            blocks: true,
            sinking: false,
            fishing: false,
        }
    }
}

impl VelocitySettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            knockback: settings.toggle("knockback").unwrap_or(d.knockback),
            knockback_horizontal: settings
                .number("knockback-horizontal")
                .unwrap_or(d.knockback_horizontal),
            knockback_vertical: settings
                .number("knockback-vertical")
                .unwrap_or(d.knockback_vertical),
            explosions: settings.toggle("explosions").unwrap_or(d.explosions),
            explosions_horizontal: settings
                .number("explosions-horizontal")
                .unwrap_or(d.explosions_horizontal),
            explosions_vertical: settings
                .number("explosions-vertical")
                .unwrap_or(d.explosions_vertical),
            liquids: settings.toggle("liquids").unwrap_or(d.liquids),
            liquids_horizontal: settings
                .number("liquids-horizontal")
                .unwrap_or(d.liquids_horizontal),
            liquids_vertical: settings
                .number("liquids-vertical")
                .unwrap_or(d.liquids_vertical),
            entity_push: settings.toggle("entity-push").unwrap_or(d.entity_push),
            entity_push_amount: settings
                .number("entity-push-amount")
                .unwrap_or(d.entity_push_amount),
            blocks: settings.toggle("blocks").unwrap_or(d.blocks),
            sinking: settings.toggle("sinking").unwrap_or(d.sinking),
            fishing: settings.toggle("fishing").unwrap_or(d.fishing),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VelocityState {
    pub last_velocity: [f64; 3],
}

/// Meteor's knockback packet rewrite: scales the difference from current velocity.
pub fn knockback_velocity(
    settings: &VelocitySettings,
    current: [f64; 3],
    packet_motion: [f64; 3],
) -> [f64; 3] {
    if !settings.knockback {
        return packet_motion;
    }
    let h = settings.knockback_horizontal;
    let v = settings.knockback_vertical;
    [
        (packet_motion[0] - current[0]) * h + current[0],
        (packet_motion[1] - current[1]) * v + current[1],
        (packet_motion[2] - current[2]) * h + current[2],
    ]
}

/// Categories affected by external velocity factors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityKind {
    Explosion,
    Liquid,
    EntityPush,
    Block,
}

/// Scales an external velocity by the configured factors.
pub fn scale_external(
    settings: &VelocitySettings,
    kind: VelocityKind,
    velocity: [f64; 3],
) -> [f64; 3] {
    let (h, v) = match kind {
        VelocityKind::Explosion if settings.explosions => {
            (settings.explosions_horizontal, settings.explosions_vertical)
        }
        VelocityKind::Liquid if settings.liquids => {
            (settings.liquids_horizontal, settings.liquids_vertical)
        }
        VelocityKind::EntityPush if settings.entity_push => (
            settings.entity_push_amount,
            settings.entity_push_amount,
        ),
        VelocityKind::Block if settings.blocks => (0.0, 0.0),
        _ => (1.0, 1.0),
    };
    [velocity[0] * h, velocity[1] * v, velocity[2] * h]
}

/// Whether sinking mode should clamp downward liquid motion to zero.
pub fn zero_sinking_y(
    settings: &VelocitySettings,
    in_liquid: bool,
    velocity_y: f64,
    jump_down: bool,
    shift_down: bool,
) -> bool {
    settings.sinking && in_liquid && velocity_y < 0.0 && !jump_down && !shift_down
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            VelocitySettings::from_settings(settings),
            VelocitySettings::default()
        );
    }

    #[test]
    fn knockback_keeps_current_velocity_when_zeroed() {
        let settings = VelocitySettings::default();
        let current = [0.1, -0.2, 0.05];
        assert_eq!(
            knockback_velocity(&settings, current, [1.0, 0.4, 0.5]),
            current
        );
        let half = VelocitySettings {
            knockback_horizontal: 0.5,
            knockback_vertical: 0.5,
            ..VelocitySettings::default()
        };
        assert_eq!(
            knockback_velocity(&half, [0.0, 0.0, 0.0], [1.0, 0.4, 0.5]),
            [0.5, 0.2, 0.25]
        );
    }

    #[test]
    fn external_scaling_and_sinking() {
        let settings = VelocitySettings::default();
        assert_eq!(
            scale_external(&settings, VelocityKind::Explosion, [1.0, 2.0, 1.0]),
            [0.0, 0.0, 0.0]
        );
        assert_eq!(
            scale_external(&settings, VelocityKind::EntityPush, [1.0, 2.0, 1.0]),
            [0.0, 0.0, 0.0]
        );
        assert!(zero_sinking_y(
            &VelocitySettings {
                sinking: true,
                ..VelocitySettings::default()
            },
            true,
            -0.1,
            false,
            false
        ));
        assert!(!zero_sinking_y(&settings, true, -0.1, false, false));
    }
}
