//! Window chrome primitives: `WindowShell`, `Titlebar`, `ToolbarGroup`, `Sidebar`,
//! `FormSection`/`FormRow`, `OverlayScrollbar`, `SplitPane`, `TabBar`, `GroupBox`, and `TrafficLights`.

pub mod form;
pub mod group_box;
pub mod scrollbar;
pub mod sidebar;
pub mod split_pane;
pub mod tab_bar;
pub mod titlebar;
pub mod traffic_lights;
pub mod utility_panel;
pub mod window_shell;

pub use form::{FormAvatar, FormRow, FormSection, FormValidator};
pub use group_box::GroupBox;
pub use scrollbar::{
    OverlayScrollbar, OverlayScrollbarAxis, OverlayScrollbarMode, OverlayScrollbarPlacement,
};
pub use sidebar::{MAX_SIDEBAR_LEVEL, Sidebar, SidebarGroup, SidebarItem, SidebarStyle, SidebarTreeNode};
pub use split_pane::{MultiSplitPane, SplitPane, adjust_pane_ratios};
pub use tab_bar::{TabBar, TabBarItem, reorder_slice};
pub use titlebar::{Titlebar, TitlebarStyle, ToolbarGroup, WindowControlsStyle};
pub use traffic_lights::TrafficLights;
pub use utility_panel::UtilityPanel;
pub use window_shell::{
    MacWindowConfig, MacWindowFrame, WindowShell, drag_spacer, effective_window_outer_radius,
    open_mac_window, outer_window_border_stroke, sync_window_custom_frame,
};
