//! Linux Wayland native platform backend for x86_64 and ARM64 (`aarch64`).
//!
//! Uses Wayland client-side decorations (`WindowDecorations::Client`) with transparent frameless
//! pure Hardware G⁴ corners, self-drawn leading macOS Traffic Lights, `Ctrl` logical shortcut
//! mapping, and portable Open Sans / Noto Sans CJK SC / Noto Sans Mono typography (upgrading to
//! Apple fonts when supplied in `assets/fonts/`).

use gpui::{App, TitlebarOptions, Window, WindowBackgroundAppearance, px};

use crate::keymap::{LogicalShortcut, format_ctrl_style_display, format_ctrl_style_keystroke};
use crate::menu::{AppMenuModel, MenuHostMode};
use crate::scroll::ScrollProfile;
use crate::traits::{
    MaterialResolution, PlatformAdapter, TitlebarInsets, WindowControlsPlacement, WindowMaterial,
};
use crate::typography::FontStack;

pub struct LinuxBackend;

impl PlatformAdapter for LinuxBackend {
    fn id(&self) -> &'static str {
        "linux"
    }

    fn display_name(&self) -> &'static str {
        #[cfg(target_arch = "aarch64")]
        {
            "Linux ARM64 (Wayland)"
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            "Linux x64 (Wayland)"
        }
    }

    fn titlebar_options(&self, title: Option<&str>) -> TitlebarOptions {
        TitlebarOptions {
            title: title.map(|t| t.to_string().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }
    }

    fn titlebar_insets(&self, is_maximized: bool, _is_fullscreen: bool) -> TitlebarInsets {
        TitlebarInsets {
            height: if is_maximized { px(34.0) } else { px(36.0) },
            leading: px(10.0),
            trailing: px(12.0),
            placement: WindowControlsPlacement::LeadingCustom,
            render_custom_window_controls: true,
        }
    }

    fn preferred_window_background(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Transparent
    }

    fn supports_client_rounded_frame(&self) -> bool {
        true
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

    fn apply_transparent_custom_frame(
        &self,
        window: &mut Window,
        _is_dark: bool,
        _is_active: bool,
    ) -> bool {
        window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        true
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
        std::env::var("GTK_ENABLE_ANIMATIONS")
            .ok()
            .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"))
            || std::env::var("REDUCE_MOTION")
                .ok()
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::LogicalShortcut;

    #[test]
    fn linux_backend_supports_client_rounded_frame_and_ctrl_shortcuts() {
        let linux = LinuxBackend;
        assert_eq!(linux.id(), "linux");
        assert!(linux.supports_client_rounded_frame());
        assert_eq!(
            linux.preferred_window_background(),
            WindowBackgroundAppearance::Transparent
        );
        assert_eq!(linux.menu_host_mode(), MenuHostMode::InWindowTrigger);
        assert_eq!(
            linux.format_display_shortcut(&LogicalShortcut::primary("k")),
            "Ctrl+K"
        );
    }
}
