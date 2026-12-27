//! Fallback backend for Linux / Web / headless verification.
//!
//! Ensures the entire workspace compiles, tests, and runs cleanly on non-Windows/macOS hosts
//! while maintaining opaque L0 semantics and zero `#[cfg(target_os)]` leakage into `ui-kit`.

use gpui::{App, TitlebarOptions, Window, WindowBackgroundAppearance, px};

use crate::keymap::{LogicalShortcut, format_ctrl_style_display, format_ctrl_style_keystroke};
use crate::menu::{AppMenuModel, MenuHostMode};
use crate::scroll::ScrollProfile;
use crate::traits::{
    MaterialResolution, PlatformAdapter, TitlebarInsets, WindowControlsPlacement, WindowMaterial,
};
use crate::typography::FontStack;

pub struct FallbackBackend;

impl PlatformAdapter for FallbackBackend {
    fn id(&self) -> &'static str {
        "fallback"
    }

    fn display_name(&self) -> &'static str {
        "Fallback (Linux / Portable)"
    }

    fn titlebar_options(&self, title: Option<&str>) -> TitlebarOptions {
        TitlebarOptions {
            title: title.map(|t| t.to_string().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }
    }

    fn titlebar_insets(&self, _is_maximized: bool, _is_fullscreen: bool) -> TitlebarInsets {
        TitlebarInsets {
            height: px(36.0),
            leading: px(10.0),
            trailing: px(138.0),
            placement: WindowControlsPlacement::TrailingCustom,
            render_custom_window_controls: true,
        }
    }

    fn apply_window_material(
        &self,
        window: &mut Window,
        material: WindowMaterial,
        _is_dark: bool,
        _is_active: bool,
    ) -> MaterialResolution {
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        MaterialResolution {
            requested: material,
            translucent_active: false,
            gpui_appearance: WindowBackgroundAppearance::Opaque,
        }
    }

    fn format_gpui_keystroke(&self, shortcut: &LogicalShortcut) -> String {
        format_ctrl_style_keystroke(shortcut)
    }

    fn format_display_shortcut(&self, shortcut: &LogicalShortcut) -> String {
        format_ctrl_style_display(shortcut)
    }

    fn menu_host_mode(&self) -> MenuHostMode {
        MenuHostMode::InWindowTrigger
    }

    fn install_app_menus(&self, _model: &AppMenuModel, _cx: &mut App) {}

    fn font_stack(&self) -> FontStack {
        FontStack::portable_unified()
    }

    fn scroll_profile(&self) -> ScrollProfile {
        ScrollProfile {
            wheel_lines_per_notch: 3.0,
            wheel_line_height_px: 20.0,
            smooth_trackpad_pixel_delta: true,
            rubber_band_overscroll: false,
        }
    }

    fn prefers_reduced_motion(&self) -> bool {
        false
    }
}
