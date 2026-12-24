//! `/comet` client commands: pure text in, reply text out.

use super::registry::ModuleRegistry;

pub const ROOT: &str = "comet";

/// The usages registered with the client's command tree.
pub const USAGES: [&str; 4] = [
    "comet",
    "comet list",
    "comet toggle <module:word> [state:boolean]",
    "comet set <module:word> <setting:word> <value:string>",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub text: String,
    /// Whether the registry changed and should be saved.
    pub changed: bool,
}

impl Reply {
    fn new(text: String, changed: bool) -> Self {
        Self { text, changed }
    }
}

/// Handles a command line; `None` when the line is not ours.
pub fn handle(registry: &mut ModuleRegistry, line: &str) -> Option<Reply> {
    let line = line.trim().trim_start_matches('/');
    let mut words = line.split_whitespace();
    if words.next() != Some(ROOT) {
        return None;
    }

    let reply = match (words.next(), words.next(), words.next(), words.next()) {
        (None, _, _, _) | (Some("list"), None, _, _) => list(registry),
        (Some("toggle"), Some(module), state, _) => toggle(registry, module, state),
        (Some("set"), Some(module), Some(key), Some(value)) => set(registry, module, key, value),
        _ => Reply::new(usage(), false),
    };
    Some(reply)
}

fn list(registry: &ModuleRegistry) -> Reply {
    if registry.is_empty() {
        return Reply::new("Comet-rs: no modules registered".to_owned(), false);
    }
    let active: Vec<&str> = registry.active().map(|m| m.name()).collect();
    let text = if active.is_empty() {
        format!("Comet-rs: 0/{} active", registry.len())
    } else {
        format!(
            "Comet-rs: {}/{} active ({})",
            active.len(),
            registry.len(),
            active.join(", ")
        )
    };
    Reply::new(text, false)
}

fn toggle(registry: &mut ModuleRegistry, module: &str, state: Option<&str>) -> Reply {
    let wanted = match state {
        None => None,
        Some(text) => match parse_state(text) {
            Some(on) => Some(on),
            None => {
                return Reply::new(
                    format!("Expected on or off, got '{text}'"),
                    false,
                );
            }
        },
    };
    let Some(name) = registry.get(module).map(|m| m.name()) else {
        return Reply::new(format!("Unknown module: {module}"), false);
    };
    let next = match wanted {
        Some(on) => registry.set_enabled(module, on),
        None => registry.toggle(module),
    };
    let Some(on) = next else {
        return Reply::new(format!("Unknown module: {module}"), false);
    };
    Reply::new(
        format!("{name} toggled {}", if on { "on" } else { "off" }),
        true,
    )
}

fn set(registry: &mut ModuleRegistry, module: &str, key: &str, value: &str) -> Reply {
    let Some(name) = registry.get(module).map(|m| m.name()) else {
        return Reply::new(format!("Unknown module: {module}"), false);
    };
    if registry.settings(module).and_then(|s| s.get(key)).is_none() {
        return Reply::new(format!("Unknown setting: {key}"), false);
    }
    if registry
        .settings_mut(module)
        .is_some_and(|s| s.apply_entry(key, value))
    {
        Reply::new(format!("{name}: {key} set to {value}"), true)
    } else {
        Reply::new(format!("Invalid value for {key}: {value}"), false)
    }
}

fn parse_state(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "on" | "true" | "1" => Some(true),
        "off" | "false" | "0" => Some(false),
        _ => None,
    }
}

fn usage() -> String {
    "Usage: /comet list | /comet toggle <module> [on|off] | /comet set <module> <setting> <value>"
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::module::{Category, Module};

    fn sample() -> ModuleRegistry {
        use crate::core::settings::Setting;

        let mut registry = ModuleRegistry::new();
        registry
            .register(
                Module::new("zoom", "Zoom", Category::Render, "")
                    .with_setting("zoom", Setting::range(1.0, 10.0, 0.5, 6.0)),
            )
            .unwrap();
        registry
            .register(Module::new("coords", "Coordinates", Category::Render, ""))
            .unwrap();
        registry
    }

    #[test]
    fn ignores_other_commands() {
        let mut registry = sample();
        assert_eq!(handle(&mut registry, "gamemode creative"), None);
        assert_eq!(handle(&mut registry, "cometx list"), None);
        assert_eq!(handle(&mut registry, ""), None);
    }

    #[test]
    fn lists_modules_and_active_ones() {
        let mut registry = ModuleRegistry::new();
        assert_eq!(
            handle(&mut registry, "comet").unwrap().text,
            "Comet-rs: no modules registered"
        );

        let mut registry = sample();
        assert_eq!(
            handle(&mut registry, "/comet list").unwrap().text,
            "Comet-rs: 0/2 active"
        );
        registry.toggle("zoom").unwrap();
        let reply = handle(&mut registry, "comet").unwrap();
        assert_eq!(reply.text, "Comet-rs: 1/2 active (Zoom)");
        assert!(!reply.changed);
    }

    #[test]
    fn toggles_by_id_or_name_and_sets_explicit_state() {
        let mut registry = sample();

        let reply = handle(&mut registry, "comet toggle zoom").unwrap();
        assert_eq!(reply.text, "Zoom toggled on");
        assert!(reply.changed);
        assert!(registry.is_enabled("zoom"));

        let reply = handle(&mut registry, "/comet toggle zoom").unwrap();
        assert_eq!(reply.text, "Zoom toggled off");
        assert!(!registry.is_enabled("zoom"));

        let reply = handle(&mut registry, "comet toggle Coordinates on").unwrap();
        assert_eq!(reply.text, "Coordinates toggled on");
        assert!(registry.is_enabled("coords"));

        let reply = handle(&mut registry, "comet toggle coords false").unwrap();
        assert_eq!(reply.text, "Coordinates toggled off");
        assert!(!registry.is_enabled("coords"));
    }

    #[test]
    fn sets_validated_settings() {
        let mut registry = sample();
        let reply = handle(&mut registry, "comet set zoom zoom 8.5").unwrap();
        assert_eq!(reply.text, "Zoom: zoom set to 8.5");
        assert!(reply.changed);
        assert_eq!(registry.settings("zoom").unwrap().number("zoom"), Some(8.5));

        let reply = handle(&mut registry, "comet set zoom zoom 99").unwrap();
        assert_eq!(reply.text, "Invalid value for zoom: 99");
        assert!(!reply.changed);
        assert_eq!(registry.settings("zoom").unwrap().number("zoom"), Some(8.5));

        let reply = handle(&mut registry, "comet set zoom missing 1").unwrap();
        assert_eq!(reply.text, "Unknown setting: missing");
        let reply = handle(&mut registry, "comet set missing zoom 2").unwrap();
        assert_eq!(reply.text, "Unknown module: missing");
        let reply = handle(&mut registry, "comet set zoom").unwrap();
        assert!(reply.text.starts_with("Usage:"));
    }

    #[test]
    fn reports_bad_input() {
        let mut registry = sample();
        let reply = handle(&mut registry, "comet toggle missing").unwrap();
        assert_eq!(reply.text, "Unknown module: missing");
        assert!(!reply.changed);

        let reply = handle(&mut registry, "comet toggle zoom sideways").unwrap();
        assert_eq!(reply.text, "Expected on or off, got 'sideways'");
        assert!(!reply.changed);
        assert!(!registry.is_enabled("zoom"));

        let reply = handle(&mut registry, "comet toggle").unwrap();
        assert!(reply.text.starts_with("Usage:"));
        let reply = handle(&mut registry, "comet dance").unwrap();
        assert!(reply.text.starts_with("Usage:"));
        assert!(!reply.changed);
    }
}
