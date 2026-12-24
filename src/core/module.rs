//! A module's metadata and its own toggle and settings.

use std::fmt;

use super::settings::Settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Combat,
    Player,
    Movement,
    Render,
    World,
    Misc,
}

impl Category {
    pub const ALL: [Self; 6] = [
        Self::Combat,
        Self::Player,
        Self::Movement,
        Self::Render,
        Self::World,
        Self::Misc,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Combat => "combat",
            Self::Player => "player",
            Self::Movement => "movement",
            Self::Render => "render",
            Self::World => "world",
            Self::Misc => "misc",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

#[derive(Clone, Debug)]
pub struct Module {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: Category,
    hud: bool,
    enabled: bool,
    settings: Settings,
}

impl Module {
    /// `id` is the snake_case name used in commands and saved state; it must not hold `.`.
    pub fn new(
        id: &'static str,
        name: &'static str,
        category: Category,
        description: &'static str,
    ) -> Self {
        debug_assert!(!id.is_empty() && !id.contains('.'));
        Self {
            id,
            name,
            description,
            category,
            hud: false,
            enabled: false,
            settings: Settings::new(),
        }
    }

    /// Marks a HUD element: shown on screen, left out of the active-modules list.
    pub fn hud(mut self) -> Self {
        self.hud = true;
        self
    }

    pub fn is_hud(&self) -> bool {
        self.hud
    }

    pub fn with_setting(mut self, key: &str, setting: super::settings::Setting) -> Self {
        self.settings
            .define(key, setting)
            .expect("built-in module settings must be valid");
        self
    }

    pub fn id(&self) -> &'static str {
        self.id
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn description(&self) -> &'static str {
        self.description
    }

    pub fn category(&self) -> Category {
        self.category
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// Only the registry changes this, so its active list stays in step.
    pub(crate) fn assign_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}
