//! Global floating overlay stack (`OverlayStack`) coordinating nested `Escape` dismissal.
//!
//! Ensures that when a `ContextMenu`, `DatePicker`, or `Popover` opens inside a `Modal`,
//! pressing `Escape` dismisses only the topmost layer (`is_topmost(id)`).
//!
//! Use [`OverlayStack::acquire`] to obtain an RAII [`OverlayGuard`] stored in keyed element state
//! so unmounting an open overlay automatically removes its entry and never strands `OverlayStack`.

use std::sync::{Arc, Mutex};

use gpui::{App, Global, SharedString};

/// RAII token removing `id` from [`OverlayStack`] when dropped (e.g. on unmount or close).
#[derive(Debug)]
pub struct OverlayGuard {
    layers: Arc<Mutex<Vec<SharedString>>>,
    id: SharedString,
}

impl Drop for OverlayGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.layers.lock() {
            guard.retain(|x| *x != self.id);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct OverlayStack {
    layers: Arc<Mutex<Vec<SharedString>>>,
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
        if let Ok(mut guard) = self.layers.lock() {
            guard.retain(|x| *x != id);
            guard.push(id);
        }
    }

    /// Pushes `id` to the top of the stack and returns an RAII [`OverlayGuard`] that removes `id`
    /// automatically when dropped.
    pub fn acquire(&self, id: impl Into<SharedString>) -> OverlayGuard {
        let id = id.into();
        if let Ok(mut guard) = self.layers.lock() {
            guard.retain(|x| *x != id);
            guard.push(id.clone());
        }
        OverlayGuard {
            layers: self.layers.clone(),
            id,
        }
    }

    pub fn remove(&mut self, id: &str) {
        if let Ok(mut guard) = self.layers.lock() {
            guard.retain(|x| x.as_ref() != id);
        }
    }

    pub fn is_topmost(&self, id: &str) -> bool {
        self.layers
            .lock()
            .ok()
            .and_then(|guard| guard.last().map(|top| top.as_ref() == id))
            .unwrap_or(false)
    }

    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.layers
            .lock()
            .ok()
            .and_then(|guard| guard.iter().position(|x| x.as_ref() == id))
    }

    pub fn depth(&self) -> usize {
        self.layers.lock().ok().map_or(0, |guard| guard.len())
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

        let guard = stack.acquire("context-menu-1");
        assert!(!stack.is_topmost("modal-1"));
        assert!(stack.is_topmost("context-menu-1"));
        assert_eq!(stack.depth(), 2);

        drop(guard);
        assert!(stack.is_topmost("modal-1"));
        assert_eq!(stack.depth(), 1);
    }
}
