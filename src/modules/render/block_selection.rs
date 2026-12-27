//! BlockSelection's pure state: how the targeted block outline is drawn.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "block_selection";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockSelectionSettings {
    pub advanced: bool,
    pub one_side: bool,
    pub shape_mode: ShapeMode,
    pub side_color: u32,
    pub line_color: u32,
    pub hide_inside: bool,
}

impl Default for BlockSelectionSettings {
    fn default() -> Self {
        Self {
            advanced: true,
            one_side: false,
            shape_mode: ShapeMode::Both,
            side_color: 0xFFFFFF,
            line_color: 0xFFFFFF,
            hide_inside: true,
        }
    }
}

impl BlockSelectionSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            advanced: settings.toggle("advanced").unwrap_or(defaults.advanced),
            one_side: settings.toggle("single-side").unwrap_or(defaults.one_side),
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            side_color: settings.color("side-color").unwrap_or(defaults.side_color),
            line_color: settings.color("line-color").unwrap_or(defaults.line_color),
            hide_inside: settings
                .toggle("hide-when-inside-block")
                .unwrap_or(defaults.hide_inside),
        }
    }

    pub fn side_argb(&self) -> u32 {
        argb(self.side_color, 50)
    }

    pub fn line_argb(&self) -> u32 {
        argb(self.line_color, 255)
    }

    /// Whether the outline is skipped because the camera is inside the block.
    pub fn hidden(&self, inside: bool) -> bool {
        self.hide_inside && inside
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
            BlockSelectionSettings::from_settings(settings),
            BlockSelectionSettings::default()
        );
        assert_eq!(BlockSelectionSettings::default().side_argb(), 0x32FFFFFF);
    }

    #[test]
    fn inside_blocks_hide_when_asked() {
        let settings = BlockSelectionSettings::default();
        assert!(settings.hidden(true));
        assert!(!settings.hidden(false));
        let shown = BlockSelectionSettings {
            hide_inside: false,
            ..settings
        };
        assert!(!shown.hidden(true));
    }
}
