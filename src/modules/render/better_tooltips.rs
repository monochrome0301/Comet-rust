//! BetterTooltips' pure state: when extras show and how sizes are formatted.

use crate::core::settings::Settings;

pub const MODULE: &str = "better_tooltips";
pub const DISPLAY_MODES: [&str; 2] = ["keybind", "always"];
pub const SIZE_FORMATS: [&str; 4] = ["bytes", "kilobytes", "megabytes", "dynamic"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BetterTooltipsSettings {
    pub display_when: usize,
    pub open_contents: bool,
    pub pause_in_creative: bool,
    pub containers: bool,
    pub compact_shulker_tooltip: bool,
    pub echests: bool,
    pub maps: bool,
    pub map_scale: u32,
    pub books: bool,
    pub banners: bool,
    pub entities_in_buckets: bool,
    pub bundles: bool,
    pub food_info: bool,
    pub byte_size: bool,
    pub byte_size_format: usize,
    pub status_effects: bool,
    pub tooltip: bool,
    pub tooltip_components: bool,
}

impl Default for BetterTooltipsSettings {
    fn default() -> Self {
        Self {
            display_when: 0,
            open_contents: true,
            pause_in_creative: true,
            containers: true,
            compact_shulker_tooltip: true,
            echests: true,
            maps: true,
            map_scale: 1,
            books: true,
            banners: true,
            entities_in_buckets: true,
            bundles: true,
            food_info: true,
            byte_size: true,
            byte_size_format: 3,
            status_effects: true,
            tooltip: false,
            tooltip_components: false,
        }
    }
}

impl BetterTooltipsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            display_when: settings
                .choice("display-when")
                .unwrap_or(defaults.display_when),
            open_contents: settings
                .toggle("open-contents")
                .unwrap_or(defaults.open_contents),
            pause_in_creative: settings
                .toggle("pause-in-creative")
                .unwrap_or(defaults.pause_in_creative),
            containers: settings.toggle("containers").unwrap_or(defaults.containers),
            compact_shulker_tooltip: settings
                .toggle("compact-shulker-tooltip")
                .unwrap_or(defaults.compact_shulker_tooltip),
            echests: settings.toggle("echests").unwrap_or(defaults.echests),
            maps: settings.toggle("maps").unwrap_or(defaults.maps),
            map_scale: settings
                .number("map-scale")
                .unwrap_or(defaults.map_scale.into()) as u32,
            books: settings.toggle("books").unwrap_or(defaults.books),
            banners: settings.toggle("banners").unwrap_or(defaults.banners),
            entities_in_buckets: settings
                .toggle("entities-in-buckets")
                .unwrap_or(defaults.entities_in_buckets),
            bundles: settings.toggle("bundles").unwrap_or(defaults.bundles),
            food_info: settings.toggle("food-info").unwrap_or(defaults.food_info),
            byte_size: settings.toggle("byte-size").unwrap_or(defaults.byte_size),
            byte_size_format: settings
                .choice("byte-size-format")
                .unwrap_or(defaults.byte_size_format),
            status_effects: settings
                .toggle("status-effects")
                .unwrap_or(defaults.status_effects),
            tooltip: settings.toggle("tooltip").unwrap_or(defaults.tooltip),
            tooltip_components: settings
                .toggle("tooltip-components")
                .unwrap_or(defaults.tooltip_components),
        }
    }

    /// Whether the extra previews are drawn now.
    pub fn shows(&self, holding_key: bool, creative: bool) -> bool {
        if self.pause_in_creative && creative {
            return false;
        }
        self.display_when == 1 || holding_key
    }

    /// The size line, `None` when byte size is off.
    pub fn size_label(&self, bytes: u64) -> Option<String> {
        if !self.byte_size {
            return None;
        }
        Some(match self.byte_size_format {
            0 => format!("{bytes} B"),
            1 => format!("{:.1} KB", bytes as f64 / 1024.0),
            2 => format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)),
            _ if bytes >= 1024 * 1024 => {
                format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
            }
            _ if bytes >= 1024 => format!("{:.1} KB", bytes as f64 / 1024.0),
            _ => format!("{bytes} B"),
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
            BetterTooltipsSettings::from_settings(settings),
            BetterTooltipsSettings::default()
        );
    }

    #[test]
    fn extras_wait_for_the_key_and_pause_in_creative() {
        let settings = BetterTooltipsSettings::default();
        assert!(!settings.shows(false, false));
        assert!(settings.shows(true, false));
        assert!(!settings.shows(true, true));
        let always = BetterTooltipsSettings {
            display_when: 1,
            ..settings
        };
        assert!(always.shows(false, false));
    }

    #[test]
    fn size_labels_pick_a_unit() {
        let settings = BetterTooltipsSettings::default();
        assert_eq!(settings.size_label(512).as_deref(), Some("512 B"));
        assert_eq!(settings.size_label(2048).as_deref(), Some("2.0 KB"));
        assert_eq!(settings.size_label(3 * 1024 * 1024).as_deref(), Some("3.0 MB"));
        let off = BetterTooltipsSettings {
            byte_size: false,
            ..settings
        };
        assert_eq!(off.size_label(512), None);
    }
}
