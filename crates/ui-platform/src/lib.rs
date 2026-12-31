//! Isolated platform abstraction layer (`ui-platform`).
//!
//! This is the **only** crate in the workspace permitted to contain `#[cfg(target_os = ...)]`.
//! `ui-theme` and `ui-kit` consume only the OS-neutral traits and value types exposed here.
//!
//! Target strategy:
//! - Phase 1: Windows 11 (22H2+ DWM Mica / Mica Alt / Acrylic, Snap Layouts, DPI, CJK fonts)
//! - Phase 2: macOS (Vibrancy, leading traffic lights, native top MenuBar)
//! - Future: Linux / Web via `FallbackBackend`

mod backends;
pub mod keymap;
pub mod menu;
pub mod scroll;
pub mod traits;
pub mod typography;

use std::sync::Arc;

use gpui::{App, Global};

pub use keymap::{LogicalModifier, LogicalShortcut};
pub use menu::{AppMenuModel, MenuCommand, MenuHostMode, MenuNode};
pub use scroll::ScrollProfile;
pub use traits::{
    MaterialResolution, PlatformAdapter, TitlebarInsets, WindowControlsPlacement, WindowMaterial,
};
pub use typography::{
    FontStack, portable_regular_glyph_ink, load_apple_fonts_from_dir, register_apple_fonts, register_embedded_fonts, register_portable_fonts,
};

/// Returns the active platform adapter for the current compilation target.
pub fn current_platform() -> Arc<dyn PlatformAdapter> {
    backends::current_backend()
}

/// Adapter wrapper that preserves all OS-native behavior while overriding [`FontStack`]
/// (e.g. switching to [`FontStack::apple_unified`] once embedded Apple fonts are loaded).
struct FontStackOverrideAdapter {
    inner: Arc<dyn PlatformAdapter>,
    font_stack: FontStack,
}

impl PlatformAdapter for FontStackOverrideAdapter {
    fn id(&self) -> &'static str {
        self.inner.id()
    }
    fn display_name(&self) -> &'static str {
        self.inner.display_name()
    }
    fn titlebar_options(&self, title: Option<&str>) -> gpui::TitlebarOptions {
        self.inner.titlebar_options(title)
    }
    fn titlebar_insets(&self, is_maximized: bool, is_fullscreen: bool) -> TitlebarInsets {
        self.inner.titlebar_insets(is_maximized, is_fullscreen)
    }
    fn preferred_window_background(&self) -> gpui::WindowBackgroundAppearance {
        self.inner.preferred_window_background()
    }
    fn supports_client_rounded_frame(&self) -> bool {
        self.inner.supports_client_rounded_frame()
    }
    fn apply_window_material(
        &self,
        window: &mut gpui::Window,
        material: WindowMaterial,
        is_dark: bool,
        is_active: bool,
    ) -> MaterialResolution {
        self.inner
            .apply_window_material(window, material, is_dark, is_active)
    }
    fn apply_transparent_custom_frame(
        &self,
        window: &mut gpui::Window,
        is_dark: bool,
        is_active: bool,
    ) -> bool {
        self.inner
            .apply_transparent_custom_frame(window, is_dark, is_active)
    }
    fn toggle_maximize(&self, window: &mut gpui::Window) {
        self.inner.toggle_maximize(window)
    }
    fn format_gpui_keystroke(&self, shortcut: &LogicalShortcut) -> String {
        self.inner.format_gpui_keystroke(shortcut)
    }
    fn format_display_shortcut(&self, shortcut: &LogicalShortcut) -> String {
        self.inner.format_display_shortcut(shortcut)
    }
    fn menu_host_mode(&self) -> MenuHostMode {
        self.inner.menu_host_mode()
    }
    fn install_app_menus(&self, model: &AppMenuModel, cx: &mut App) {
        self.inner.install_app_menus(model, cx)
    }
    fn font_stack(&self) -> FontStack {
        self.font_stack.clone()
    }
    fn scroll_profile(&self) -> ScrollProfile {
        self.inner.scroll_profile()
    }
    fn prefers_reduced_motion(&self) -> bool {
        self.inner.prefers_reduced_motion()
    }
}

/// GPUI global wrapper storing the active [`PlatformAdapter`].
#[derive(Clone)]
pub struct PlatformContext {
    base_adapter: Arc<dyn PlatformAdapter>,
    adapter: Arc<dyn PlatformAdapter>,
}

impl Global for PlatformContext {}

impl PlatformContext {
    pub fn new(adapter: Arc<dyn PlatformAdapter>) -> Self {
        Self {
            base_adapter: adapter.clone(),
            adapter,
        }
    }

    pub fn install_default(cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::new(current_platform()));
        }
    }

    /// Switches the global [`PlatformContext`] font stack to [`FontStack::apple_unified`]
    /// (`SF Pro Text` / `SF Pro Display` / `PingFang SC` / `SF Mono`) after Apple fonts have
    /// been registered via embedded bytes or local disk discovery.
    /// Repeated calls remain idempotent and never nest wrappers.
    pub fn use_apple_font_stack(cx: &mut App) {
        let base = cx
            .try_global::<Self>()
            .map(|ctx| ctx.base_adapter.clone())
            .unwrap_or_else(current_platform);
        let wrapped: Arc<dyn PlatformAdapter> = Arc::new(FontStackOverrideAdapter {
            inner: base.clone(),
            font_stack: FontStack::apple_unified(),
        });
        cx.set_global(Self {
            base_adapter: base,
            adapter: wrapped,
        });
    }

    pub fn global(cx: &App) -> Arc<dyn PlatformAdapter> {
        cx.try_global::<Self>()
            .map(|ctx| ctx.adapter.clone())
            .unwrap_or_else(current_platform)
    }

    pub fn adapter(&self) -> &dyn PlatformAdapter {
        self.adapter.as_ref()
    }
}
