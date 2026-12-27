//! macOS 27 `Slider` with continuous pointer drag and plump 40° G⁴ continuous capsule thumb.
//!
//! Signature macOS 27 geometry & behavior:
//! - Slim even-DPI-snapped full-capsule track with active Accent fill (desaturates cleanly when Inactive)
//! - Plump `~30×18.5pt` DPI-snapped 40° G⁴ continuous capsule thumb (`W ≈ 1.68×H`, short flat crown,
//!   taller grip profile, zero crease at straight-to-curve transitions)
//! - Full continuous pointer tracking (`on_mouse_down` + `on_mouse_move` while left button held)
//!   computed directly against exact laid-out track bounds, with automatic tick snapping when
//!   `.ticks(count)` is enabled.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::{continuous_layer, interactive_glass_layer, liquid_glass_layer};

type ValueChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32, // normalized 0.0..=1.0
    label: Option<SharedString>,
    readout: Option<SharedString>,
    ticks: Option<usize>,
    disabled: bool,
    on_change: Option<ValueChangeHandler>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: value.clamp(0.0, 1.0),
            label: None,
            readout: None,
            ticks: None,
            disabled: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn readout(mut self, readout: impl Into<SharedString>) -> Self {
        self.readout = Some(readout.into());
        self
    }

    /// Renders `count` evenly spaced macOS tick marks beneath the track (`>= 2`)
    /// and snaps pointer clicks/drags to those discrete ticks.
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = Some(count.max(2));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn compute_normalized(mouse_x: Pixels, bounds: Bounds<Pixels>, ticks: Option<usize>) -> f32 {
    let left: f32 = bounds.origin.x.into();
    let width: f32 = bounds.size.width.into();
    if width <= 1.0 {
        return 0.0;
    }
    let raw = ((f32::from(mouse_x) - left) / width).clamp(0.0, 1.0);
    match ticks {
        Some(n) if n >= 2 => {
            let steps = (n - 1) as f32;
            (raw * steps).round() / steps
        }
        _ => raw,
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let value = self.value.clamp(0.0, 1.0);
        // Plump, taller 40° G⁴ continuous capsule thumb with a shorter straight crown (`W ≈ 1.68×H`):
        // - 100% DPI: 30×18px, 125% DPI: 40×24px (32×19.2pt), 150% DPI: 48×28px
        // - Full unclamped β = 40° G⁴ shoulder transition with compact ~0.6–1.5pt flat top/bottom
        //   crown and exact even-pixel centering over the even-pixel track.
        let thumb_h_px = grid.snap_even(px(18.5));
        let thumb_h: f32 = thumb_h_px.into();
        let thumb_w_px = grid.snap_even(px(thumb_h * 1.68));
        let thumb_w: f32 = thumb_w_px.into();
        let thumb_radius = px(thumb_h * 0.5);
        let thumb_spec = tokens.capsule_corner(thumb_h_px);
        let track_h_px = grid.snap_even(px(4.5));
        let track_radius = px(f32::from(track_h_px) * 0.5);
        let tick_count = self.ticks;
        let disabled = self.disabled;

        let track_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_for_canvas = track_bounds.clone();
        let bounds_for_down = track_bounds.clone();
        let bounds_for_move = track_bounds.clone();

        let dragging_state = window.use_keyed_state(
            ElementId::Name(format!("{}-drag-state", self.id).into()),
            cx,
            |_, _| false,
        );
        let drag_down = dragging_state.clone();
        let drag_move = dragging_state.clone();
        let drag_up = dragging_state.clone();
        let drag_up_out = dragging_state;

        let cb_down = self.on_change.clone();
        let cb_move = self.on_change.clone();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .when(disabled, |s| s.opacity(0.40))
            .when(self.label.is_some() || self.readout.is_some(), |this| {
                this.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .when_some(self.label, |row, label| {
                            row.child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child(label),
                            )
                        })
                        .when_some(self.readout, |row, readout| {
                            row.child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.primary)
                                    .child(readout),
                            )
                        }),
                )
            })
            // Continuous pointer-tracking track strip
            .child(
                div()
                    .id(self.id.clone())
                    .relative()
                    .w_full()
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .when(!disabled, |el| el.cursor_pointer())
                    // Capture exact laid-out track bounds for sub-pixel pointer projection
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
                    // Base even-DPI-snapped true G⁴ capsule track + active Accent fill
                    .child({
                        let track_spec = tokens.capsule_corner(track_h_px);
                        div()
                            .relative()
                            .w_full()
                            .h(track_h_px)
                            .rounded(track_radius)
                            .overflow_hidden()
                            .child(continuous_layer(
                                track_spec,
                                Some(tokens.control.track_well),
                                None,
                                None,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .h_full()
                                    .w(gpui::relative(value))
                                    .rounded(track_radius)
                                    .child(continuous_layer(
                                        track_spec,
                                        Some(tokens.control.accent),
                                        None,
                                        None,
                                    )),
                            )
                    })
                    // Plump 40° G⁴ continuous Liquid Glass capsule thumb with refractive hover/press morph
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .child(div().w(gpui::relative(value)).flex_shrink_1())
                            .child(
                                div()
                                    .relative()
                                    .ml(px(-thumb_w * value))
                                    .w(px(thumb_w))
                                    .h(px(thumb_h))
                                    .flex_shrink_0()
                                    .rounded(thumb_radius)
                                    .shadow(tokens.glass.thumb_shadow.clone())
                                    .hover(|s| s)
                                    .child(if disabled {
                                        liquid_glass_layer(
                                            thumb_spec,
                                            tokens.glass.thumb_bg,
                                            tokens.glass.platter_top_sheen,
                                            tokens.glass.thumb_outer_rim,
                                            tokens.glass.thumb_specular_rim,
                                            tokens.glass.platter_specular_fade,
                                            hairline,
                                        )
                                    } else {
                                        interactive_glass_layer(
                                            thumb_spec,
                                            tokens.glass.thumb_bg,
                                            tokens.glass.thumb_bg,
                                            tokens.glass.thumb_active_bg,
                                            tokens.glass.thumb_bg.opacity(0.84),
                                            tokens.glass.platter_bottom_shade,
                                            tokens.glass.thumb_outer_rim,
                                            tokens.glass.thumb_specular_rim,
                                            tokens.glass.platter_specular_fade,
                                            hairline,
                                            false,
                                        )
                                    }),
                            ),
                    )
                    .when(!disabled, |el| {
                        el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            drag_down.update(cx, |d, _| *d = true);
                            if let (Some(bounds), Some(handler)) =
                                (bounds_for_down.get(), cb_down.as_ref())
                            {
                                let next =
                                    compute_normalized(event.position.x, bounds, tick_count);
                                handler(next, window, cx);
                            }
                        })
                        .on_mouse_move(move |event, window, cx| {
                            if !*drag_move.read(cx) {
                                return;
                            }
                            if event.pressed_button != Some(MouseButton::Left) {
                                drag_move.update(cx, |d, _| *d = false);
                                return;
                            }
                            if let (Some(bounds), Some(handler)) =
                                (bounds_for_move.get(), cb_move.as_ref())
                            {
                                let next =
                                    compute_normalized(event.position.x, bounds, tick_count);
                                handler(next, window, cx);
                            }
                        })
                        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                            drag_up.update(cx, |d, _| *d = false);
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                            drag_up_out.update(cx, |d, _| *d = false);
                        })
                    }),
            )
            .when_some(tick_count, |this, count| {
                let tick_color = tokens.text.tertiary.opacity(0.55);
                this.child(
                    div()
                        .w_full()
                        .px(px(thumb_w * 0.5))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .children((0..count).map(move |_| {
                            div()
                                .w(px(1.5))
                                .h(px(4.5))
                                .rounded(px(1.0))
                                .bg(tick_color)
                        })),
                )
            })
    }
}
