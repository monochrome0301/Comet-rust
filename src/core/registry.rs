//! Every module the mod knows, its toggles, and the active subset hooks walk.

use super::module::Module;
use super::settings::{Settings, parse_bool};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateId(&'static str),
}

#[derive(Default)]
pub struct ModuleRegistry {
    modules: Vec<Module>,
    /// Indices into `modules` of the enabled ones, ascending.
    active: Vec<usize>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, module: Module) -> Result<(), RegistryError> {
        if self.modules.iter().any(|m| m.id() == module.id()) {
            return Err(RegistryError::DuplicateId(module.id()));
        }
        let index = self.modules.len();
        if module.enabled() {
            self.active.push(index);
        }
        self.modules.push(module);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.modules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    pub fn modules(&self) -> &[Module] {
        &self.modules
    }

    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    /// The fast path hooks check before doing any per-module work.
    pub fn is_any_enabled(&self) -> bool {
        !self.active.is_empty()
    }

    pub fn active(&self) -> impl Iterator<Item = &Module> {
        self.active.iter().map(|&i| &self.modules[i])
    }

    /// Exact id first, then a case-insensitive id or display name.
    fn index_of(&self, key: &str) -> Option<usize> {
        self.modules
            .iter()
            .position(|m| m.id() == key)
            .or_else(|| {
                self.modules.iter().position(|m| {
                    m.id().eq_ignore_ascii_case(key) || m.name().eq_ignore_ascii_case(key)
                })
            })
    }

    pub fn get(&self, key: &str) -> Option<&Module> {
        self.index_of(key).map(|i| &self.modules[i])
    }

    pub fn settings(&self, key: &str) -> Option<&Settings> {
        self.get(key).map(Module::settings)
    }

    pub fn settings_mut(&mut self, key: &str) -> Option<&mut Settings> {
        self.index_of(key).map(|i| self.modules[i].settings_mut())
    }

    pub fn is_enabled(&self, key: &str) -> bool {
        self.index_of(key)
            .is_some_and(|i| self.modules[i].enabled())
    }

    /// Sets the module's state; `None` when no module matches `key`.
    pub fn set_enabled(&mut self, key: &str, enabled: bool) -> Option<bool> {
        let index = self.index_of(key)?;
        self.modules[index].assign_enabled(enabled);
        self.rebuild_active();
        Some(enabled)
    }

    /// Flips the module's state and returns the new one; `None` when unknown.
    pub fn toggle(&mut self, key: &str) -> Option<bool> {
        let index = self.index_of(key)?;
        let next = !self.modules[index].enabled();
        self.modules[index].assign_enabled(next);
        self.rebuild_active();
        Some(next)
    }

    fn rebuild_active(&mut self) {
        self.active.clear();
        self.active.extend(
            self.modules
                .iter()
                .enumerate()
                .filter(|(_, m)| m.enabled())
                .map(|(i, _)| i),
        );
    }

    /// The whole state as text:
    /// `<module>.enabled=true|false` and `<module>.<setting>=<value>` lines.
    pub fn encode_state(&self) -> String {
        let mut out = String::new();
        for module in &self.modules {
            out.push_str(module.id());
            out.push_str(".enabled=");
            out.push_str(if module.enabled() { "true\n" } else { "false\n" });
            for line in module.settings().encode().lines() {
                out.push_str(module.id());
                out.push('.');
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }

    /// Applies `<module>.<key>=<value>` lines, ignoring unknown modules and invalid values;
    /// returns how many lines applied.
    pub fn apply_state(&mut self, text: &str) -> usize {
        let mut applied = 0;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some((module_id, rest)) = key.trim().split_once('.') else {
                continue;
            };
            let Some(index) = self.modules.iter().position(|m| m.id() == module_id) else {
                continue;
            };
            if rest == "enabled" {
                if let Some(on) = parse_bool(value) {
                    self.modules[index].assign_enabled(on);
                    applied += 1;
                }
            } else if self.modules[index].settings_mut().apply_entry(rest, value) {
                applied += 1;
            }
        }
        self.rebuild_active();
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::module::Category;
    use crate::core::settings::Setting;

    fn sample() -> ModuleRegistry {
        let mut registry = ModuleRegistry::new();
        registry
            .register(
                Module::new("zoom", "Zoom", Category::Render, "Zooms the view")
                    .with_setting("level", Setting::range(2.0, 10.0, 1.0, 4.0)),
            )
            .unwrap();
        registry
            .register(Module::new(
                "coords",
                "Coordinates",
                Category::Render,
                "Shows the position",
            ))
            .unwrap();
        registry
    }

    #[test]
    fn registers_once_per_id() {
        let mut registry = sample();
        assert_eq!(registry.len(), 2);
        assert_eq!(
            registry.register(Module::new("zoom", "Other", Category::Misc, "")),
            Err(RegistryError::DuplicateId("zoom"))
        );
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn toggles_keep_the_active_list_in_step() {
        let mut registry = sample();
        assert!(!registry.is_any_enabled());
        assert_eq!(registry.toggle("zoom"), Some(true));
        assert!(registry.is_any_enabled());
        assert_eq!(registry.active_count(), 1);
        assert_eq!(
            registry.active().map(Module::id).collect::<Vec<_>>(),
            ["zoom"]
        );

        assert_eq!(registry.set_enabled("coords", true), Some(true));
        assert_eq!(registry.active_count(), 2);
        assert_eq!(registry.set_enabled("coords", false), Some(false));
        assert_eq!(
            registry.active().map(Module::id).collect::<Vec<_>>(),
            ["zoom"]
        );

        assert_eq!(registry.toggle("nope"), None);
        assert_eq!(registry.set_enabled("nope", true), None);
        assert!(!registry.is_enabled("nope"));
    }

    #[test]
    fn lookup_accepts_id_or_name() {
        let mut registry = sample();
        assert_eq!(registry.get("zoom").map(Module::id), Some("zoom"));
        assert_eq!(registry.get("Zoom").map(Module::id), Some("zoom"));
        assert_eq!(registry.get("COORDINATES").map(Module::id), Some("coords"));
        assert!(registry.get("missing").is_none());
        assert!(registry.settings("zoom").is_some());
        assert!(registry.settings_mut("zoom").unwrap().set_number("level", 6.0));
        assert_eq!(registry.settings("zoom").unwrap().number("level"), Some(6.0));
    }

    #[test]
    fn state_round_trips() {
        let mut registry = sample();
        registry.toggle("zoom").unwrap();
        registry.settings_mut("zoom").unwrap().set_number("level", 6.0);
        let text = registry.encode_state();
        assert_eq!(
            text,
            "zoom.enabled=true\nzoom.level=6\ncoords.enabled=false\n"
        );

        let mut restored = sample();
        assert_eq!(restored.apply_state(&text), 3);
        assert!(restored.is_enabled("zoom"));
        assert!(!restored.is_enabled("coords"));
        assert_eq!(restored.settings("zoom").unwrap().number("level"), Some(6.0));
        assert_eq!(restored.active_count(), 1);
        assert_eq!(restored.encode_state(), text);
    }

    #[test]
    fn state_ignores_unknown_and_bad_lines() {
        let mut registry = sample();
        let applied = registry.apply_state(
            "# saved\ngone.enabled=true\nzoom.enabled=maybe\nzoom.level=99\nzoom.level=8\ncoords.enabled=on\ngarbage\n",
        );
        assert_eq!(applied, 1);
        assert_eq!(registry.settings("zoom").unwrap().number("level"), Some(8.0));
        assert!(!registry.is_enabled("zoom"));
        assert_eq!(registry.active_count(), 0);
    }
}
