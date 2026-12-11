//! User preferences, stored as `key=value` lines in
//! `$XDG_CONFIG_HOME/linux-app-launcher/settings.conf` (default `~/.config/…`).

use crate::i18n::Lang;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    fn code(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    fn from_code(code: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.code() == code.trim())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: Theme,
}

fn path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::desktop::home().join(".config"));
    base.join("linux-app-launcher/settings.conf")
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("lang", v)) => s.lang = Lang::from_code(v).unwrap_or(s.lang),
                Some(("theme", v)) => s.theme = Theme::from_code(v).unwrap_or(s.theme),
                _ => {}
            }
        }
        s
    }

    pub fn load() -> Settings {
        std::fs::read_to_string(path())
            .map(|t| Settings::parse(&t))
            .unwrap_or_default()
    }

    /// Best effort: failing to save preferences must never break the app.
    pub fn save(&self) {
        let p = path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(
            p,
            format!("lang={}\ntheme={}\n", self.lang.code(), self.theme.code()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_vietnamese_and_system_theme() {
        let s = Settings::parse("");
        assert_eq!(s.lang, Lang::Vi);
        assert_eq!(s.theme, Theme::System);
    }

    #[test]
    fn parses_values_and_ignores_junk() {
        let s = Settings::parse("lang=en\ntheme=dark\nfoo=bar\nlang=xx\n");
        assert_eq!(s.lang, Lang::En);
        assert_eq!(s.theme, Theme::Dark);
    }
}
