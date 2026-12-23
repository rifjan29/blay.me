use std::fmt;
use std::str::FromStr;

/// Default active theme on a new database.
pub const DEFAULT_THEME_ID: &str = "dark:glass";

/// Built-in color themes. Surface style is a separate axis; `Mono`, `Soft`,
/// and `Terminal` each ship a signature curated surface (`mono:flat`,
/// `soft:clay`, `terminal:flat`) alongside the nine original combinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeColor {
    Dark,
    Light,
    Neon,
    Mono,
    Soft,
    Terminal,
}

impl ThemeColor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Neon => "neon",
            Self::Mono => "mono",
            Self::Soft => "soft",
            Self::Terminal => "terminal",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "neon" => Some(Self::Neon),
            "mono" => Some(Self::Mono),
            "soft" => Some(Self::Soft),
            "terminal" => Some(Self::Terminal),
            _ => None,
        }
    }
}

impl fmt::Display for ThemeColor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Surface treatment axis (glass, flat, clay).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SurfaceStyle {
    Glass,
    Flat,
    Clay,
}

impl SurfaceStyle {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Glass => "glass",
            Self::Flat => "flat",
            Self::Clay => "clay",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "glass" => Some(Self::Glass),
            "flat" => Some(Self::Flat),
            "clay" => Some(Self::Clay),
            _ => None,
        }
    }
}

impl fmt::Display for SurfaceStyle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid theme id: {0}")]
pub struct ThemeIdError(pub String);

/// Stable identifier in the form `color:surface`, for example `dark:glass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThemeId {
    color: ThemeColor,
    surface: SurfaceStyle,
}

impl ThemeId {
    pub const fn new(color: ThemeColor, surface: SurfaceStyle) -> Self {
        Self { color, surface }
    }

    pub const fn color(self) -> ThemeColor {
        self.color
    }

    pub const fn surface(self) -> SurfaceStyle {
        self.surface
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.color, self.surface)
    }
}

impl FromStr for ThemeId {
    type Err = ThemeIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let Some((color, surface)) = value.split_once(':') else {
            return Err(ThemeIdError(value.to_owned()));
        };
        if surface.contains(':') {
            return Err(ThemeIdError(value.to_owned()));
        }
        let parsed_color =
            ThemeColor::parse(color).ok_or_else(|| ThemeIdError(value.to_owned()))?;
        let parsed_surface =
            SurfaceStyle::parse(surface).ok_or_else(|| ThemeIdError(value.to_owned()))?;
        Ok(Self::new(parsed_color, parsed_surface))
    }
}

/// A theme record stored in SQLite and exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub id: ThemeId,
    pub name: String,
    pub is_builtin: bool,
}

impl Theme {
    pub fn builtin(color: ThemeColor, surface: SurfaceStyle) -> Self {
        let name = match (color, surface) {
            (ThemeColor::Dark, SurfaceStyle::Glass) => "Dark Glass",
            (ThemeColor::Dark, SurfaceStyle::Flat) => "Dark Flat",
            (ThemeColor::Dark, SurfaceStyle::Clay) => "Dark Clay",
            (ThemeColor::Light, SurfaceStyle::Glass) => "Light Glass",
            (ThemeColor::Light, SurfaceStyle::Flat) => "Light Flat",
            (ThemeColor::Light, SurfaceStyle::Clay) => "Light Clay",
            (ThemeColor::Neon, SurfaceStyle::Glass) => "Neon Accent",
            (ThemeColor::Neon, SurfaceStyle::Flat) => "Neon Flat",
            (ThemeColor::Neon, SurfaceStyle::Clay) => "Neon Clay",
            (ThemeColor::Mono, _) => "Mono",
            (ThemeColor::Soft, _) => "Soft",
            (ThemeColor::Terminal, _) => "Terminal",
        };
        Self {
            id: ThemeId::new(color, surface),
            name: name.to_owned(),
            is_builtin: true,
        }
    }

    /// All twelve built-in themes: the nine original color × surface
    /// combinations plus the three curated signature themes (`Mono`, `Soft`,
    /// `Terminal`).
    pub fn builtins() -> [Self; 12] {
        [
            Self::builtin(ThemeColor::Dark, SurfaceStyle::Glass),
            Self::builtin(ThemeColor::Dark, SurfaceStyle::Flat),
            Self::builtin(ThemeColor::Dark, SurfaceStyle::Clay),
            Self::builtin(ThemeColor::Light, SurfaceStyle::Glass),
            Self::builtin(ThemeColor::Light, SurfaceStyle::Flat),
            Self::builtin(ThemeColor::Light, SurfaceStyle::Clay),
            Self::builtin(ThemeColor::Neon, SurfaceStyle::Glass),
            Self::builtin(ThemeColor::Neon, SurfaceStyle::Flat),
            Self::builtin(ThemeColor::Neon, SurfaceStyle::Clay),
            Self::builtin(ThemeColor::Mono, SurfaceStyle::Flat),
            Self::builtin(ThemeColor::Soft, SurfaceStyle::Clay),
            Self::builtin(ThemeColor::Terminal, SurfaceStyle::Flat),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_theme_ids_round_trip() {
        let id: ThemeId = "neon:clay".parse().unwrap();
        assert_eq!(id.color(), ThemeColor::Neon);
        assert_eq!(id.surface(), SurfaceStyle::Clay);
        assert_eq!(id.to_string(), "neon:clay");
    }

    #[test]
    fn rejects_unknown_or_malformed_theme_ids() {
        for invalid in [
            "",
            "dark",
            "dark:",
            ":glass",
            "purple:glass",
            "dark:plastic",
            "dark:glass:extra",
        ] {
            assert!(
                invalid.parse::<ThemeId>().is_err(),
                "{invalid} should be rejected"
            );
        }
    }

    #[test]
    fn builds_the_twelve_builtin_combinations() {
        let themes = Theme::builtins();
        let ids: Vec<String> = themes.iter().map(|theme| theme.id.to_string()).collect();
        assert_eq!(
            ids,
            [
                "dark:glass",
                "dark:flat",
                "dark:clay",
                "light:glass",
                "light:flat",
                "light:clay",
                "neon:glass",
                "neon:flat",
                "neon:clay",
                "mono:flat",
                "soft:clay",
                "terminal:flat",
            ]
        );
        assert_eq!(themes[0].name, "Dark Glass");
        assert_eq!(themes[6].name, "Neon Accent");
        assert_eq!(themes[9].name, "Mono");
        assert_eq!(themes[10].name, "Soft");
        assert_eq!(themes[11].name, "Terminal");
        assert!(themes.iter().all(|theme| theme.is_builtin));
    }
}
