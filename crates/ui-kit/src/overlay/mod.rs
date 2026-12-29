//! L2 GPU self-drawn floating overlays (`Popover`, `MenuList`, `Modal`, `ToastBanner`, `Tooltip`) backed by `gpui-base`.

pub mod command_palette;
pub mod context_menu;
pub mod layer_stack;
pub mod menu;
pub mod modal;
pub mod popover;
pub mod toast;
pub mod tooltip;

pub use command_palette::{CommandItem, CommandPalette, filter_commands};
pub use context_menu::ContextMenu;
pub use layer_stack::OverlayStack;
pub use menu::{MenuEntry, MenuItem, MenuItemState, MenuList};
pub use modal::{Modal, ModalHandle, SaveDialog};
pub use popover::{Popover, PopoverAnchor, PopoverSurfaceStyle};
pub use toast::{NotificationStack, ToastAction, ToastBanner};
pub use tooltip::Tooltip;
