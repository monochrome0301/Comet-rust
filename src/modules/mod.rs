//! Built-in modules and their pure logic.
pub mod render;

use crate::core::module::{Category, Module};
use crate::core::registry::ModuleRegistry;
use crate::core::settings::Setting;
use crate::modules::render::hud;
use crate::modules::render::zoom;

/// Every built-in module, registered once.
pub fn registry() -> ModuleRegistry {
    let mut registry = ModuleRegistry::new();
    for module in builtins() {
        registry
            .register(module)
            .expect("built-in module ids are unique");
    }
    registry
}

pub fn builtins() -> Vec<Module> {
    vec![
        Module::new(
            hud::COORDS_MODULE,
            "Coordinates",
            Category::Render,
            "Shows your position and facing on the HUD.",
        )
        .hud()
        .with_setting("corner", Setting::choice(&hud::CORNERS, 0))
        .with_setting("shadow", Setting::toggle(true)),
        Module::new(
            hud::ACTIVE_MODULE,
            "Active Modules",
            Category::Render,
            "Lists your active modules on the HUD.",
        )
        .hud()
        .with_setting("corner", Setting::choice(&hud::CORNERS, 1))
        .with_setting("shadow", Setting::toggle(true)),
        Module::new(
            zoom::MODULE,
            "Zoom",
            Category::Render,
            "Zooms your view.",
        )
        .with_setting("zoom", Setting::range(1.0, 10.0, 0.5, 6.0))
        .with_setting(
            "scroll-sensitivity",
            Setting::range(0.0, 5.0, 0.1, 1.0),
        )
        .with_setting("smooth", Setting::toggle(true))
        .with_setting("sensitivity", Setting::toggle(true))
        .with_setting("hide-hud", Setting::toggle(false))
        .with_setting("show-hands", Setting::toggle(false)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_register_and_start_disabled() {
        let registry = registry();
        assert_eq!(registry.len(), 3);
        assert!(!registry.is_any_enabled());
        assert!(registry.get("coordinates").is_some_and(Module::is_hud));
        assert!(registry.get("active_modules").is_some_and(Module::is_hud));
        assert!(registry.get("zoom").is_some_and(|m| !m.is_hud()));
    }

    #[test]
    fn zoom_defaults_match_the_pure_settings() {
        let registry = registry();
        let settings = registry.settings("zoom").unwrap();
        assert_eq!(
            zoom::ZoomSettings::from_settings(settings),
            zoom::ZoomSettings::default()
        );
    }

    #[test]
    fn builtin_state_round_trips() {
        let mut registry = registry();
        registry.toggle("zoom").unwrap();
        registry.toggle("coordinates").unwrap();
        registry
            .settings_mut("coordinates")
            .unwrap()
            .set_choice("corner", 3);
        let text = registry.encode_state();

        let mut restored = registry::empty_like();
        assert!(restored.apply_state(&text) > 0);
        assert!(restored.is_enabled("zoom"));
        assert!(restored.is_enabled("coordinates"));
        assert_eq!(
            restored.settings("coordinates").unwrap().choice("corner"),
            Some(3)
        );
    }

    mod registry {
        use crate::modules;

        pub fn empty_like() -> modules::ModuleRegistry {
            let mut r = modules::ModuleRegistry::new();
            for module in modules::builtins() {
                r.register(module).unwrap();
            }
            r
        }
    }
}
