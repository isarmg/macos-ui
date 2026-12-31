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
    FormAvatar, FormRow, FormSection, FormValidator, GroupBox, MAX_SIDEBAR_LEVEL, MacWindowConfig,
    MacWindowFrame, MultiSplitPane, OverlayScrollbar, OverlayScrollbarAxis, OverlayScrollbarMode,
    OverlayScrollbarPlacement, Sidebar, SidebarGroup, SidebarItem, SidebarStyle, SidebarTreeNode,
    SplitPane, TabBar, TabBarItem, Titlebar, TitlebarStyle, ToolbarGroup, TrafficLights,
    UtilityPanel, WindowControlsStyle, WindowShell, adjust_pane_ratios, drag_spacer,
    effective_window_outer_radius, open_mac_window, outer_window_border_stroke, reorder_slice,
    sync_window_custom_frame,
};
pub use collection::{
    Breadcrumb, BreadcrumbItem, ListItem, Pagination, PathBar, TableCellRenderer, TableColumn,
    TableRow, TableView, TreeNode, TreeView, VirtualList, VirtualListScrollHandle,
    VisibleTreeRow, apply_multi_select, flatten_visible_tree, pagination_slots,
};
pub use controls::{
    Accordion, AccordionItem, AppIcon, AppIconStyle, ArrowButton, ArrowDirection, Badge,
    BadgeVariant, Banner, BannerVariant, Button, ButtonVariant, Calendar, CalendarDate,
    CalendarDateRange, CapacityBar, Checkbox, CheckboxState, CircularProgress, CircularSlider,
    CodeBlock, ColorWell, ColorWheel, ComboBox, ControlSize, DatePicker, DateRangePicker,
    Disclosure, DisclosureButton, DisclosureTriangle, EmptyState, FinderTagColor, Icon, IconName,
    IconRenderingMode, IconWeight, ImageWell, MarkdownBlock, MarkdownView, MultiSelect,
    MultiSelectOption, NumberField, PopUpButton, PopUpOption, ProgressBar, PullDownButton, Radio,
    RatingControl, SecureField, SegmentItem, SegmentedControl, Separator, SeparatorOrientation,
    Skeleton, Slider, Spinner, SplitButton, Stepper, StorageBar, StorageSegment, SvgIcon, Switch,
    TagDot, TextArea, TextField, TextareaState, TimeOfDay, TimePicker, TokenField, TokenKind,
    format_hex_rgb, format_number, parse_markdown_blocks, parse_number, step_number,
    tokenize_code_line,
};
pub use overlay::{
    CommandItem, CommandPalette, ContextMenu, MenuEntry, MenuItem, MenuItemState, MenuList, Modal,
    ModalHandle, NotificationStack, OverlayStack, Popover, PopoverAnchor, PopoverSurfaceStyle,
    SaveDialog, ToastAction, ToastBanner, Tooltip, filter_commands,
};
pub use surface::ScrollEdgeStyle;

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
    let embedded_count = ui_platform::register_embedded_fonts(embedded_fonts, cx);
    let disk_apple_count = ui_platform::register_apple_fonts(cx);
    if embedded_count > 0 || disk_apple_count > 0 {
        PlatformContext::use_apple_font_stack(cx);
    }
    gpui_base::init(cx);
    ThemeState::init(cx);
    OverlayStack::init(cx);
}
