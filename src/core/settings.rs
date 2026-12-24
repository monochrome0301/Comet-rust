//! Typed module settings: validated values kept as `key=value` text.

use std::collections::BTreeMap;

/// Longest setting key, in bytes (same rule as Horizon's `SettingSpec`).
pub const KEY_MAX: usize = 64;

/// One setting's validated value, with the bounds it was declared with.
#[derive(Clone, Debug, PartialEq)]
pub enum Setting {
    Toggle(bool),
    Range {
        value: f64,
        min: f64,
        max: f64,
        step: f64,
    },
    Choice {
        index: usize,
        options: Vec<String>,
    },
    Color(u32),
}

/// Why a setting was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingError {
    InvalidKey(String),
    Duplicate(String),
    EmptyLabel,
    InvalidChoice,
    EmptyRange,
    InvalidStep,
    DefaultOutOfRange,
    ColorAlpha,
}

impl Setting {
    pub fn toggle(default: bool) -> Self {
        Self::Toggle(default)
    }

    pub fn range(min: f64, max: f64, step: f64, default: f64) -> Self {
        Self::Range {
            value: default,
            min,
            max,
            step,
        }
    }

    pub fn choice(options: &[&str], default: usize) -> Self {
        Self::Choice {
            index: default,
            options: options.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    pub fn color(default: u32) -> Self {
        Self::Color(default)
    }

    /// Whether the bounds and the starting value are coherent.
    pub fn check(&self) -> Result<(), SettingError> {
        match self {
            Self::Toggle(_) => Ok(()),
            Self::Range {
                value,
                min,
                max,
                step,
            } => {
                if !(min.is_finite() && max.is_finite() && min < max) {
                    Err(SettingError::EmptyRange)
                } else if !(step.is_finite() && *step > 0.0 && *step <= max - min) {
                    Err(SettingError::InvalidStep)
                } else if !(*min..=*max).contains(value) {
                    Err(SettingError::DefaultOutOfRange)
                } else {
                    Ok(())
                }
            }
            Self::Choice { index, options } => {
                if options.is_empty() || options.iter().any(String::is_empty) {
                    Err(SettingError::EmptyLabel)
                } else if *index >= options.len() {
                    Err(SettingError::InvalidChoice)
                } else {
                    Ok(())
                }
            }
            Self::Color(value) if *value > 0xFF_FFFF => Err(SettingError::ColorAlpha),
            Self::Color(_) => Ok(()),
        }
    }

    /// The value as stored text.
    pub fn value_text(&self) -> String {
        match self {
            Self::Toggle(value) => value.to_string(),
            Self::Range { value, .. } => value.to_string(),
            Self::Choice { index, .. } => index.to_string(),
            Self::Color(value) => format!("#{value:06x}"),
        }
    }

    /// The same setting with `text` applied, or `None` when it does not fit this kind.
    pub fn with_text(&self, text: &str) -> Option<Self> {
        let text = text.trim();
        let next = match self {
            Self::Toggle(_) => Self::Toggle(parse_bool(text)?),
            Self::Range {
                min, max, step, ..
            } => {
                let value: f64 = text.parse().ok()?;
                if !value.is_finite() || !(*min..=*max).contains(&value) {
                    return None;
                }
                Self::Range {
                    value,
                    min: *min,
                    max: *max,
                    step: *step,
                }
            }
            Self::Choice { options, .. } => {
                let index: usize = text.parse().ok()?;
                if index >= options.len() {
                    return None;
                }
                Self::Choice {
                    index,
                    options: options.clone(),
                }
            }
            Self::Color(_) => {
                let hex = text.strip_prefix('#')?;
                if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                Self::Color(u32::from_str_radix(hex, 16).ok()?)
            }
        };
        Some(next)
    }

    pub fn set_toggle(&mut self, value: bool) -> bool {
        match self {
            Self::Toggle(current) => {
                *current = value;
                true
            }
            _ => false,
        }
    }

    pub fn set_number(&mut self, value: f64) -> bool {
        match self {
            Self::Range {
                value: current,
                min,
                max,
                ..
            } if value.is_finite() && (*min..=*max).contains(&value) => {
                *current = value;
                true
            }
            _ => false,
        }
    }

    pub fn set_choice(&mut self, index: usize) -> bool {
        match self {
            Self::Choice { index: current, options } if index < options.len() => {
                *current = index;
                true
            }
            _ => false,
        }
    }

    pub fn set_color(&mut self, value: u32) -> bool {
        match self {
            Self::Color(current) if value <= 0xFF_FFFF => {
                *current = value;
                true
            }
            _ => false,
        }
    }
}

/// The typed settings of one module, in key order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    values: BTreeMap<String, Setting>,
}

impl Settings {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a setting; the key must be lowercase `a-z0-9_-.` and unused.
    pub fn define(&mut self, key: &str, setting: Setting) -> Result<(), SettingError> {
        if !valid_key(key) {
            return Err(SettingError::InvalidKey(key.to_owned()));
        }
        if self.values.contains_key(key) {
            return Err(SettingError::Duplicate(key.to_owned()));
        }
        setting.check()?;
        self.values.insert(key.to_owned(), setting);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&Setting> {
        self.values.get(key)
    }

    pub fn toggle(&self, key: &str) -> Option<bool> {
        match self.values.get(key) {
            Some(Setting::Toggle(value)) => Some(*value),
            _ => None,
        }
    }

    pub fn number(&self, key: &str) -> Option<f64> {
        match self.values.get(key) {
            Some(Setting::Range { value, .. }) => Some(*value),
            _ => None,
        }
    }

    pub fn choice(&self, key: &str) -> Option<usize> {
        match self.values.get(key) {
            Some(Setting::Choice { index, .. }) => Some(*index),
            _ => None,
        }
    }

    pub fn color(&self, key: &str) -> Option<u32> {
        match self.values.get(key) {
            Some(Setting::Color(value)) => Some(*value),
            _ => None,
        }
    }

    pub fn set_toggle(&mut self, key: &str, value: bool) -> bool {
        self.values
            .get_mut(key)
            .is_some_and(|setting| setting.set_toggle(value))
    }

    pub fn set_number(&mut self, key: &str, value: f64) -> bool {
        self.values
            .get_mut(key)
            .is_some_and(|setting| setting.set_number(value))
    }

    pub fn set_choice(&mut self, key: &str, index: usize) -> bool {
        self.values
            .get_mut(key)
            .is_some_and(|setting| setting.set_choice(index))
    }

    pub fn set_color(&mut self, key: &str, value: u32) -> bool {
        self.values
            .get_mut(key)
            .is_some_and(|setting| setting.set_color(value))
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Every setting in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Setting)> {
        self.values.iter().map(|(key, setting)| (key.as_str(), setting))
    }

    /// Every setting as `key=value` lines, in key order.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        for (key, setting) in &self.values {
            out.push_str(key);
            out.push('=');
            out.push_str(&setting.value_text());
            out.push('\n');
        }
        out
    }

    /// Applies one `key=value` entry; true when the key exists and the value fits it.
    pub fn apply_entry(&mut self, key: &str, value: &str) -> bool {
        let Some(next) = self.values.get(key).and_then(|s| s.with_text(value)) else {
            return false;
        };
        self.values.insert(key.to_owned(), next);
        true
    }

    /// Applies every valid `key=value` line, ignoring the rest; returns how many applied.
    pub fn apply_text(&mut self, text: &str) -> usize {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .filter(|(key, value)| self.apply_entry(key.trim(), value))
            .count()
    }
}

/// Whether `key` follows Horizon's setting key rule: lowercase `a-z0-9_-.`, no empty segment.
pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= KEY_MAX
        && key.split('.').all(|segment| !segment.is_empty())
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-.".contains(&b))
}

pub(crate) fn parse_bool(text: &str) -> Option<bool> {
    match text.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Settings {
        let mut settings = Settings::new();
        settings.define("shown", Setting::toggle(true)).unwrap();
        settings
            .define("scale", Setting::range(0.5, 3.0, 0.5, 1.0))
            .unwrap();
        settings
            .define("corner", Setting::choice(&["top_left", "bottom_right"], 0))
            .unwrap();
        settings.define("ink", Setting::color(0xFFFFFF)).unwrap();
        settings
    }

    #[test]
    fn refuses_bad_definitions() {
        let mut settings = Settings::new();
        assert_eq!(
            settings.define("Bad Key", Setting::toggle(false)),
            Err(SettingError::InvalidKey("Bad Key".to_owned()))
        );
        assert_eq!(
            settings.define("a..b", Setting::toggle(false)),
            Err(SettingError::InvalidKey("a..b".to_owned()))
        );
        assert_eq!(
            settings.define("x", Setting::range(1.0, 1.0, 0.5, 1.0)),
            Err(SettingError::EmptyRange)
        );
        assert_eq!(
            settings.define("x", Setting::range(0.0, 2.0, 0.0, 1.0)),
            Err(SettingError::InvalidStep)
        );
        assert_eq!(
            settings.define("x", Setting::range(0.0, 2.0, 0.5, 3.0)),
            Err(SettingError::DefaultOutOfRange)
        );
        assert_eq!(
            settings.define("x", Setting::choice(&[], 0)),
            Err(SettingError::EmptyLabel)
        );
        assert_eq!(
            settings.define("x", Setting::choice(&["a"], 1)),
            Err(SettingError::InvalidChoice)
        );
        assert_eq!(
            settings.define("x", Setting::color(0x1_000000)),
            Err(SettingError::ColorAlpha)
        );
        settings.define("x", Setting::toggle(false)).unwrap();
        assert_eq!(
            settings.define("x", Setting::toggle(true)),
            Err(SettingError::Duplicate("x".to_owned()))
        );
    }

    #[test]
    fn typed_reads_and_validated_writes() {
        let mut settings = sample();
        assert_eq!(settings.toggle("shown"), Some(true));
        assert_eq!(settings.number("scale"), Some(1.0));
        assert_eq!(settings.choice("corner"), Some(0));
        assert_eq!(settings.color("ink"), Some(0xFFFFFF));
        // Wrong kind reads as none.
        assert_eq!(settings.toggle("scale"), None);
        assert_eq!(settings.number("shown"), None);

        assert!(settings.set_toggle("shown", false));
        assert!(settings.set_number("scale", 2.5));
        assert!(settings.set_choice("corner", 1));
        assert!(settings.set_color("ink", 0x00FF00));
        assert_eq!(settings.toggle("shown"), Some(false));
        assert_eq!(settings.number("scale"), Some(2.5));
        assert_eq!(settings.choice("corner"), Some(1));
        assert_eq!(settings.color("ink"), Some(0x00FF00));

        // Out-of-bounds or wrong-kind writes are rejected and leave the value alone.
        assert!(!settings.set_number("scale", 9.0));
        assert!(!settings.set_number("scale", f64::NAN));
        assert!(!settings.set_choice("corner", 2));
        assert!(!settings.set_color("ink", 0x1_000000));
        assert!(!settings.set_toggle("missing", true));
        assert_eq!(settings.number("scale"), Some(2.5));
    }

    #[test]
    fn encode_apply_round_trip() {
        let mut settings = sample();
        settings.set_toggle("shown", false);
        settings.set_number("scale", 2.0);
        settings.set_choice("corner", 1);
        settings.set_color("ink", 0x123ABC);
        let text = settings.encode();
        assert_eq!(
            text,
            "corner=1\nink=#123abc\nscale=2\nshown=false\n"
        );

        let mut restored = sample();
        assert_eq!(restored.apply_text(&text), 4);
        assert_eq!(restored, settings);
    }

    #[test]
    fn apply_text_skips_bad_lines() {
        let mut settings = sample();
        let applied = settings.apply_text(
            "# comment\n\nshown=maybe\nscale=9\ncorner=5\nink=12ab\nunknown=1\nscale=2.5\nnonsense\n",
        );
        assert_eq!(applied, 1);
        assert_eq!(settings.number("scale"), Some(2.5));
        assert_eq!(settings.toggle("shown"), Some(true));
        assert_eq!(settings.color("ink"), Some(0xFFFFFF));
    }
}
