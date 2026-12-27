//! EntityOwner's pure state: the owner label above a tame animal or pearl.

use crate::core::settings::Settings;

pub const MODULE: &str = "entity_owner";
pub const BACKGROUND: u32 = 0x4B000000;
pub const TEXT: u32 = 0xFFFFFFFF;
pub const OFFSET_ABOVE_EYES: f64 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityOwnerSettings {
    pub scale: f64,
}

impl Default for EntityOwnerSettings {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

impl EntityOwnerSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            scale: settings.number("scale").unwrap_or(defaults.scale),
        }
    }
}

/// Where the owner tag sits: above the entity's eyes by Meteor's offset.
pub fn anchor(position: [f64; 3], eye_height: f64) -> [f64; 3] {
    [
        position[0],
        position[1] + eye_height + OFFSET_ABOVE_EYES,
        position[2],
    ]
}

/// Online players' names win; otherwise the cache, else Meteor's "Retrieving".
pub fn owner_label(online: Option<&str>, cached: Option<&str>) -> String {
    if let Some(name) = online {
        return name.to_owned();
    }
    cached.unwrap_or("Retrieving").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            EntityOwnerSettings::from_settings(settings),
            EntityOwnerSettings::default()
        );
    }

    #[test]
    fn labels_and_anchor_follow_the_original() {
        assert_eq!(anchor([1.0, 2.0, 3.0], 1.5), [1.0, 4.25, 3.0]);
        assert_eq!(owner_label(Some("Alex"), Some("Old")), "Alex");
        assert_eq!(owner_label(None, Some("Old")), "Old");
        assert_eq!(owner_label(None, None), "Retrieving");
        assert_eq!(BACKGROUND, 0x4B000000);
    }
}
