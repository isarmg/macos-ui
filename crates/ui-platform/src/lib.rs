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

/// GPUI global wrapper storing the active [`PlatformAdapter`].
#[derive(Clone)]
pub struct PlatformContext {
    adapter: Arc<dyn PlatformAdapter>,
}

impl Global for PlatformContext {}

impl PlatformContext {
    pub fn new(adapter: Arc<dyn PlatformAdapter>) -> Self {
        Self { adapter }
    }

    pub fn install_default(cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::new(current_platform()));
        }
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
