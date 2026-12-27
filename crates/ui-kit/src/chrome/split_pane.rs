//! Apple macOS 27 pointer-draggable `SplitPane` (`NSSplitView`).
//!
//! Renders a horizontal two-pane split with:
//! - Configurable leading pane width + `[min_width, max_width]` clamping
//! - Comfortable `7px` hit-target divider displaying a crisp 1 physical-pixel hairline at rest
//!   that smoothly highlights in Accent color on pointer hover/drag
//! - Live continuous dragging computed directly against the split container's laid-out bounds.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

type ResizeHandler = Rc<dyn Fn(Pixels, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SplitPane {
    id: ElementId,
    leading_width: Pixels,
    min_leading: Pixels,
    max_leading: Pixels,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_resize: Option<ResizeHandler>,
}

impl SplitPane {
    pub fn new(id: impl Into<ElementId>, leading_width: Pixels) -> Self {
        Self {
            id: id.into(),
            leading_width,
            min_leading: px(160.0),
            max_leading: px(460.0),
            leading: None,
            trailing: None,
            on_resize: None,
        }
    }

    pub fn min_leading(mut self, width: Pixels) -> Self {
        self.min_leading = width;
        self
    }

    pub fn max_leading(mut self, width: Pixels) -> Self {
        self.max_leading = width;
        self
    }

    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }

    pub fn on_resize(
        mut self,
        handler: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SplitPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let min_w: f32 = self.min_leading.into();
        let max_w: f32 = self.max_leading.into();
        let clamped_w = grid.snap(px(f32::from(self.leading_width).clamp(min_w, max_w)));

        let container_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_for_canvas = container_bounds.clone();
        let bounds_for_move = container_bounds.clone();
        let on_resize = self.on_resize.clone();
        let accent = tokens.control.accent;
        let line_idle = tokens.border.hairline;
        let divider_id = ElementId::Name(format!("{}-divider", self.id).into());
        let dragging_state = window.use_keyed_state(
            ElementId::Name(format!("{}-drag-state", self.id).into()),
            cx,
            |_, _| false,
        );
        let drag_down = dragging_state.clone();
        let drag_move = dragging_state.clone();
        let drag_up = dragging_state.clone();
        let drag_up_out = dragging_state;

        div()
            .id(self.id)
            .relative()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .child(
                canvas(
                    move |bounds, _, _| {
                        bounds_for_canvas.set(Some(bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            // Leading pane
            .child(
                div()
                    .relative()
                    .w(clamped_w)
                    .h_full()
                    .flex_shrink_0()
                    .min_w(self.min_leading)
                    .when_some(self.leading, |el, child| el.child(child)),
            )
            // Interactive resize divider (7px comfortable hit zone, 1 physical-pixel hairline)
            .child(
                div()
                    .id(divider_id)
                    .relative()
                    .w(px(7.0))
                    .h_full()
                    .flex_shrink_0()
                    .cursor(CursorStyle::ResizeLeftRight)
                    .flex()
                    .items_center()
                    .justify_center()
                    .group("split-divider")
                    .child(
                        div()
                            .w(hairline)
                            .h_full()
                            .bg(line_idle)
                            .group_hover("split-divider", move |s| s.w(px(2.0)).bg(accent)),
                    )
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        drag_down.update(cx, |d, _| *d = true);
                        cx.stop_propagation();
                    }),
            )
            // Trailing pane
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .when_some(self.trailing, |el, child| el.child(child)),
            )
            .on_mouse_move(move |event, window, cx| {
                if !*drag_move.read(cx) {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    drag_move.update(cx, |d, _| *d = false);
                    return;
                }
                if let (Some(bounds), Some(handler)) =
                    (bounds_for_move.get(), on_resize.as_ref())
                {
                    let rel_x = f32::from(event.position.x) - f32::from(bounds.origin.x);
                    let upper = (f32::from(bounds.size.width) - 120.0).max(min_w).min(max_w);
                    let next = px(rel_x.clamp(min_w, upper));
                    handler(next, window, cx);
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                drag_up.update(cx, |d, _| *d = false);
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                drag_up_out.update(cx, |d, _| *d = false);
            })
    }
}
