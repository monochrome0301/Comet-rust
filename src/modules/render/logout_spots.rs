//! LogoutSpots' pure state: where players were when they logged out.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "logout_spots";
pub const SIDE_ALPHA: u8 = 55;
pub const LINE_ALPHA: u8 = 255;
pub const NAME_ALPHA: u8 = 255;
pub const NAME_BACKGROUND_ALPHA: u8 = 75;
pub const PLAYER_HALF_WIDTH: f64 = 0.3;
pub const PLAYER_HEIGHT: f64 = 1.8;
pub const SHORT_HEIGHT: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogoutSpotsSettings {
    pub scale: f64,
    pub full_height: bool,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
    pub name_color: u32,
    pub name_background_color: u32,
}

impl Default for LogoutSpotsSettings {
    fn default() -> Self {
        Self {
            scale: 1.0,
            full_height: true,
            shape_mode: ShapeMode::Both,
            side_color: 0xFF00FF,
            line_color: 0xFF00FF,
            name_color: 0xFFFFFF,
            name_background_color: 0x000000,
        }
    }
}

impl LogoutSpotsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            scale: settings.number("scale").unwrap_or(defaults.scale),
            full_height: settings
                .toggle("full-height")
                .unwrap_or(defaults.full_height),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
            name_color: settings.color("name-color").unwrap_or(defaults.name_color),
            name_background_color: settings
                .color("name-background-color")
                .unwrap_or(defaults.name_background_color),
        }
    }

    pub fn side_argb(&self) -> u32 {
        argb(self.side_color, SIDE_ALPHA)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, LINE_ALPHA)
    }

    pub fn name_argb(&self) -> u32 {
        argb(self.name_color, NAME_ALPHA)
    }

    pub fn name_background_argb(&self) -> u32 {
        argb(self.name_background_color, NAME_BACKGROUND_ALPHA)
    }

    pub fn spot_box(&self, position: [f64; 3]) -> ([f64; 3], [f64; 3]) {
        let height = if self.full_height {
            PLAYER_HEIGHT
        } else {
            SHORT_HEIGHT
        };
        (
            [
                position[0] - PLAYER_HALF_WIDTH,
                position[1],
                position[2] - PLAYER_HALF_WIDTH,
            ],
            [
                position[0] + PLAYER_HALF_WIDTH,
                position[1] + height,
                position[2] + PLAYER_HALF_WIDTH,
            ],
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogoutSpot {
    pub uuid: u128,
    pub name: String,
    pub position: [f64; 3],
}

#[derive(Clone, Debug, Default)]
pub struct LogoutSpotsState {
    spots: Vec<LogoutSpot>,
}

impl LogoutSpotsState {
    pub fn clear(&mut self) {
        self.spots.clear();
    }

    pub fn spots(&self) -> &[LogoutSpot] {
        &self.spots
    }

    /// Records a logout, replacing an older spot for the same player.
    pub fn record(&mut self, uuid: u128, name: String, position: [f64; 3]) {
        self.spots.retain(|spot| spot.uuid != uuid);
        self.spots.push(LogoutSpot {
            uuid,
            name,
            position,
        });
    }

    /// Removes the spot when the player is seen online again.
    pub fn returned(&mut self, uuid: u128) {
        self.spots.retain(|spot| spot.uuid != uuid);
    }

    /// Drops spots for players now present in the tab list.
    pub fn retain_online(&mut self, online: impl Fn(u128) -> bool) {
        self.spots.retain(|spot| !online(spot.uuid));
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
            LogoutSpotsSettings::from_settings(settings),
            LogoutSpotsSettings::default()
        );
        let settings = LogoutSpotsSettings::default();
        assert_eq!(settings.side_argb(), 0x37FF00FF);
        assert_eq!(settings.name_background_argb(), 0x4B000000);
    }

    #[test]
    fn spots_record_return_and_expire_by_box() {
        let settings = LogoutSpotsSettings::default();
        let (min, max) = settings.spot_box([10.0, 64.0, 5.0]);
        assert_eq!(min, [9.7, 64.0, 4.7]);
        assert_eq!(max, [10.3, 65.8, 5.3]);

        let mut state = LogoutSpotsState::default();
        state.record(1, "Alex".into(), [10.0, 64.0, 5.0]);
        state.record(1, "Alex".into(), [11.0, 64.0, 5.0]);
        assert_eq!(state.spots().len(), 1);
        assert_eq!(state.spots()[0].position, [11.0, 64.0, 5.0]);
        state.retain_online(|uuid| uuid == 1);
        assert!(state.spots().is_empty());
        state.record(2, "Sam".into(), [0.0; 3]);
        state.returned(2);
        assert!(state.spots().is_empty());
    }
}
