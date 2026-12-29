//! Serializable-friendly user preference models without UI framework coupling.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppearancePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackdropPreference {
    /// Windows 11 Mica / macOS UnderWindow Vibrancy
    Mica,
    /// Windows 11 Mica Alt / macOS Sidebar Vibrancy
    MicaAlt,
    /// Windows 11 Desktop Acrylic / macOS Transient HUD
    Acrylic,
    /// Cross-platform self-drawn L0 surface, no system wallpaper tint
    #[default]
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DensityPreference {
    /// 22–24px dense desktop controls (macOS HIG default)
    #[default]
    Compact,
    /// 24–28px comfortable desktop controls
    Regular,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPreferences {
    pub appearance: AppearancePreference,
    pub backdrop: BackdropPreference,
    pub density: DensityPreference,
    pub sidebar_visible: bool,
    pub simulate_inactive: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self::desktop_default()
    }
}

impl UserPreferences {
    pub fn desktop_default() -> Self {
        Self {
            appearance: AppearancePreference::System,
            backdrop: BackdropPreference::Opaque,
            density: DensityPreference::Compact,
            sidebar_visible: true,
            simulate_inactive: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_backdrop_is_platform_independent() {
        assert_eq!(BackdropPreference::default(), BackdropPreference::Opaque);
        assert_eq!(UserPreferences::desktop_default().backdrop, BackdropPreference::Opaque);
    }
}
