//! BreakIndicators' pure state: shrinking break boxes and their colour blend.

use crate::core::settings::Settings;
use crate::modules::render::shape::{argb, ShapeMode};

pub const MODULE: &str = "break_indicators";
pub const COLOR_ALPHA: u8 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakIndicatorsSettings {
    pub shape_mode: ShapeMode,
    pub packet_mine: bool,
    pub start_side_color: u32,
    pub start_line_color: u32,
    pub end_side_color: u32,
    pub end_line_color: u32,
}

impl Default for BreakIndicatorsSettings {
    fn default() -> Self {
        Self {
            shape_mode: ShapeMode::Both,
            packet_mine: true,
            start_side_color: 0x19FC19,
            start_line_color: 0x19FC19,
            end_side_color: 0xFF1919,
            end_line_color: 0xFF1919,
        }
    }
}

impl BreakIndicatorsSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let defaults = Self::default();
        Self {
            shape_mode: ShapeMode::from_index(settings.choice("shape-mode").unwrap_or(2)),
            packet_mine: settings
                .toggle("packet-mine")
                .unwrap_or(defaults.packet_mine),
            start_side_color: settings
                .color("start-side-color")
                .unwrap_or(defaults.start_side_color),
            start_line_color: settings
                .color("start-line-color")
                .unwrap_or(defaults.start_line_color),
            end_side_color: settings
                .color("end-side-color")
                .unwrap_or(defaults.end_side_color),
            end_line_color: settings
                .color("end-line-color")
                .unwrap_or(defaults.end_line_color),
        }
    }

    /// The blend from start (progress 0) to end (progress 1) colours.
    pub fn colors(&self, progress: f64) -> (u32, u32) {
        let t = progress.clamp(0.0, 1.0) as f32;
        (
            argb(lerp_rgb(self.start_side_color, self.end_side_color, t), COLOR_ALPHA),
            argb(lerp_rgb(self.start_line_color, self.end_line_color, t), COLOR_ALPHA),
        )
    }
}

fn lerp_rgb(from: u32, to: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let a = ((from >> shift) & 0xFF) as f32;
        let b = ((to >> shift) & 0xFF) as f32;
        (a + (b - a) * t).round().clamp(0.0, 255.0) as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// Progress of a server-side break stage: `(stage + 1) / 9`, clamped.
pub fn stage_progress(stage: i32) -> f64 {
    ((stage + 1) as f64 / 9.0).clamp(0.0, 1.0)
}

/// The box scaled about its centre by `1 - progress` (full at 0, gone at 1).
pub fn shrink_box(min: [f64; 3], max: [f64; 3], progress: f64) -> ([f64; 3], [f64; 3]) {
    let keep = (1.0 - progress).clamp(0.0, 1.0);
    let mut out_min = [0.0; 3];
    let mut out_max = [0.0; 3];
    for axis in 0..3 {
        let center = (min[axis] + max[axis]) / 2.0;
        let half = (max[axis] - min[axis]) / 2.0 * keep;
        out_min[axis] = center - half;
        out_max[axis] = center + half;
    }
    (out_min, out_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            BreakIndicatorsSettings::from_settings(settings),
            BreakIndicatorsSettings::default()
        );
    }

    #[test]
    fn colors_blend_and_boxes_shrink() {
        let settings = BreakIndicatorsSettings::default();
        assert_eq!(settings.colors(0.0).0, 0x9619FC19);
        assert_eq!(settings.colors(0.5).0, argb(lerp_rgb(0x19FC19, 0xFF1919, 0.5), 150));
        assert_eq!(settings.colors(1.0).1, 0x96FF1919);
        assert_eq!(stage_progress(0), 1.0 / 9.0);
        assert_eq!(stage_progress(8), 1.0);
        let (min, max) = shrink_box([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 0.5);
        assert_eq!(min, [0.25, 0.25, 0.25]);
        assert_eq!(max, [0.75, 0.75, 0.75]);
    }
}
