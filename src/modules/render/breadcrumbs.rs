//! Breadcrumbs' pure state: the walked path as chained sections.

use std::collections::VecDeque;

use crate::core::settings::Settings;

pub const MODULE: &str = "breadcrumbs";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbsSettings {
    pub color: u32,
    pub max_sections: u32,
    pub section_length: f64,
}

impl Default for BreadcrumbsSettings {
    fn default() -> Self {
        Self {
            color: 0xE11919,
            max_sections: 1000,
            section_length: 0.5,
        }
    }
}

impl BreadcrumbsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            color: settings.color("color").unwrap_or(defaults.color),
            max_sections: settings
                .number("max-sections")
                .unwrap_or(defaults.max_sections.into()) as u32,
            section_length: settings
                .number("section-length")
                .unwrap_or(defaults.section_length),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub from: [f32; 3],
    pub to: [f32; 3],
}

/// The trail: the current point and the sections walked so far.
#[derive(Clone, Debug, Default)]
pub struct BreadcrumbsState {
    current: Option<[f32; 3]>,
    sections: VecDeque<Section>,
    dimension: Option<String>,
}

impl BreadcrumbsState {
    pub fn clear(&mut self) {
        self.current = None;
        self.sections.clear();
        self.dimension = None;
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    pub fn sections(&self) -> impl Iterator<Item = &Section> {
        self.sections.iter()
    }

    /// Records the player at `pos`; true when a new section was added.
    pub fn tick(&mut self, pos: [f64; 3], dimension: &str, settings: &BreadcrumbsSettings) -> bool {
        let point = [pos[0] as f32, pos[1] as f32, pos[2] as f32];
        if self.dimension.as_deref() != Some(dimension) {
            self.sections.clear();
            self.dimension = Some(dimension.to_owned());
            self.current = Some(point);
            return false;
        }
        let Some(start) = self.current else {
            self.current = Some(point);
            return false;
        };
        if settings.section_length <= 0.0 {
            return false;
        }
        let far = (point[0] - start[0]).abs() >= settings.section_length as f32
            || (point[1] - start[1]).abs() >= settings.section_length as f32
            || (point[2] - start[2]).abs() >= settings.section_length as f32;
        if !far {
            return false;
        }
        let max = settings.max_sections.max(1) as usize;
        if self.sections.len() >= max {
            self.sections.pop_front();
        }
        self.sections.push_back(Section {
            from: start,
            to: point,
        });
        self.current = Some(point);
        true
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
            BreadcrumbsSettings::from_settings(settings),
            BreadcrumbsSettings::default()
        );
    }

    #[test]
    fn sections_grow_cap_and_reset_by_dimension() {
        let settings = BreadcrumbsSettings {
            max_sections: 2,
            ..BreadcrumbsSettings::default()
        };
        let mut state = BreadcrumbsState::default();
        assert!(!state.tick([0.0, 64.0, 0.0], "minecraft:overworld", &settings));
        assert!(!state.tick([0.1, 64.0, 0.0], "minecraft:overworld", &settings));
        assert!(state.tick([0.6, 64.0, 0.0], "minecraft:overworld", &settings));
        assert!(state.tick([1.2, 64.0, 0.0], "minecraft:overworld", &settings));
        assert!(state.tick([1.8, 64.0, 0.0], "minecraft:overworld", &settings));
        assert_eq!(state.sections().count(), 2);
        assert_eq!(state.sections().next().unwrap().from, [0.6, 64.0, 0.0]);
        assert!(!state.tick([1.9, 64.0, 0.0], "minecraft:the_nether", &settings));
        assert!(state.is_empty());
    }
}
