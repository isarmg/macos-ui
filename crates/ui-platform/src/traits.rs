//! Core platform traits and OS-neutral window/backdrop/titlebar specifications.

use gpui::{App, Pixels, TitlebarOptions, Window, WindowBackgroundAppearance};

use crate::keymap::LogicalShortcut;
use crate::menu::{AppMenuModel, MenuHostMode};
use crate::scroll::ScrollProfile;
use crate::typography::FontStack;

/// Where window management buttons live in the titlebar.
///
/// Components query this value to lay out safe-area padding without `#[cfg(target_os)]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControlsPlacement {
    /// macOS: system-rendered traffic lights on the leading (left) edge.
    LeadingNative,
    /// Self-drawn GPU vector macOS traffic lights on the leading (left) edge
    /// (unified across macOS ARM, Linux Wayland x64/ARM64, and Windows 11 x64/ARM64).
    LeadingCustom,
    /// Windows 11: custom-drawn buttons on the trailing (right) edge bound to
    /// `WindowControlArea::{Min, Max, Close}` for native Snap Layouts hit-testing.
    TrailingCustom,
    /// Headless / generic fallback.
    TrailingNone,
}

/// Safe-area geometry for custom transparent titlebars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TitlebarInsets {
    /// Recommended titlebar height (36–38px desktop compact chrome).
    pub height: Pixels,
    /// Leading safe inset (e.g. ~78px on macOS for traffic lights, 10px on Windows 11).
    pub leading: Pixels,
    /// Trailing safe inset (e.g. 138px on Windows 11 for 3×46px buttons, 12px on macOS).
    pub trailing: Pixels,
    /// Where window controls sit.
    pub placement: WindowControlsPlacement,
    /// Whether `ui-kit::chrome::Titlebar` should render custom Min/Max/Close buttons.
    pub render_custom_window_controls: bool,
}

/// Requested OS-level window backdrop material for the L0 surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowMaterial {
    /// Windows 11 Mica (`DWMSBT_MAINWINDOW`) / macOS UnderWindow Vibrancy.
    MicaOrVibrancy,
    /// Windows 11 Mica Alt (`DWMSBT_TABBEDWINDOW`) / macOS Sidebar Vibrancy.
    MicaAltOrSidebar,
    /// Windows 11 Desktop Acrylic (`DWMSBT_TRANSIENTWINDOW`) / macOS Popover HUD.
    AcrylicOrTransient,
    /// Shared GPU-drawn L0 surface, independent of the desktop compositor.
    #[default]
    Opaque,
}

/// Resolution result after applying a [`WindowMaterial`] to a live window.
///
/// Consumed by `ui-theme` so L0 automatically switches between translucent tint
/// (when real backdrop material is active) and refined opaque fallback (when
/// Windows 11 transparency effects are disabled by user or on non-backdrop platforms).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialResolution {
    pub requested: WindowMaterial,
    pub translucent_active: bool,
    pub gpui_appearance: WindowBackgroundAppearance,
}

/// Unified platform contract implemented per OS inside `ui-platform::backends`.
pub trait PlatformAdapter: Send + Sync + 'static {
    /// Human-readable backend identifier (e.g. `"windows-11"`, `"macos"`, `"fallback"`).
    fn id(&self) -> &'static str;

    /// Display name for diagnostics / Gallery header.
    fn display_name(&self) -> &'static str;

    /// GPUI [`TitlebarOptions`] used when opening a custom-chrome window.
    fn titlebar_options(&self, title: Option<&str>) -> TitlebarOptions;

    /// Computes titlebar safe insets for the current window state.
    fn titlebar_insets(&self, is_maximized: bool, is_fullscreen: bool) -> TitlebarInsets;

    /// Preferred GPUI [`WindowBackgroundAppearance`] when opening top-level windows.
    ///
    /// Windows 11 and Linux CSD use `Transparent` so the app paints its own pure Hardware G⁴
    /// outer silhouette; macOS uses `Opaque` (or `Blurred` via `apply_window_material`) because
    /// `NSWindow` natively owns the macOS continuous corner mask and drop shadow.
    fn preferred_window_background(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Opaque
    }

    /// Whether the application should paint client-side G⁴ rounded window corners & outer hairline.
    /// Returns `true` on Windows 11 (x64/ARM64) and Linux CSD (x64/ARM64), and `false` on macOS
    /// where `NSWindow` natively supplies system corner rounding and shadows.
    fn supports_client_rounded_frame(&self) -> bool {
        false
    }

    /// Applies backdrop material and dark/light window frame styling to `window`.
    fn apply_window_material(
        &self,
        window: &mut Window,
        material: WindowMaterial,
        is_dark: bool,
        is_active: bool,
    ) -> MaterialResolution;

    /// Switches `window` into a fully transparent frameless surface (disabling OS DWM borders,
    /// rounding, and rectangular drop shadows on Windows 11) so the application can GPU-draw its
    /// own Apple G⁴ continuous-corner window silhouette and drop shadows.
    fn apply_transparent_custom_frame(
        &self,
        _window: &mut Window,
        _is_dark: bool,
        _is_active: bool,
    ) -> bool {
        false
    }

    /// Toggles `window` between maximized/fullscreen and restored windowed bounds.
    ///
    /// On Windows, GPUI's `Window::zoom_window()` only issues `SW_MAXIMIZE` and never restores
    /// an already-maximized window; backends override this to toggle cleanly in both directions.
    fn toggle_maximize(&self, window: &mut Window) {
        if window.is_fullscreen() {
            window.toggle_fullscreen();
        } else {
            window.zoom_window();
        }
    }

    /// Formats a logical shortcut for GPUI `KeyBinding` syntax (`"ctrl-k"` vs `"cmd-k"`).
    fn format_gpui_keystroke(&self, shortcut: &LogicalShortcut) -> String;

    /// Formats a logical shortcut for visual UI badges (`"Ctrl+K"` vs `"⌘K"`).
    fn format_display_shortcut(&self, shortcut: &LogicalShortcut) -> String;

    /// Declares whether menus live in the OS top bar or inside the window titlebar.
    fn menu_host_mode(&self) -> MenuHostMode;

    /// Installs declarative menus into the OS where supported (e.g. macOS native top bar).
    fn install_app_menus(&self, model: &AppMenuModel, cx: &mut App);

    /// System UI and monospace font stacks with CJK sans-serif fallbacks.
    fn font_stack(&self) -> FontStack;

    /// OS-idiomatic trackpad and scroll-wheel behavior.
    fn scroll_profile(&self) -> ScrollProfile;

    /// Whether the OS user preference requests reduced motion.
    fn prefers_reduced_motion(&self) -> bool;
}
