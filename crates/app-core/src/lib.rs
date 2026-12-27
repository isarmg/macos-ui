//! Pure business-logic kernel layer (`app-core`).
//!
//! Strictly decoupled from GPUI, platform APIs, and visual styling.
//! All state transitions and command reducers are pure Rust and unit-testable.

pub mod command;
pub mod preferences;
pub mod state;

pub use command::{AppCommand, CommandDescriptor, CommandId};
pub use preferences::{AppearancePreference, BackdropPreference, DensityPreference, UserPreferences};
pub use state::{AppState, DocumentItem, SidebarSection};
