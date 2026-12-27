//! Apple macOS 27 Refined Liquid Glass desktop component library (`ui-kit`).
//!
//! Built on `gpui` + `gpui-base` (reusing its mature IME, focus management,
//! anchored popover positioning, dialog focus trap, and AccessKit semantics),
//! consuming only `ui-theme` semantic tokens and `ui-platform` OS-neutral traits.
//!
//! Invariant: **zero `#[cfg(target_os)]` branches anywhere in this crate.**

pub mod chrome;
pub mod collection;
pub mod controls;
pub mod focus;
pub mod overlay;
pub mod surface;

use std::borrow::Cow;

use gpui::App;
use ui_platform::PlatformContext;
use ui_theme::ThemeState;
pub use ui_theme::{ControlHeight, InvalidControlHeight};

pub use chrome::{
    Sidebar, SidebarGroup, SidebarItem, SidebarStyle, SplitPane, TabBar, TabBarItem, Titlebar,
    TrafficLights, WindowControlsStyle, WindowShell,
};
pub use collection::{ListItem, PathBar, TableColumn, TableRow, TableView};
pub use controls::{
    Badge, BadgeVariant, Button, ButtonVariant, CapacityBar, Checkbox, CheckboxState, ColorWell,
    ComboBox, Disclosure, FinderTagColor, PopUpButton, PopUpOption, ProgressBar, Radio,
    RatingControl, SegmentItem, SegmentedControl, Separator, SeparatorOrientation, Slider, Spinner,
    Stepper, StorageBar, StorageSegment, Switch, TagDot, TextField, TokenField,
};
pub use overlay::{
    MenuEntry, MenuItem, MenuList, Modal, ModalHandle, Popover, PopoverAnchor, ToastBanner,
};

/// Initializes `ui-platform`, registers portable fonts and optional application fonts,
/// and initializes `gpui-base` and `ui-theme` global infrastructure.
///
/// Must be called once inside `Application::run` before opening windows.
pub fn init(cx: &mut App) {
    init_with_fonts(cx, Vec::new());
}

/// Same as [`init`], while additionally registering embedded Apple font bytes
/// (e.g. `include_bytes!`) into GPUI's `TextSystem` for single-binary distribution.
pub fn init_with_fonts(cx: &mut App, embedded_fonts: Vec<Cow<'static, [u8]>>) {
    PlatformContext::install_default(cx);
    ui_platform::register_portable_fonts(cx);
    ui_platform::register_embedded_fonts(embedded_fonts, cx);
    ui_platform::register_apple_fonts(cx);
    gpui_base::init(cx);
    ThemeState::init(cx);
}
