//! HUD overlays: Coordinates and the Active Modules list.

use mod_api::{Corner, Corners, DrawContext};

use crate::core::module::Module;
use crate::core::settings::Settings;

pub const COORDS_MODULE: &str = "coordinates";
pub const ACTIVE_MODULE: &str = "active_modules";
pub const CORNERS: [&str; 4] = ["top_left", "top_right", "bottom_left", "bottom_right"];

/// Translucent black panel and white text, as the official overlays draw.
pub const BACKGROUND: u32 = 0x7800_0000;
pub const INK: u32 = 0xFFFF_FFFF;
pub const LINE: f32 = 10.0;
pub const PADDING: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudOptions {
    pub corner: Corner,
    pub shadow: bool,
}

/// Reads the overlay's settings; unknown values fall back to the module's defaults.
pub fn options(settings: &Settings, default_corner: usize) -> HudOptions {
    let index = settings.choice("corner").unwrap_or(default_corner);
    HudOptions {
        corner: Corner::ALL.get(index).copied().unwrap_or(Corner::TopLeft),
        shadow: settings.toggle("shadow").unwrap_or(true),
    }
}

/// Direction.fromYRot: yaw 0 faces south, 90 west.
pub fn facing(yaw: f32) -> &'static str {
    let i = (yaw / 90.0 + 0.5).floor() as i32 & 3;
    ["South (+Z)", "West (-X)", "North (-Z)", "East (+X)"][i as usize]
}

pub fn coords_lines(x: f64, y: f64, z: f64, yaw: f32) -> [String; 2] {
    [
        format!("XYZ {} / {} / {}", one_decimal(x), one_decimal(y), one_decimal(z)),
        format!("Facing {}", facing(yaw)),
    ]
}

/// A coordinate with one decimal; a small negative that rounds to zero is `0.0`, not `-0.0`.
fn one_decimal(v: f64) -> String {
    let text = format!("{v:.1}");
    if text == "-0.0" { "0.0".into() } else { text }
}

/// The box around `lines` whose widest is `width` GUI pixels: `[w, h]`.
pub fn box_size(width: f32, lines: usize) -> [f32; 2] {
    [width + 2.0 * PADDING, LINE * lines as f32 + PADDING]
}

/// Names of enabled non-HUD modules, alphabetical, for the Active Modules overlay.
pub fn active_names<'a>(modules: impl IntoIterator<Item = &'a Module>) -> Vec<String> {
    let mut names: Vec<&str> = modules
        .into_iter()
        .filter(|m| !m.is_hud())
        .map(Module::name)
        .collect();
    names.sort_unstable();
    names.into_iter().map(str::to_owned).collect()
}

pub fn draw_coords(
    draw: &mut dyn DrawContext,
    corners: &mut Corners,
    options: HudOptions,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
) {
    let lines = coords_lines(x, y, z, yaw);
    let widest = lines
        .iter()
        .map(|line| draw.text_width(line))
        .fold(0.0, f32::max);
    let [w, h] = box_size(widest, lines.len());
    let (bx, by) = corners.place(options.corner, w, h);
    draw.fill([bx, by, w, h], BACKGROUND);
    for (i, line) in lines.iter().enumerate() {
        draw.text(
            line,
            [bx + PADDING, by + PADDING + LINE * i as f32],
            INK,
            options.shadow,
        );
    }
}

pub fn draw_active(
    draw: &mut dyn DrawContext,
    corners: &mut Corners,
    options: HudOptions,
    names: &[String],
) {
    if names.is_empty() {
        return;
    }
    let widest = names
        .iter()
        .map(|name| draw.text_width(name))
        .fold(0.0, f32::max);
    let [w, h] = box_size(widest, names.len());
    let (bx, by) = corners.place(options.corner, w, h);
    for (i, name) in names.iter().enumerate() {
        draw.text(
            name,
            [bx + PADDING, by + PADDING + LINE * i as f32],
            INK,
            options.shadow,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::module::Category;

    #[test]
    fn facing_follows_vanilla_yaw() {
        assert_eq!(facing(0.0), "South (+Z)");
        assert_eq!(facing(90.0), "West (-X)");
        assert_eq!(facing(-180.0), "North (-Z)");
        assert_eq!(facing(-90.0), "East (+X)");
        assert_eq!(facing(314.0), "East (+X)");
    }

    #[test]
    fn lines_read_like_the_official_overlay() {
        assert_eq!(
            coords_lines(12.5, 64.0, -3.25, 180.0),
            ["XYZ 12.5 / 64.0 / -3.2", "Facing North (-Z)"]
        );
        assert_eq!(
            coords_lines(-0.04, 64.0, -3.25, 0.0)[0],
            "XYZ 0.0 / 64.0 / -3.2"
        );
        assert_eq!(box_size(100.0, 2), [104.0, 22.0]);
    }

    #[test]
    fn options_read_settings_with_fallbacks() {
        let mut settings = Settings::new();
        settings
            .define("corner", crate::core::settings::Setting::choice(&CORNERS, 2))
            .unwrap();
        settings
            .define("shadow", crate::core::settings::Setting::toggle(false))
            .unwrap();
        assert_eq!(
            options(&settings, 0),
            HudOptions {
                corner: Corner::BottomLeft,
                shadow: false,
            }
        );
        assert_eq!(options(&Settings::new(), 1).corner, Corner::TopRight);
    }

    #[test]
    fn active_names_skip_hud_modules_and_sort() {
        let mut registry = crate::core::registry::ModuleRegistry::new();
        registry
            .register(Module::new("zoom", "Zoom", Category::Render, ""))
            .unwrap();
        registry
            .register(Module::new("coordinates", "Coordinates", Category::Render, "").hud())
            .unwrap();
        registry
            .register(Module::new("fullbright", "Fullbright", Category::Render, ""))
            .unwrap();
        registry.toggle("zoom").unwrap();
        registry.toggle("coordinates").unwrap();
        registry.toggle("fullbright").unwrap();
        assert_eq!(
            active_names(registry.active()),
            vec!["Fullbright".to_owned(), "Zoom".to_owned()]
        );
    }
}
