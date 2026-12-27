//! macOS platform backend (Phase 2 ready).
//!
//! Provides leading traffic-light safe insets, `Cmd` logical modifier mapping,
//! native top menu bar registration via `cx.set_menus`, Vibrancy backdrop mapping,
//! and SF Pro + PingFang SC font fallback stack.

use gpui::{App, Menu, MenuItem, TitlebarOptions, Window, WindowBackgroundAppearance, point, px};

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
        "macOS (Vibrancy + Native Chrome)"
    }

    fn titlebar_options(&self, title: Option<&str>) -> TitlebarOptions {
        TitlebarOptions {
            title: title.map(|t| t.to_string().into()),
            appears_transparent: true,
            // Visually centered inside a 36px unified macOS toolbar/titlebar.
            traffic_light_position: Some(point(px(12.0), px(11.0))),
        }
    }

    fn titlebar_insets(&self, _is_maximized: bool, is_fullscreen: bool) -> TitlebarInsets {
        TitlebarInsets {
            height: px(36.0),
            // In macOS native fullscreen, traffic lights auto-hide into the top menu bar.
            leading: if is_fullscreen { px(12.0) } else { px(78.0) },
            trailing: px(12.0),
            placement: WindowControlsPlacement::LeadingNative,
            render_custom_window_controls: false,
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
