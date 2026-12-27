//! Window chrome primitives: `WindowShell`, `Titlebar`, `Sidebar`, `SplitPane`, `TabBar`, and `TrafficLights`.

pub mod sidebar;
pub mod split_pane;
pub mod tab_bar;
pub mod titlebar;
pub mod traffic_lights;
pub mod window_shell;

pub use sidebar::{Sidebar, SidebarGroup, SidebarItem, SidebarStyle};
pub use split_pane::SplitPane;
pub use tab_bar::{TabBar, TabBarItem};
pub use titlebar::{Titlebar, WindowControlsStyle};
pub use traffic_lights::TrafficLights;
pub use window_shell::WindowShell;
