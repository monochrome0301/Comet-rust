//! The Comet menu: pure state, layout, hit-testing, and drawing.
//!
//! The mod screen only forwards its draw size and pointer position here; every rectangle and
//! click resolution is plain arithmetic, so the tests cover it without a game.

use mod_api::DrawContext;

use crate::core::module::{Category, Module};
use crate::core::registry::ModuleRegistry;
use crate::core::settings::{Setting, Settings};

pub const KEY: &str = "click_gui";
pub const DEFAULT_KEY: &str = "key.keyboard.right.shift";
pub const KEY_LABEL: &str = "key.comet_rs.click_gui";

const MARGIN: f32 = 6.0;
const MAX_W: f32 = 420.0;
const MAX_H: f32 = 230.0;
const HEADER_H: f32 = 16.0;
const TABS_H: f32 = 16.0;
const ROW_H: f32 = 16.0;
const GAP: f32 = 2.0;
const PAD: f32 = 4.0;
const RANGE_CONTROLS_W: f32 = 112.0;

const BORDER: u32 = 0xFF5A5A70;
const PANEL: u32 = 0xF014141C;
const HEADER: u32 = 0xFF1E1E2A;
const TAB: u32 = 0xFF262634;
const TAB_ACTIVE: u32 = 0xFF2E5AAC;
const ROW_SELECTED: u32 = 0xFF2A3A55;
const ROW_HOVER: u32 = 0x20FFFFFF;
const BUTTON: u32 = 0xFF2C2C3A;
const BUTTON_ON: u32 = 0xFF2E6B3A;
const BUTTON_OFF: u32 = 0xFF3A3A46;
const HOVER_TINT: u32 = 0x30FFFFFF;
const ACCENT: u32 = 0xFF4C8DFF;
const INK: u32 = 0xFFFFFFFF;
const MUTED: u32 = 0xFFA8A8BC;
const DIM: u32 = 0xFFD0D0DC;

/// What the open menu remembers between frames: chosen category and module, list scroll, and
/// the last drawn GUI size (input hooks hit-test against the frame the player saw).
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub category: Category,
    pub selected: Option<&'static str>,
    pub scroll: usize,
    pub size: [f32; 2],
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            category: Category::ALL[0],
            selected: None,
            scroll: 0,
            size: [427.0, 240.0],
        }
    }
}

/// The modules of one category, in registration order.
pub fn visible(registry: &ModuleRegistry, category: Category) -> Vec<&Module> {
    registry
        .modules()
        .iter()
        .filter(|module| module.category() == category)
        .collect()
}

/// The module whose settings the side panel shows: the selected one, else the first visible row.
pub fn selected<'a>(menu: &Menu, registry: &'a ModuleRegistry) -> Option<&'a Module> {
    let list = visible(registry, menu.category);
    menu.selected
        .and_then(|id| list.iter().copied().find(|module| module.id() == id))
        .or_else(|| list.get(menu.scroll.min(list.len().saturating_sub(1))).copied())
}

fn selected_id(menu: &Menu, ids: &[&'static str]) -> Option<&'static str> {
    let fallback = menu.scroll.min(ids.len().saturating_sub(1));
    menu.selected
        .filter(|id| ids.contains(id))
        .or_else(|| ids.get(fallback).copied())
}

pub fn tab_label(category: Category) -> &'static str {
    match category {
        Category::Combat => "Combat",
        Category::Player => "Player",
        Category::Movement => "Movement",
        Category::Render => "Render",
        Category::World => "World",
        Category::Misc => "Misc",
    }
}

/// Every rectangle of the menu for one GUI size, in GUI pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub panel: [f32; 4],
    pub close: [f32; 4],
    pub tabs: [[f32; 4]; 6],
    pub content: [f32; 4],
    pub list_w: f32,
    pub right_x: f32,
    pub right_w: f32,
    pub row_capacity: usize,
    pub enabled: [f32; 4],
    pub settings_y: f32,
    pub setting_capacity: usize,
}

impl Frame {
    pub fn new(size: [f32; 2]) -> Self {
        let w = (size[0] - 2.0 * MARGIN).clamp(0.0, MAX_W);
        let h = (size[1] - 2.0 * MARGIN).clamp(0.0, MAX_H);
        let px = ((size[0] - w) / 2.0).floor();
        let py = ((size[1] - h) / 2.0).floor();
        let panel = [px, py, w, h];
        let close = [px + w - 36.0, py + 2.0, 32.0, 12.0];
        let inner_w = (w - 2.0 * PAD).max(0.0);
        let tab_w = ((inner_w - 5.0 * GAP) / 6.0).max(0.0);
        let mut tabs = [[0.0; 4]; 6];
        for (i, tab) in tabs.iter_mut().enumerate() {
            *tab = [
                px + PAD + i as f32 * (tab_w + GAP),
                py + HEADER_H,
                tab_w,
                TABS_H - 2.0,
            ];
        }
        let cx = px + PAD;
        let cy = py + HEADER_H + TABS_H + GAP;
        let ch = (h - HEADER_H - TABS_H - GAP - PAD).max(0.0);
        let content = [cx, cy, inner_w, ch];
        let list_w = (inner_w * 0.45).floor().min(inner_w);
        let right_x = cx + list_w + 2.0 * GAP;
        let right_w = (inner_w - list_w - 2.0 * GAP).max(0.0);
        let row_capacity = (ch / ROW_H).floor() as usize;
        let enabled = [right_x, cy + 20.0, right_w, 14.0];
        let settings_y = cy + 38.0;
        let setting_capacity = ((ch - 38.0) / ROW_H).floor().max(0.0) as usize;
        Self {
            panel,
            close,
            tabs,
            content,
            list_w,
            right_x,
            right_w,
            row_capacity,
            enabled,
            settings_y,
            setting_capacity,
        }
    }

    pub fn row(&self, index: usize) -> [f32; 4] {
        [
            self.content[0],
            self.content[1] + index as f32 * ROW_H,
            self.list_w,
            ROW_H - 1.0,
        ]
    }

    pub fn row_toggle(&self, index: usize) -> [f32; 4] {
        let row = self.row(index);
        [row[0] + row[2] - 34.0, row[1] + 1.0, 31.0, row[3] - 2.0]
    }

    pub fn setting_row(&self, index: usize) -> [f32; 4] {
        [
            self.right_x,
            self.settings_y + index as f32 * ROW_H,
            self.right_w,
            ROW_H - 1.0,
        ]
    }

    pub fn setting_button(&self, index: usize) -> [f32; 4] {
        let row = self.setting_row(index);
        let x = row[0] + (row[2] * 0.45).floor();
        [x, row[1], (row[0] + row[2] - x).max(0.0), row[3]]
    }

    pub fn setting_minus(&self, index: usize) -> [f32; 4] {
        let row = self.setting_row(index);
        [row[0] + row[2] - RANGE_CONTROLS_W, row[1], 20.0, row[3]]
    }

    pub fn setting_plus(&self, index: usize) -> [f32; 4] {
        let row = self.setting_row(index);
        [row[0] + row[2] - 22.0, row[1], 20.0, row[3]]
    }

    /// What lies under `at`, for the first `row_count` module rows and this module's settings.
    pub fn hit(&self, at: [f32; 2], row_count: usize, settings: Option<&Settings>) -> RawHit {
        if inside(self.close, at) {
            return RawHit::Close;
        }
        for (index, tab) in self.tabs.iter().enumerate() {
            if inside(*tab, at) {
                return RawHit::Tab(index);
            }
        }
        for index in 0..row_count.min(self.row_capacity) {
            if inside(self.row_toggle(index), at) {
                return RawHit::RowToggle(index);
            }
            if inside(self.row(index), at) {
                return RawHit::RowSelect(index);
            }
        }
        if inside(self.enabled, at) {
            return RawHit::Enabled;
        }
        if let Some(settings) = settings {
            for (index, (_, setting)) in settings.iter().take(self.setting_capacity).enumerate() {
                match setting {
                    Setting::Toggle(_) | Setting::Choice { .. } => {
                        if inside(self.setting_button(index), at) {
                            return RawHit::SettingButton(index);
                        }
                    }
                    Setting::Range { .. } => {
                        if inside(self.setting_minus(index), at) {
                            return RawHit::SettingMinus(index);
                        }
                        if inside(self.setting_plus(index), at) {
                            return RawHit::SettingPlus(index);
                        }
                    }
                    Setting::Color(_) => {}
                }
            }
        }
        RawHit::Miss
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawHit {
    Miss,
    Close,
    Tab(usize),
    RowSelect(usize),
    RowToggle(usize),
    Enabled,
    SettingButton(usize),
    SettingMinus(usize),
    SettingPlus(usize),
}

/// What a left click did: missed the controls, was consumed, changed saved state, or asked to close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Miss,
    Hit,
    Changed,
    Close,
}

/// Applies a left click at `at` in GUI pixels.
pub fn click(menu: &mut Menu, registry: &mut ModuleRegistry, at: [f32; 2]) -> Click {
    let ids: Vec<&'static str> = visible(registry, menu.category)
        .into_iter()
        .map(Module::id)
        .collect();
    let frame = Frame::new(menu.size);
    menu.scroll = menu.scroll.min(ids.len().saturating_sub(frame.row_capacity));
    let selected_id = selected_id(menu, &ids);
    let snapshot = selected_id.and_then(|id| registry.settings(id)).cloned();
    let rows = ids.len().saturating_sub(menu.scroll).min(frame.row_capacity);
    let raw = frame.hit(at, rows, snapshot.as_ref());
    match raw {
        RawHit::Miss => Click::Miss,
        RawHit::Close => Click::Close,
        RawHit::Tab(index) => {
            let Some(category) = Category::ALL.get(index).copied() else {
                return Click::Miss;
            };
            if menu.category != category {
                menu.category = category;
                menu.selected = None;
                menu.scroll = 0;
            }
            Click::Hit
        }
        RawHit::RowSelect(row) => {
            let Some(id) = ids.get(menu.scroll + row).copied() else {
                return Click::Miss;
            };
            menu.selected = Some(id);
            Click::Hit
        }
        RawHit::RowToggle(row) => {
            let Some(id) = ids.get(menu.scroll + row).copied() else {
                return Click::Miss;
            };
            if registry.toggle(id).is_some() {
                Click::Changed
            } else {
                Click::Miss
            }
        }
        RawHit::Enabled => {
            let Some(id) = selected_id else {
                return Click::Miss;
            };
            if registry.toggle(id).is_some() {
                Click::Changed
            } else {
                Click::Miss
            }
        }
        RawHit::SettingButton(index) | RawHit::SettingMinus(index) | RawHit::SettingPlus(index) => {
            step_setting(registry, selected_id, snapshot.as_ref(), index, raw)
        }
    }
}

fn step_setting(
    registry: &mut ModuleRegistry,
    module_id: Option<&'static str>,
    snapshot: Option<&Settings>,
    index: usize,
    raw: RawHit,
) -> Click {
    let Some(module_id) = module_id else {
        return Click::Miss;
    };
    let Some((key, setting)) = snapshot.and_then(|settings| settings.iter().nth(index)) else {
        return Click::Miss;
    };
    let key = key.to_owned();
    let changed = match (setting, raw) {
        (Setting::Toggle(value), RawHit::SettingButton(_)) => registry
            .settings_mut(module_id)
            .is_some_and(|settings| settings.set_toggle(&key, !value)),
        (
            Setting::Choice {
                index: current,
                options,
            },
            RawHit::SettingButton(_),
        ) if !options.is_empty() => {
            let next = (current + 1) % options.len();
            registry
                .settings_mut(module_id)
                .is_some_and(|settings| settings.set_choice(&key, next))
        }
        (
            Setting::Range {
                value, min, max, step,
            },
            RawHit::SettingMinus(_),
        ) => {
            let next = (*value - *step).clamp(*min, *max);
            next != *value
                && registry
                    .settings_mut(module_id)
                    .is_some_and(|settings| settings.set_number(&key, next))
        }
        (
            Setting::Range {
                value, min, max, step,
            },
            RawHit::SettingPlus(_),
        ) => {
            let next = (*value + *step).clamp(*min, *max);
            next != *value
                && registry
                    .settings_mut(module_id)
                    .is_some_and(|settings| settings.set_number(&key, next))
        }
        _ => false,
    };
    if changed { Click::Changed } else { Click::Hit }
}

/// Moves the module list by `step` rows (negative up); true when the offset changed.
pub fn scroll(menu: &mut Menu, registry: &ModuleRegistry, step: isize) -> bool {
    if step == 0 {
        return false;
    }
    let len = visible(registry, menu.category).len();
    let frame = Frame::new(menu.size);
    let max = len.saturating_sub(frame.row_capacity);
    let next = menu.scroll.saturating_add_signed(step).min(max);
    let changed = next != menu.scroll;
    menu.scroll = next;
    changed
}

/// A number without trailing zeros: `6`, `6.5`, `0.3`.
pub fn number_text(value: f64) -> String {
    let value = if value.abs() < 5e-10 { 0.0 } else { value };
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.3}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// Draws the whole menu and remembers the GUI size for hit-testing.
pub fn draw(
    draw: &mut dyn DrawContext,
    menu: &mut Menu,
    registry: &ModuleRegistry,
    mouse: [f32; 2],
) {
    let size = draw.size();
    menu.size = size;
    let frame = Frame::new(size);
    let list = visible(registry, menu.category);
    menu.scroll = menu.scroll.min(list.len().saturating_sub(frame.row_capacity));
    let selected = selected(menu, registry);
    let settings: Vec<(&str, &Setting)> = selected
        .map(|module| module.settings().iter().collect())
        .unwrap_or_default();

    draw.fill(expand(frame.panel, 1.0), BORDER);
    draw.fill(frame.panel, PANEL);
    draw.fill(
        [frame.panel[0], frame.panel[1], frame.panel[2], HEADER_H],
        HEADER,
    );
    draw.text(
        "Comet-rs",
        [frame.panel[0] + PAD, frame.panel[1] + 4.0],
        INK,
        false,
    );
    button(
        draw,
        frame.close,
        "Done",
        BUTTON,
        INK,
        inside(frame.close, mouse),
    );

    for (index, tab) in frame.tabs.iter().enumerate() {
        let Some(category) = Category::ALL.get(index) else {
            continue;
        };
        let active = *category == menu.category;
        let bg = if active { TAB_ACTIVE } else { TAB };
        let fg = if active { INK } else { MUTED };
        button(
            draw,
            *tab,
            tab_label(*category),
            bg,
            fg,
            inside(*tab, mouse),
        );
    }

    if list.is_empty() {
        draw.text(
            "No modules",
            [frame.content[0] + 2.0, frame.content[1] + 4.0],
            MUTED,
            false,
        );
    }
    let rows = list.len().saturating_sub(menu.scroll).min(frame.row_capacity);
    for row in 0..rows {
        let Some(module) = list.get(menu.scroll + row) else {
            continue;
        };
        let rect = frame.row(row);
        let is_selected = selected.is_some_and(|s| s.id() == module.id());
        if is_selected {
            draw.fill(rect, ROW_SELECTED);
        } else if inside(rect, mouse) {
            draw.fill(rect, ROW_HOVER);
        }
        let name = fit(draw, module.name(), rect[2] - 40.0);
        let color = if is_selected { INK } else { DIM };
        draw.text(&name, [rect[0] + 3.0, rect[1] + 4.0], color, false);
        let toggle = frame.row_toggle(row);
        let (bg, label) = if module.enabled() {
            (BUTTON_ON, "ON")
        } else {
            (BUTTON_OFF, "OFF")
        };
        button(draw, toggle, label, bg, INK, inside(toggle, mouse));
    }
    if list.len() > frame.row_capacity {
        let track = [
            frame.content[0] + frame.list_w - 2.0,
            frame.content[1],
            2.0,
            frame.content[3],
        ];
        draw.fill(track, BUTTON);
        let share = frame.row_capacity as f32 / list.len() as f32;
        let thumb_h = (track[3] * share).max(8.0);
        let max_scroll = list.len() - frame.row_capacity;
        let progress = menu.scroll as f32 / max_scroll as f32;
        let thumb_y = track[1] + (track[3] - thumb_h) * progress;
        draw.fill([track[0], thumb_y, track[2], thumb_h], ACCENT);
    }

    let Some(module) = selected else {
        return;
    };
    let rx = frame.right_x;
    let rw = frame.right_w;
    let cy = frame.content[1];
    let mut title = module.name().to_owned();
    if module.is_hud() {
        title.push_str(" [HUD]");
    }
    draw.text(&fit(draw, &title, rw), [rx, cy], INK, false);
    draw.text(
        &fit(draw, module.description(), rw),
        [rx, cy + 10.0],
        MUTED,
        false,
    );
    let on = module.enabled();
    button(
        draw,
        frame.enabled,
        if on { "Enabled: ON" } else { "Enabled: OFF" },
        if on { BUTTON_ON } else { BUTTON_OFF },
        INK,
        inside(frame.enabled, mouse),
    );
    // shortcut: settings past the panel height are hidden, add a settings scroll when a module has more than fit
    for (index, (key, setting)) in settings.iter().take(frame.setting_capacity).enumerate() {
        draw_setting(draw, &frame, index, key, setting, mouse);
    }
}

fn draw_setting(
    draw: &mut dyn DrawContext,
    frame: &Frame,
    index: usize,
    key: &str,
    setting: &Setting,
    mouse: [f32; 2],
) {
    let row = frame.setting_row(index);
    let label = fit(draw, key, row[2] - RANGE_CONTROLS_W - 2.0);
    draw.text(&label, [row[0], row[1] + 4.0], DIM, false);
    match setting {
        Setting::Toggle(value) => {
            let rect = frame.setting_button(index);
            let (bg, label) = if *value {
                (BUTTON_ON, "true")
            } else {
                (BUTTON_OFF, "false")
            };
            button(draw, rect, label, bg, INK, inside(rect, mouse));
        }
        Setting::Choice {
            index: current,
            options,
        } => {
            let rect = frame.setting_button(index);
            let value = options.get(*current).map(String::as_str).unwrap_or("?");
            let label = fit(draw, value, rect[2] - 4.0);
            button(draw, rect, &label, BUTTON, INK, inside(rect, mouse));
        }
        Setting::Range { value, .. } => {
            let minus = frame.setting_minus(index);
            let plus = frame.setting_plus(index);
            let value_rect = [
                minus[0] + minus[2],
                row[1],
                plus[0] - (minus[0] + minus[2]),
                row[3],
            ];
            button(draw, minus, "-", BUTTON, INK, inside(minus, mouse));
            draw_centered(draw, value_rect, &number_text(*value), INK);
            button(draw, plus, "+", BUTTON, INK, inside(plus, mouse));
        }
        Setting::Color(value) => {
            let rect = [
                row[0] + row[2] - RANGE_CONTROLS_W,
                row[1],
                RANGE_CONTROLS_W,
                row[3],
            ];
            draw_centered(draw, rect, &format!("#{value:06x}"), INK);
        }
    }
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

fn expand(rect: [f32; 4], by: f32) -> [f32; 4] {
    [
        rect[0] - by,
        rect[1] - by,
        rect[2] + 2.0 * by,
        rect[3] + 2.0 * by,
    ]
}

fn draw_centered(draw: &mut dyn DrawContext, rect: [f32; 4], text: &str, color: u32) {
    let width = draw.text_width(text);
    draw.text(
        text,
        [
            rect[0] + (rect[2] - width) / 2.0,
            rect[1] + (rect[3] - 8.0) / 2.0,
        ],
        color,
        false,
    );
}

fn button(draw: &mut dyn DrawContext, rect: [f32; 4], label: &str, bg: u32, fg: u32, hovered: bool) {
    draw.fill(rect, bg);
    if hovered {
        draw.fill(rect, HOVER_TINT);
    }
    draw_centered(draw, rect, label, fg);
}

/// `text` cut to `max_w` with a trailing `..` when it does not fit.
fn fit(draw: &dyn DrawContext, text: &str, max_w: f32) -> String {
    if draw.text_width(text) <= max_w {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut trial = out.clone();
        trial.push(ch);
        trial.push_str("..");
        if draw.text_width(&trial) > max_w {
            break;
        }
        out.push(ch);
    }
    out.push_str("..");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::settings::Setting;
    use crate::modules;

    fn center(rect: [f32; 4]) -> [f32; 2] {
        [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0]
    }

    #[test]
    fn frame_has_tabs_rows_and_the_selected_panel() {
        let frame = Frame::new([427.0, 240.0]);
        assert_eq!(frame.panel[0] + frame.panel[2] / 2.0, 213.5);
        assert_eq!(frame.tabs.len(), 6);
        assert!(frame.row_capacity >= 9);
        assert!(frame.setting_capacity >= 9);
        for (i, tab) in frame.tabs.iter().enumerate() {
            assert_eq!(frame.hit(center(*tab), 0, None), RawHit::Tab(i));
        }
        assert_eq!(frame.hit(center(frame.close), 0, None), RawHit::Close);
        assert_eq!(frame.hit(center(frame.enabled), 0, None), RawHit::Enabled);
        assert_eq!(
            frame.hit(center(frame.row_toggle(2)), 3, None),
            RawHit::RowToggle(2)
        );
        assert_eq!(
            frame.hit(center(frame.row(2)), 3, None),
            RawHit::RowSelect(2)
        );
        // Rows past what the category has are dead.
        assert_eq!(frame.hit(center(frame.row(2)), 2, None), RawHit::Miss);
    }

    #[test]
    fn setting_hits_depend_on_the_setting_kind() {
        let frame = Frame::new([427.0, 240.0]);
        let mut settings = Settings::new();
        settings.define("alpha", Setting::toggle(true)).unwrap();
        settings
            .define("beta", Setting::range(0.0, 10.0, 0.5, 5.0))
            .unwrap();
        assert_eq!(
            frame.hit(center(frame.setting_button(0)), 0, Some(&settings)),
            RawHit::SettingButton(0)
        );
        assert_eq!(
            frame.hit(center(frame.setting_minus(1)), 0, Some(&settings)),
            RawHit::SettingMinus(1)
        );
        assert_eq!(
            frame.hit(center(frame.setting_plus(1)), 0, Some(&settings)),
            RawHit::SettingPlus(1)
        );
        // A range has no value button even though the toggle's button rectangle covers it.
        assert_eq!(
            frame.hit(
                [frame.setting_button(1)[0] + 2.0, frame.setting_row(1)[1] + 4.0],
                0,
                Some(&settings)
            ),
            RawHit::Miss
        );
    }

    #[test]
    fn clicks_switch_category_select_and_toggle_modules() {
        let mut registry = modules::registry();
        let mut menu = Menu::default();
        let frame = Frame::new(menu.size);

        assert_eq!(click(&mut menu, &mut registry, center(frame.tabs[3])), Click::Hit);
        assert_eq!(menu.category, Category::Render);
        assert_eq!(visible(&registry, Category::Render).len(), 40);
        assert!(!registry.is_any_enabled());

        // Row 0 is Coordinates, row 1 Active Modules, row 2 Zoom.
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.row_toggle(1))),
            Click::Changed
        );
        assert!(registry.is_enabled("active_modules"));
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.row(0))),
            Click::Hit
        );
        assert_eq!(menu.selected, Some("coordinates"));
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.enabled)),
            Click::Changed
        );
        assert!(registry.is_enabled("coordinates"));
        assert_eq!(click(&mut menu, &mut registry, center(frame.close)), Click::Close);
        assert_eq!(click(&mut menu, &mut registry, [1.0, 1.0]), Click::Miss);
    }

    #[test]
    fn clicks_edit_choice_toggle_and_range_settings() {
        let mut registry = modules::registry();
        let mut menu = Menu {
            category: Category::Render,
            ..Default::default()
        };
        let frame = Frame::new(menu.size);

        // Coordinates: corner (choice, index 0) then shadow (toggle, true).
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.setting_button(0))),
            Click::Changed
        );
        assert_eq!(
            registry.settings("coordinates").unwrap().choice("corner"),
            Some(1)
        );
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.setting_button(1))),
            Click::Changed
        );
        assert_eq!(
            registry.settings("coordinates").unwrap().toggle("shadow"),
            Some(false)
        );

        // Zoom: hide-hud, scroll-sensitivity (range), sensitivity, show-hands, smooth, zoom.
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.row(2))),
            Click::Hit
        );
        assert_eq!(menu.selected, Some("zoom"));
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.setting_minus(1))),
            Click::Changed
        );
        assert_eq!(
            registry.settings("zoom").unwrap().number("scroll-sensitivity"),
            Some(0.9)
        );
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.setting_plus(5))),
            Click::Changed
        );
        assert_eq!(
            registry.settings("zoom").unwrap().number("zoom"),
            Some(6.5)
        );
        // Clamped at the top: further plus clicks change nothing.
        for _ in 0..10 {
            click(&mut menu, &mut registry, center(frame.setting_plus(5)));
        }
        assert_eq!(registry.settings("zoom").unwrap().number("zoom"), Some(10.0));
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.setting_plus(5))),
            Click::Hit
        );
    }

    #[test]
    fn scroll_clamps_and_clicks_follow_the_offset() {
        let ids = [
            "m00", "m01", "m02", "m03", "m04", "m05", "m06", "m07", "m08", "m09", "m10", "m11",
            "m12", "m13", "m14", "m15", "m16", "m17", "m18", "m19",
        ];
        let mut registry = ModuleRegistry::new();
        for id in ids {
            registry
                .register(Module::new(id, id, Category::Render, ""))
                .unwrap();
        }
        let mut menu = Menu {
            category: Category::Render,
            ..Default::default()
        };
        let frame = Frame::new(menu.size);
        let max = ids.len() - frame.row_capacity;
        assert!(!scroll(&mut menu, &registry, -1));
        assert!(scroll(&mut menu, &registry, 1));
        assert_eq!(menu.scroll, 1);
        assert!(scroll(&mut menu, &registry, 100));
        assert_eq!(menu.scroll, max);
        assert!(!scroll(&mut menu, &registry, 1));

        // The first visible row is now the module at index `max`.
        assert_eq!(
            click(&mut menu, &mut registry, center(frame.row_toggle(0))),
            Click::Changed
        );
        assert!(registry.is_enabled(ids[max]));
        assert_eq!(menu.selected, None);
        assert_eq!(selected(&menu, &registry).map(Module::id), Some(ids[max]));
    }

    #[test]
    fn selection_falls_back_to_the_first_module_of_the_category() {
        let registry = modules::registry();
        let mut menu = Menu {
            category: Category::Render,
            ..Default::default()
        };
        assert_eq!(selected(&menu, &registry).map(Module::id), Some("coordinates"));
        menu.selected = Some("zoom");
        assert_eq!(selected(&menu, &registry).map(Module::id), Some("zoom"));
        menu.category = Category::Combat;
        assert_eq!(selected(&menu, &registry).map(Module::id), Some("auto_totem"));
        menu.category = Category::Player;
        assert!(selected(&menu, &registry).is_none());
    }

    #[test]
    fn number_text_trims_zeros() {
        assert_eq!(number_text(6.0), "6");
        assert_eq!(number_text(6.5), "6.5");
        assert_eq!(number_text(0.1 + 0.2), "0.3");
        assert_eq!(number_text(-0.0), "0");
    }
}
