//! Global floating overlay stack (`OverlayStack`) coordinating nested `Escape` dismissal.
//!
//! Ensures that when a `ContextMenu`, `DatePicker`, or `Popover` opens inside a `Modal`,
//! pressing `Escape` dismisses only the topmost layer (`is_topmost(id)`).

use gpui::{App, Global, SharedString};

#[derive(Debug, Clone, Default)]
pub struct OverlayStack {
    layers: Vec<SharedString>,
}

impl Global for OverlayStack {}

impl OverlayStack {
    pub fn init(cx: &mut App) {
        if cx.try_global::<Self>().is_none() {
            cx.set_global(Self::default());
        }
    }

    pub fn push(&mut self, id: impl Into<SharedString>) {
        let id = id.into();
        self.layers.retain(|x| *x != id);
        self.layers.push(id);
    }

    pub fn remove(&mut self, id: &str) {
        self.layers.retain(|x| x.as_ref() != id);
    }

    pub fn is_topmost(&self, id: &str) -> bool {
        self.layers.last().is_some_and(|top| top.as_ref() == id)
    }

    pub fn depth(&self) -> usize {
        self.layers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::OverlayStack;

    #[test]
    fn overlay_stack_tracks_topmost_layer_for_nested_escape() {
        let mut stack = OverlayStack::default();
        stack.push("modal-1");
        assert!(stack.is_topmost("modal-1"));

        stack.push("context-menu-1");
        assert!(!stack.is_topmost("modal-1"));
        assert!(stack.is_topmost("context-menu-1"));
        assert_eq!(stack.depth(), 2);

        stack.remove("context-menu-1");
        assert!(stack.is_topmost("modal-1"));
    }
}
