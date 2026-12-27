//! L2 GPU self-drawn floating overlays (`Popover`, `MenuList`, `Modal`, `ToastBanner`) backed by `gpui-base`.

pub mod menu;
pub mod modal;
pub mod popover;
pub mod toast;

pub use menu::{MenuEntry, MenuItem, MenuList};
pub use modal::{Modal, ModalHandle};
pub use popover::{Popover, PopoverAnchor, PopoverSurfaceStyle};
pub use toast::ToastBanner;
