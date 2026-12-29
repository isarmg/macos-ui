//! Declarative application menu tree abstraction.
//!
//! - On macOS (Phase 2), installed directly into the native OS top menu bar via `cx.set_menus`.
//! - On Windows 11 (Phase 1), hosted via a compact menu trigger button inside the custom titlebar.

use gpui::{Action, App, KeyBinding, SharedString};

use crate::keymap::LogicalShortcut;

/// The same command is dispatched by native menus and by platform key bindings.
#[derive(Debug, Clone, PartialEq, Action)]
#[action(no_json)]
pub struct MenuCommand {
    pub id: SharedString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuHostMode {
    /// OS top menu bar (macOS).
    NativeTopBar,
    /// Compact menu button in custom titlebar leading area (Windows 11 / Linux).
    InWindowTrigger,
}

#[derive(Debug, Clone)]
pub enum MenuNode {
    Action {
        id: SharedString,
        label: SharedString,
        shortcut: Option<LogicalShortcut>,
        enabled: bool,
        checked: bool,
    },
    Submenu {
        label: SharedString,
        items: Vec<MenuNode>,
    },
    Separator,
}

impl MenuNode {
    pub fn action(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        shortcut: Option<LogicalShortcut>,
    ) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            shortcut,
            enabled: true,
            checked: false,
        }
    }

    pub fn checked_action(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        shortcut: Option<LogicalShortcut>,
        checked: bool,
    ) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            shortcut,
            enabled: true,
            checked,
        }
    }

    pub fn submenu(label: impl Into<SharedString>, items: Vec<MenuNode>) -> Self {
        Self::Submenu {
            label: label.into(),
            items,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AppMenuModel {
    pub menus: Vec<MenuNode>,
}

impl AppMenuModel {
    /// Register once at startup, before installing native menus.
    pub fn bind_shortcuts(&self, cx: &mut App) {
        let platform = crate::PlatformContext::global(cx);
        let mut bindings = Vec::new();
        fn collect(
            nodes: &[MenuNode],
            platform: &dyn crate::PlatformAdapter,
            cx: &App,
            out: &mut Vec<KeyBinding>,
        ) {
            for node in nodes {
                match node {
                    MenuNode::Submenu { items, .. } => collect(items, platform, cx, out),
                    MenuNode::Action {
                        id,
                        shortcut: Some(shortcut),
                        enabled: true,
                        ..
                    } => {
                        let key = platform.format_gpui_keystroke(shortcut);
                        let action = MenuCommand { id: id.clone() };
                        if let Ok(binding) =
                            KeyBinding::load(&key, Box::new(action), None, false, None, cx)
                        {
                            out.push(binding);
                        }
                    }
                    _ => {}
                }
            }
        }
        collect(&self.menus, platform.as_ref(), cx, &mut bindings);
        cx.bind_keys(bindings);
    }

    pub fn new(menus: Vec<MenuNode>) -> Self {
        Self { menus }
    }
}
