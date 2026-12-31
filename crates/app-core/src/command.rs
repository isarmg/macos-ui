//! Logical application commands decoupled from physical OS keystrokes or menus.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandId {
    NewItem,
    QuickSearch,
    ToggleSidebar,
    ToggleAppearance,
    ToggleSimulatedInactive,
    OpenSettingsModal,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppCommand {
    SelectSection(crate::SidebarSection),
    SelectDocument(u64),
    CreateDocument { title: String, tag: String },
    SetSearchQuery(String),
    SetAppearance(crate::AppearancePreference),
    SetBackdrop(crate::BackdropPreference),
    ToggleSidebar,
    ToggleSimulatedInactive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDescriptor {
    pub id: CommandId,
    pub label: &'static str,
    pub category: &'static str,
}

pub const CORE_COMMANDS: &[CommandDescriptor] = &[
    CommandDescriptor {
        id: CommandId::NewItem,
        label: "New Item",
        category: "File",
    },
    CommandDescriptor {
        id: CommandId::QuickSearch,
        label: "Quick Search",
        category: "Edit",
    },
    CommandDescriptor {
        id: CommandId::ToggleSidebar,
        label: "Toggle Sidebar",
        category: "View",
    },
    CommandDescriptor {
        id: CommandId::ToggleAppearance,
        label: "Toggle Light / Dark",
        category: "View",
    },
    CommandDescriptor {
        id: CommandId::ToggleSimulatedInactive,
        label: "Toggle Simulated Inactive",
        category: "View",
    },
    CommandDescriptor {
        id: CommandId::OpenSettingsModal,
        label: "Preferences…",
        category: "Application",
    },
    CommandDescriptor {
        id: CommandId::Quit,
        label: "Quit",
        category: "Application",
    },
];
