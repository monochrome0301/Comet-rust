//! Waypoints' pure state: visibility fading and death-position retention.

use crate::core::settings::Settings;

pub const MODULE: &str = "waypoints";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaypointsSettings {
    pub text_render_distance: f64,
    pub waypoint_fade_distance: f64,
    pub max_death_positions: u32,
    pub chat: bool,
}

impl Default for WaypointsSettings {
    fn default() -> Self {
        Self {
            text_render_distance: 100.0,
            waypoint_fade_distance: 20.0,
            max_death_positions: 0,
            chat: false,
        }
    }
}

impl WaypointsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            text_render_distance: settings
                .number("text-render-distance")
                .unwrap_or(defaults.text_render_distance),
            waypoint_fade_distance: settings
                .number("waypoint-fade-distance")
                .unwrap_or(defaults.waypoint_fade_distance),
            max_death_positions: settings
                .number("max-death-positions")
                .unwrap_or(defaults.max_death_positions.into())
                as u32,
            chat: settings.toggle("chat").unwrap_or(defaults.chat),
        }
    }

    pub fn visible(&self, distance: f64) -> bool {
        distance <= self.text_render_distance
    }

    /// Alpha in 0..1; fades out over `waypoint_fade_distance` at the far edge.
    pub fn alpha(&self, distance: f64) -> f64 {
        if distance > self.text_render_distance {
            return 0.0;
        }
        if self.waypoint_fade_distance > 0.0
            && distance > self.text_render_distance - self.waypoint_fade_distance
        {
            ((self.text_render_distance - distance) / self.waypoint_fade_distance)
                .clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Adds a death position, dropping the oldest past `max_death_positions`.
    pub fn record_death<T>(&self, deaths: &mut Vec<T>, value: T) {
        let max = self.max_death_positions as usize;
        if max > 0 && deaths.len() >= max {
            let excess = deaths.len() + 1 - max;
            deaths.drain(..excess);
        }
        deaths.push(value);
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
            WaypointsSettings::from_settings(settings),
            WaypointsSettings::default()
        );
    }

    #[test]
    fn fade_and_death_limits_follow_settings() {
        let settings = WaypointsSettings::default();
        assert!(settings.visible(100.0));
        assert!(!settings.visible(101.0));
        assert_eq!(settings.alpha(50.0), 1.0);
        assert_eq!(settings.alpha(90.0), 0.5);
        assert_eq!(settings.alpha(101.0), 0.0);
        let mut deaths = Vec::new();
        let limited = WaypointsSettings {
            max_death_positions: 2,
            ..settings
        };
        limited.record_death(&mut deaths, 1);
        limited.record_death(&mut deaths, 2);
        limited.record_death(&mut deaths, 3);
        assert_eq!(deaths, vec![2, 3]);
        let unlimited = WaypointsSettings {
            max_death_positions: 0,
            ..settings
        };
        unlimited.record_death(&mut deaths, 4);
        assert_eq!(deaths, vec![2, 3, 4]);
    }
}
