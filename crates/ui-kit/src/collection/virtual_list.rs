//! High-performance `VirtualList` backed by GPUI's `uniform_list` (`O(visible_rows)`).
//!
//! Designed for large desktop datasets (1,000–100,000+ rows) with:
//! - True lazy viewport rendering via `gpui::uniform_list`
//! - Built-in macOS 27 [`OverlayScrollbar`]
//! - Keyboard roving navigation (`Up` / `Down` / `Home` / `End`)
//! - Optional single or multi-row selection callbacks.

use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    RenderOnce, Styled, UniformListScrollHandle, Window, div, prelude::FluentBuilder, px,
    uniform_list,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::chrome::OverlayScrollbar;
use crate::focus::apply_focus_ring;
use crate::surface::continuous_layer;

pub type VirtualListScrollHandle = UniformListScrollHandle;
type RowRenderer = Rc<dyn Fn(usize, bool, &mut Window, &mut App) -> AnyElement>;
type RowSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Computes the next keyboard-navigated row index for `Up` / `Down` / `Home` / `End`.
pub(crate) fn next_nav_index(current: Option<usize>, count: usize, key: &str) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    match key {
        "down" => Some(match current {
            Some(i) => i.min(last).saturating_add(1).min(last),
            None => 0,
        }),
        "up" => Some(match current {
            Some(i) => i.min(last).saturating_sub(1),
            None => last,
        }),
        "home" => Some(0),
        "end" => Some(last),
        _ => None,
    }
}

/// Virtualized uniform-height list supporting tens of thousands of rows at 120fps.
#[derive(IntoElement)]
pub struct VirtualList {
    id: ElementId,
    item_count: usize,
    height: Pixels,
    scroll_handle: Option<UniformListScrollHandle>,
    selected_index: Option<usize>,
    selected_indices: BTreeSet<usize>,
    framed: bool,
    render_row: RowRenderer,
    on_select: Option<RowSelectHandler>,
}

impl VirtualList {
    pub fn new(
        id: impl Into<ElementId>,
        item_count: usize,
        render_row: impl Fn(usize, bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            item_count,
            height: px(240.0),
            scroll_handle: None,
            selected_index: None,
            selected_indices: BTreeSet::new(),
            framed: true,
            render_row: Rc::new(render_row),
            on_select: None,
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    pub fn selected_indices(mut self, indices: BTreeSet<usize>) -> Self {
        self.selected_indices = indices;
        self
    }

    /// Toggles the outer L1 Hardware G⁴ border frame (default `true`).
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VirtualList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);

        let handle = match self.scroll_handle {
            Some(h) => h,
            None => window
                .use_keyed_state(
                    ElementId::Name(format!("{}-vl-scroll", self.id).into()),
                    cx,
                    |_, _| UniformListScrollHandle::new(),
                )
                .read(cx)
                .clone(),
        };
        let base_scroll = handle.0.borrow().base_handle.clone();
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-vl-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        let render_row = self.render_row;
        let selected_index = self.selected_index;
        let nav_current = selected_index.or_else(|| self.selected_indices.iter().next_back().copied());
        let selected_indices = self.selected_indices;
        let item_count = self.item_count;

        let list = uniform_list(
            ElementId::Name(format!("{}-ul", self.id).into()),
            item_count,
            move |range: Range<usize>, window, cx| {
                range
                    .map(|idx| {
                        let is_sel = selected_index == Some(idx) || selected_indices.contains(&idx);
                        render_row(idx, is_sel, window, cx)
                    })
                    .collect()
            },
        )
        .track_scroll(&handle)
        .size_full();

        let key_select = self.on_select.clone();
        let key_handle = handle.clone();
        let focus_click = focus_handle.clone();
        let focus_tokens = tokens.clone();

        let mut container = div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .relative()
            .w_full()
            .h(self.height)
            .overflow_hidden()
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_click, cx);
            })
            .when(self.framed, |el| {
                el.rounded(radius)
                    .child(continuous_layer(
                        spec,
                        Some(tokens.surface.l1_content),
                        None,
                        None,
                    ))
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if let Some(ref handler) = key_select
                    && let Some(next) =
                        next_nav_index(nav_current, item_count, ev.keystroke.key.as_str())
                {
                    cx.stop_propagation();
                    key_handle.scroll_to_item(next, gpui::ScrollStrategy::Nearest);
                    handler(next, window, cx);
                }
            })
            .child(div().relative().size_full().child(list))
            .child(
                OverlayScrollbar::vertical(&base_scroll)
                    .id(ElementId::Name(format!("{}-vl-scrollbar", self.id).into())),
            );

        if self.framed {
            container = container.child(continuous_layer(
                spec,
                None,
                Some((tokens.border.hairline, hairline)),
                None,
            ));
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::next_nav_index;

    #[test]
    fn keyboard_navigation_clamps_within_bounds() {
        assert_eq!(next_nav_index(None, 0, "down"), None);
        assert_eq!(next_nav_index(None, 5, "down"), Some(0));
        assert_eq!(next_nav_index(Some(0), 5, "down"), Some(1));
        assert_eq!(next_nav_index(Some(4), 5, "down"), Some(4));
        assert_eq!(next_nav_index(Some(0), 5, "up"), Some(0));
        assert_eq!(next_nav_index(Some(3), 5, "up"), Some(2));
        assert_eq!(next_nav_index(Some(3), 5, "home"), Some(0));
        assert_eq!(next_nav_index(Some(1), 5, "end"), Some(4));
        assert_eq!(next_nav_index(Some(18), 5, "up"), Some(3));
        assert_eq!(next_nav_index(Some(usize::MAX), 5, "down"), Some(4));
        assert_eq!(next_nav_index(Some(1), 5, "enter"), None);
    }
}
