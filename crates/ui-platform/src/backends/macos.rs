//! macOS platform backend (Apple Silicon `aarch64-apple-darwin` & universal).
//!
//! Uses the same self-drawn pure Hardware G⁴ (`26pt`) transparent frameless window contour and
//! pixel-exact GPU vector `TrafficLights` as Windows 11 and Linux Wayland (hiding native
//! `NSWindow` standard window buttons and background shadow via AppKit), paired with `Cmd`
//! logical shortcut mapping and native macOS top menu bar registration via `cx.set_menus`.

use gpui::{App, Menu, MenuItem, TitlebarOptions, Window, WindowBackgroundAppearance, px};

use crate::keymap::{LogicalShortcut, format_macos_style_display, format_macos_style_keystroke};
use crate::menu::{AppMenuModel, MenuCommand, MenuHostMode, MenuNode};
use crate::scroll::ScrollProfile;
use crate::traits::{
    MaterialResolution, PlatformAdapter, TitlebarInsets, WindowControlsPlacement, WindowMaterial,
};
use crate::typography::FontStack;

pub struct MacosBackend;

impl PlatformAdapter for MacosBackend {
    fn id(&self) -> &'static str {
        "macos"
    }

    fn display_name(&self) -> &'static str {
        #[cfg(target_arch = "aarch64")]
        {
            "macOS Apple Silicon (Self-Drawn G⁴)"
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            "macOS (Self-Drawn G⁴)"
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

    fn apply_transparent_custom_frame(
        &self,
        window: &mut Window,
        _is_dark: bool,
        _is_active: bool,
    ) -> bool {
        window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        #[cfg(target_os = "macos")]
        {
            configure_macos_frameless_window(window)
        }
        #[cfg(not(target_os = "macos"))]
        {
            true
        }
    }

    fn apply_window_material(
        &self,
        window: &mut Window,
        material: WindowMaterial,
        _is_dark: bool,
        _is_active: bool,
    ) -> MaterialResolution {
        let gpui_appearance = match material {
            WindowMaterial::Opaque => WindowBackgroundAppearance::Opaque,
            WindowMaterial::MicaOrVibrancy
            | WindowMaterial::MicaAltOrSidebar
            | WindowMaterial::AcrylicOrTransient => WindowBackgroundAppearance::Blurred,
        };
        window.set_background_appearance(gpui_appearance);

        MaterialResolution {
            requested: material,
            translucent_active: material != WindowMaterial::Opaque,
            gpui_appearance,
        }
    }

    fn format_gpui_keystroke(&self, shortcut: &LogicalShortcut) -> String {
        format_macos_style_keystroke(shortcut)
    }

    fn format_display_shortcut(&self, shortcut: &LogicalShortcut) -> String {
        format_macos_style_display(shortcut)
    }

    fn menu_host_mode(&self) -> MenuHostMode {
        MenuHostMode::NativeTopBar
    }

    fn install_app_menus(&self, model: &AppMenuModel, cx: &mut App) {
        let menus: Vec<Menu> = model
            .menus
            .iter()
            .filter_map(|node| match node {
                MenuNode::Submenu { label, items } => {
                    Some(Menu::new(label.clone()).items(convert_menu_items(items)))
                }
                _ => None,
            })
            .collect();
        cx.set_menus(menus);
    }

    fn font_stack(&self) -> FontStack {
        FontStack::portable_unified()
    }

    fn scroll_profile(&self) -> ScrollProfile {
        ScrollProfile {
            wheel_lines_per_notch: 3.0,
            wheel_line_height_px: 20.0,
            smooth_trackpad_pixel_delta: true,
            rubber_band_overscroll: true,
        }
    }

    fn prefers_reduced_motion(&self) -> bool {
        false
    }
}

/// Configures the underlying AppKit `NSWindow` for self-drawn Hardware G⁴ frameless rendering:
/// hides native traffic lights (`Close`/`Miniaturize`/`Zoom`) and native opaque backing/shadow
/// so our GPU vector G⁴ silhouette and `TrafficLights` render cleanly with zero overlap.
#[cfg(target_os = "macos")]
fn configure_macos_frameless_window(window: &Window) -> bool {
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return false;
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return false;
    };
    let ns_view = appkit.ns_view.as_ptr().cast::<AnyObject>();
    if ns_view.is_null() {
        return false;
    }
    unsafe {
        let ns_window: *mut AnyObject = msg_send![ns_view, window];
        if ns_window.is_null() {
            return false;
        }
        // Hide native Close (0), Miniaturize (1), and Zoom (2) standard window buttons.
        for button_kind in 0usize..=2usize {
            let btn: *mut AnyObject = msg_send![ns_window, standardWindowButton: button_kind];
            if !btn.is_null() {
                let _: () = msg_send![btn, setHidden: Bool::YES];
            }
        }
        let clear_color: *mut AnyObject = msg_send![class!(NSColor), clearColor];
        let _: () = msg_send![ns_window, setOpaque: Bool::NO];
        let _: () = msg_send![ns_window, setBackgroundColor: clear_color];
        let _: () = msg_send![ns_window, setHasShadow: Bool::NO];
        let _: () = msg_send![ns_window, setTitlebarAppearsTransparent: Bool::YES];
        true
    }
}

fn convert_menu_items(nodes: &[MenuNode]) -> Vec<MenuItem> {
    nodes
        .iter()
        .map(|node| match node {
            MenuNode::Separator => MenuItem::separator(),
            MenuNode::Submenu { label, items } => {
                MenuItem::submenu(Menu::new(label.clone()).items(convert_menu_items(items)))
            }
            MenuNode::Action { id, label, enabled, checked, .. } => {
                MenuItem::action(label.clone(), MenuCommand { id: id.clone() })
                    .disabled(!enabled)
                    .checked(*checked)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_menu_preserves_command_and_state() {
        let item = MenuNode::Action {
            id: "toggle-sidebar".into(),
            label: "Sidebar".into(),
            shortcut: None,
            enabled: false,
            checked: true,
        };
        let items = convert_menu_items(&[item]);
        let MenuItem::Action { action, disabled, checked, .. } = &items[0] else {
            panic!("expected an actionable menu item");
        };
        let command = action.as_any().downcast_ref::<MenuCommand>().unwrap();
        assert_eq!(command.id.as_ref(), "toggle-sidebar");
        assert!(*disabled && *checked);
    }
}
