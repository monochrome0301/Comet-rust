//! GUIMove's pure screen filtering and arrow rotation.

use crate::core::settings::Settings;

pub const MODULE: &str = "gui_move";
pub const SCREENS: [&str; 3] = ["gui", "inventory", "both"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiMoveSettings {
    pub screens: usize,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
    pub arrows_rotate: bool,
    pub rotate_speed: f64,
}

impl Default for GuiMoveSettings {
    fn default() -> Self {
        Self {
            screens: 1,
            jump: true,
            sneak: true,
            sprint: true,
            arrows_rotate: true,
            rotate_speed: 4.0,
        }
    }
}

impl GuiMoveSettings {
    pub fn from_settings(settings: &Settings) -> Self {
        let d = Self::default();
        Self {
            screens: settings.choice("guis").unwrap_or(d.screens),
            jump: settings.toggle("jump").unwrap_or(d.jump),
            sneak: settings.toggle("sneak").unwrap_or(d.sneak),
            sprint: settings.toggle("sprint").unwrap_or(d.sprint),
            arrows_rotate: settings
                .toggle("arrows-rotate")
                .unwrap_or(d.arrows_rotate),
            rotate_speed: settings
                .number("rotate-speed")
                .unwrap_or(d.rotate_speed),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiMoveState {
    pub arrow_left: bool,
    pub arrow_right: bool,
    pub arrow_up: bool,
    pub arrow_down: bool,
}

/// Screens where an edit box or chat owns keys, so movement must pass through untouched.
fn text_screen(id: &str) -> bool {
    matches!(
        id,
        "chat"
            | "sign_edit"
            | "hanging_sign_edit"
            | "book_edit"
            | "book_sign"
            | "anvil"
            | "command_block"
            | "structure_block"
            | "creative"
    )
}

/// Whether GUIMove applies to the open screen.
pub fn screen_allowed(settings: &GuiMoveSettings, screen_id: Option<&str>, has_menu: bool) -> bool {
    let Some(id) = screen_id else {
        return false;
    };
    if text_screen(id) {
        return false;
    }
    let inventory = id == "inventory" || (has_menu && id == "inventory");
    match settings.screens {
        0 => true,
        1 => inventory,
        _ => true,
    }
}

/// Per-tick rotation delta from the arrow keys.
pub fn arrow_rotation(settings: &GuiMoveSettings, state: &GuiMoveState) -> (f32, f32) {
    if !settings.arrows_rotate {
        return (0.0, 0.0);
    }
    let step = settings.rotate_speed as f32;
    let mut yaw = 0.0;
    let mut pitch = 0.0;
    if state.arrow_left {
        yaw -= step;
    }
    if state.arrow_right {
        yaw += step;
    }
    if state.arrow_up {
        pitch -= step;
    }
    if state.arrow_down {
        pitch += step;
    }
    (yaw, pitch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_registered_module() {
        let registry = crate::modules::registry();
        let settings = registry.settings(MODULE).unwrap();
        assert_eq!(
            GuiMoveSettings::from_settings(settings),
            GuiMoveSettings::default()
        );
    }

    #[test]
    fn inventory_mode_only_allows_inventory() {
        let settings = GuiMoveSettings::default();
        assert!(screen_allowed(&settings, Some("inventory"), true));
        assert!(!screen_allowed(&settings, Some("paused"), false));
        assert!(!screen_allowed(&settings, Some("chat"), false));
        let mut both = settings;
        both.screens = 2;
        assert!(screen_allowed(&both, Some("options"), false));
    }

    #[test]
    fn arrows_rotate_by_speed() {
        let settings = GuiMoveSettings::default();
        let state = GuiMoveState {
            arrow_left: true,
            arrow_down: true,
            ..GuiMoveState::default()
        };
        assert_eq!(arrow_rotation(&settings, &state), (-4.0, 4.0));
    }
}
