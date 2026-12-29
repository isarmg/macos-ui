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
    App, Bounds, DispatchPhase, ElementId, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_glass_layer, liquid_glass_layer};

type ValueChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32, // normalized 0.0..=1.0
    label: Option<SharedString>,
    readout: Option<SharedString>,
    ticks: Option<usize>,
    centered: bool,
    vertical_height: Option<Pixels>,
    disabled: bool,
    on_change: Option<ValueChangeHandler>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        let value = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            id: id.into(),
            value,
            label: None,
            readout: None,
            ticks: None,
            centered: false,
            vertical_height: None,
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

    /// Apple macOS 27 centered / bipolar slider (`Sliders` → Centered):
    /// active accent fill radiates outward from `0.5` with a subtle center origin notch.
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Switches into a vertical macOS 27 fader slider (`height` tall, bottom = `0.0`, top = `1.0`).
    pub fn vertical(mut self, height: Pixels) -> Self {
        self.vertical_height = Some(height);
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

fn snap_ticks(raw: f32, ticks: Option<usize>) -> f32 {
    let raw = if raw.is_finite() {
        raw.clamp(0.0, 1.0)
    } else {
        0.0
    };
    match ticks {
        Some(n) if n >= 2 => {
            let steps = (n - 1) as f32;
            (raw * steps).round() / steps
        }
        _ => raw,
    }
}

fn compute_normalized(
    mouse_x: Pixels,
    bounds: Bounds<Pixels>,
    thumb_w: f32,
    ticks: Option<usize>,
) -> f32 {
    let left: f32 = bounds.origin.x.into();
    let width: f32 = bounds.size.width.into();
    let half_thumb = thumb_w * 0.5;
    let travel = (width - thumb_w).max(1.0);
    let raw = ((f32::from(mouse_x) - (left + half_thumb)) / travel).clamp(0.0, 1.0);
    snap_ticks(raw, ticks)
}

fn compute_normalized_vertical(
    mouse_y: Pixels,
    bounds: Bounds<Pixels>,
    thumb_h: f32,
    ticks: Option<usize>,
) -> f32 {
    let top: f32 = bounds.origin.y.into();
    let height: f32 = bounds.size.height.into();
    let half_thumb = thumb_h * 0.5;
    let travel = (height - thumb_h).max(1.0);
    // Top = 1.0, bottom = 0.0 (matching Apple macOS vertical slider / audio fader convention)
    let raw = 1.0 - ((f32::from(mouse_y) - (top + half_thumb)) / travel).clamp(0.0, 1.0);
    snap_ticks(raw, ticks)
}

/// Computes `(start_fraction, span_fraction)` for either standard (`0 -> value`) or centered
/// (`min(0.5, value) -> |value - 0.5|`) active accent track fill.
pub(crate) fn active_fill_range(value: f32, centered: bool) -> (f32, f32) {
    let v = value.clamp(0.0, 1.0);
    if centered {
        let start = v.min(0.5);
        let span = (v - 0.5).abs();
        (start, span)
    } else {
        (0.0, v)
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let value = self.value.clamp(0.0, 1.0);
        // Compact, balanced 40° G⁴ continuous capsule thumb (`W ≈ 1.38×H`):
        // - 100% DPI: 24×18px, 125% DPI: 30×22px (24×17.6pt), 150% DPI: 38×28px
        // - Preserves smooth G⁴ transitions with exact even-pixel centering over the track.
        let thumb_h_px = grid.snap_even(px(18.0));
        let thumb_h: f32 = thumb_h_px.into();
        let thumb_w_px = grid.snap_even(px(thumb_h * 1.38));
        let thumb_w: f32 = thumb_w_px.into();
        let thumb_radius = px(thumb_h * 0.5);
        let thumb_spec = tokens.capsule_corner(thumb_h_px);
        let track_h_px = grid.snap_even(px(4.5));
        let track_radius = px(f32::from(track_h_px) * 0.5);
        let tick_count = self.ticks;
        let disabled = self.disabled;

        let track_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_for_canvas = track_bounds.clone();

        let focus_state = window.use_keyed_state(
            ElementId::Name(format!("{}-focus", self.id).into()),
            cx,
            |_, cx| cx.focus_handle(),
        );
        let focus_handle = focus_state.read(cx).clone();
        let focus_down = focus_handle.clone();
        let focus_tokens = tokens.clone();

        let dragging_state = window.use_keyed_state(
            ElementId::Name(format!("{}-drag-state", self.id).into()),
            cx,
            |_, _| false,
        );
        if disabled && *dragging_state.read(cx) {
            dragging_state.update(cx, |d, _| *d = false);
        }
        let is_dragging = *dragging_state.read(cx) && !disabled;
        let drag_down = dragging_state.clone();
        let drag_move = dragging_state.clone();
        let drag_up = dragging_state;

        let cb_down = self.on_change.clone();
        let cb_move = self.on_change.clone();
        let cb_key = self.on_change;
        let centered = self.centered;
        let bounds_for_down = track_bounds;
        let (fill_start, fill_span) = active_fill_range(value, centered);

        let thumb_layer = || {
            if disabled {
                liquid_glass_layer(
                    thumb_spec,
                    tokens.glass.thumb_bg,
                    tokens.glass.platter_top_sheen,
                    tokens.glass.thumb_outer_rim,
                    tokens.glass.thumb_specular_rim,
                    tokens.glass.platter_specular_fade,
                    hairline,
                )
            } else if is_dragging {
                liquid_glass_layer(
                    thumb_spec,
                    tokens.glass.thumb_active_bg,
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
                    tokens.glass.thumb_bg,
                    tokens.glass.thumb_bg,
                    tokens.glass.platter_bottom_shade,
                    tokens.glass.thumb_outer_rim,
                    tokens.glass.thumb_specular_rim,
                    tokens.glass.platter_specular_fade,
                    hairline,
                    false,
                )
            }
        };

        // Vertical macOS 27 fader mode (`bottom = 0.0`, `top = 1.0`)
        if let Some(vert_h) = self.vertical_height {
            let vert_h_px = grid.snap_even(vert_h.max(px(64.0)));
            let strip_w = grid.snap_even(px((thumb_w + 6.0).max(28.0)));
            let vert_track_spec = tokens.corner(track_radius);
            let top_frac = 1.0 - value;
            // In CSS/GPUI top-down coordinates: `value = 1.0` is top (`0.0`), `value = 0.0` is bottom (`1.0`).
            let fill_top_frac = 1.0 - (fill_start + fill_span);
            let center_tick_color = if tokens.mode.is_dark() {
                gpui::Hsla::from(gpui::rgba(0xEBEBF555))
            } else {
                gpui::Hsla::from(gpui::rgba(0x3C3C4348))
            };

            return div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .when(disabled, |s| s.opacity(0.40))
                .when_some(self.readout, |col, readout| {
                    col.child(
                        div()
                            .text_size(tokens.typography.caption)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tokens.text.primary)
                            .child(readout),
                    )
                })
                .child(
                    div()
                        .id(self.id.clone())
                        .relative()
                        .w(strip_w)
                        .h(vert_h_px)
                        .rounded(thumb_radius)
                        .flex()
                        .justify_center()
                        .when(!disabled, |el| {
                            el.cursor_pointer()
                                .track_focus(&focus_handle)
                                .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                        })
                        .child(
                            canvas(
                                move |bounds, _, _| {
                                    bounds_for_canvas.set(Some(bounds));
                                },
                                move |bounds, (), window, _| {
                                    if !is_dragging {
                                        return;
                                    }
                                    let dm = drag_move.clone();
                                    let cb = cb_move.clone();
                                    window.on_mouse_event(
                                        move |event: &MouseMoveEvent, phase, window, cx| {
                                            if phase != DispatchPhase::Bubble || !*dm.read(cx) {
                                                return;
                                            }
                                            if event.pressed_button != Some(MouseButton::Left) {
                                                dm.update(cx, |d, cx| {
                                                    *d = false;
                                                    cx.notify();
                                                });
                                                window.refresh();
                                                return;
                                            }
                                            if let Some(handler) = cb.as_ref() {
                                                let next = compute_normalized_vertical(
                                                    event.position.y,
                                                    bounds,
                                                    thumb_h,
                                                    tick_count,
                                                );
                                                handler(next, window, cx);
                                            }
                                        },
                                    );
                                    let du = drag_up.clone();
                                    window.on_mouse_event(
                                        move |event: &MouseUpEvent, phase, window, cx| {
                                            if phase != DispatchPhase::Bubble
                                                || event.button != MouseButton::Left
                                            {
                                                return;
                                            }
                                            let changed = du.update(cx, |d, cx| {
                                                if *d {
                                                    *d = false;
                                                    cx.notify();
                                                    true
                                                } else {
                                                    false
                                                }
                                            });
                                            if changed {
                                                window.refresh();
                                            }
                                        },
                                    );
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        // Vertical track well + active accent fill
                        .child(
                            div()
                                .relative()
                                .w(track_h_px)
                                .h_full()
                                .rounded(track_radius)
                                .overflow_hidden()
                                .child(continuous_layer(
                                    vert_track_spec,
                                    Some(tokens.control.track_well),
                                    None,
                                    None,
                                ))
                                .child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top(gpui::relative(fill_top_frac))
                                        .h(gpui::relative(fill_span))
                                        .rounded(track_radius)
                                        .child(continuous_layer(
                                            vert_track_spec,
                                            Some(tokens.control.accent),
                                            None,
                                            None,
                                        )),
                                ),
                        )
                        // Optional centered origin notch
                        .when(centered, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .top(gpui::relative(0.5))
                                    .mt(px(-1.0))
                                    .w(px(12.0))
                                    .h(px(2.0))
                                    .rounded(px(1.0))
                                    .bg(center_tick_color),
                            )
                        })
                        // Plump 40° G⁴ horizontal capsule fader thumb positioned along Y
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .child(div().h(gpui::relative(top_frac)).flex_shrink_1())
                                .child(
                                    div()
                                        .relative()
                                        .mt(px(-thumb_h * top_frac))
                                        .w(px(thumb_w))
                                        .h(px(thumb_h))
                                        .flex_shrink_0()
                                        .rounded(thumb_radius)
                                        .shadow(tokens.glass.thumb_shadow.clone())
                                        .hover(|s| s)
                                        .child(thumb_layer()),
                                ),
                        )
                        .when(!disabled, |el| {
                            el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                window.focus(&focus_down, cx);
                                drag_down.update(cx, |d, cx| {
                                    if !*d {
                                        *d = true;
                                        cx.notify();
                                    }
                                });
                                window.refresh();
                                if let (Some(bounds), Some(handler)) =
                                    (bounds_for_down.get(), cb_down.as_ref())
                                {
                                    let next = compute_normalized_vertical(
                                        event.position.y,
                                        bounds,
                                        thumb_h,
                                        tick_count,
                                    );
                                    handler(next, window, cx);
                                }
                            })
                            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                let step = match tick_count {
                                    Some(n) if n >= 2 => 1.0 / (n - 1) as f32,
                                    _ => {
                                        if event.keystroke.modifiers.shift {
                                            0.10
                                        } else {
                                            0.05
                                        }
                                    }
                                };
                                let next = match event.keystroke.key.as_str() {
                                    "left" | "down" => Some((value - step).clamp(0.0, 1.0)),
                                    "right" | "up" => Some((value + step).clamp(0.0, 1.0)),
                                    "home" => Some(0.0),
                                    "end" => Some(1.0),
                                    _ => None,
                                };
                                if let Some(next) = next {
                                    window.prevent_default();
                                    cx.stop_propagation();
                                    if let Some(handler) = cb_key.as_ref() {
                                        handler(next, window, cx);
                                    }
                                }
                            })
                        }),
                )
                .when_some(self.label, |col, label| {
                    col.child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.secondary)
                            .child(label),
                    )
                });
        }

        let strip_h = grid.snap_even(px(26.0));
        let center_notch_color = if tokens.mode.is_dark() {
            gpui::Hsla::from(gpui::rgba(0xEBEBF555))
        } else {
            gpui::Hsla::from(gpui::rgba(0x3C3C4348))
        };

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
                                    .text_size(tokens.typography.body_sm)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(tokens.text.primary)
                                    .child(readout),
                            )
                        }),
                )
            })
            // Continuous pointer-tracking & keyboard-accessible track strip
            .child(
                div()
                    .id(self.id.clone())
                    .relative()
                    .w_full()
                    .h(strip_h)
                    .rounded(thumb_radius)
                    .flex()
                    .items_center()
                    .when(!disabled, |el| {
                        el.cursor_pointer()
                            .track_focus(&focus_handle)
                            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    })
                    // Capture exact laid-out track bounds and register window-wide drag tracking
                    // so dragging stays smooth even when the cursor leaves the 26px strip.
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                bounds_for_canvas.set(Some(bounds));
                            },
                            move |bounds, (), window, _| {
                                if !is_dragging {
                                    return;
                                }
                                let dm = drag_move.clone();
                                let cb = cb_move.clone();
                                window.on_mouse_event(
                                    move |event: &MouseMoveEvent, phase, window, cx| {
                                        if phase != DispatchPhase::Bubble || !*dm.read(cx) {
                                            return;
                                        }
                                        if event.pressed_button != Some(MouseButton::Left) {
                                            dm.update(cx, |d, cx| {
                                                *d = false;
                                                cx.notify();
                                            });
                                            window.refresh();
                                            return;
                                        }
                                        if let Some(handler) = cb.as_ref() {
                                            let next = compute_normalized(
                                                event.position.x,
                                                bounds,
                                                thumb_w,
                                                tick_count,
                                            );
                                            handler(next, window, cx);
                                        }
                                    },
                                );
                                let du = drag_up.clone();
                                window.on_mouse_event(
                                    move |event: &MouseUpEvent, phase, window, cx| {
                                        if phase != DispatchPhase::Bubble
                                            || event.button != MouseButton::Left
                                        {
                                            return;
                                        }
                                        let changed = du.update(cx, |d, cx| {
                                            if *d {
                                                *d = false;
                                                cx.notify();
                                                true
                                            } else {
                                                false
                                            }
                                        });
                                        if changed {
                                            window.refresh();
                                        }
                                    },
                                );
                            },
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
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(gpui::relative(fill_start))
                                    .w(gpui::relative(fill_span))
                                    .rounded(track_radius)
                                    .child(continuous_layer(
                                        track_spec,
                                        Some(tokens.control.accent),
                                        None,
                                        None,
                                    )),
                            )
                    })
                    // Centered bipolar midpoint reference notch
                    .when(centered, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(gpui::relative(0.5))
                                .ml(px(-1.0))
                                .w(px(2.0))
                                .h(px(10.0))
                                .rounded(px(1.0))
                                .bg(center_notch_color),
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
                                    .child(thumb_layer()),
                            ),
                    )
                    .when(!disabled, |el| {
                        el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            window.focus(&focus_down, cx);
                            drag_down.update(cx, |d, cx| {
                                if !*d {
                                    *d = true;
                                    cx.notify();
                                }
                            });
                            window.refresh();
                            if let (Some(bounds), Some(handler)) =
                                (bounds_for_down.get(), cb_down.as_ref())
                            {
                                let next = compute_normalized(
                                    event.position.x,
                                    bounds,
                                    thumb_w,
                                    tick_count,
                                );
                                handler(next, window, cx);
                            }
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let step = match tick_count {
                                Some(n) if n >= 2 => 1.0 / (n - 1) as f32,
                                _ => {
                                    if event.keystroke.modifiers.shift {
                                        0.10
                                    } else {
                                        0.05
                                    }
                                }
                            };
                            let next = match event.keystroke.key.as_str() {
                                "left" | "down" => Some((value - step).clamp(0.0, 1.0)),
                                "right" | "up" => Some((value + step).clamp(0.0, 1.0)),
                                "home" => Some(0.0),
                                "end" => Some(1.0),
                                _ => None,
                            };
                            if let Some(next) = next {
                                window.prevent_default();
                                cx.stop_propagation();
                                if let Some(handler) = cb_key.as_ref() {
                                    handler(next, window, cx);
                                }
                            }
                        })
                    }),
            )
            .when_some(tick_count, |this, count| {
                // Apple 27 official `Sliders` → `_Ticks`: 4×4pt circular dots (`#3C3C43` / `#EBEBF5` @ 18%).
                let tick_color = if tokens.mode.is_dark() {
                    gpui::Hsla::from(gpui::rgba(0xEBEBF540))
                } else {
                    gpui::Hsla::from(gpui::rgba(0x3C3C4338))
                };
                let tick_d = grid.snap_even(px(4.0));
                this.child(
                    div()
                        .w_full()
                        .px(px((thumb_w - f32::from(tick_d)) * 0.5))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .children((0..count).map(move |_| {
                            div()
                                .relative()
                                .w(tick_d)
                                .h(tick_d)
                                .child(continuous_layer(
                                    ContinuousCornerSpec::circle(tick_d),
                                    Some(tick_color),
                                    None,
                                    None,
                                ))
                        })),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    #[test]
    fn centered_active_fill_radiates_from_midpoint() {
        assert_eq!(active_fill_range(0.5, true), (0.5, 0.0));
        let (s1, w1) = active_fill_range(0.8, true);
        assert!((s1 - 0.5).abs() < 1e-5 && (w1 - 0.3).abs() < 1e-5);
        let (s2, w2) = active_fill_range(0.2, true);
        assert!((s2 - 0.2).abs() < 1e-5 && (w2 - 0.3).abs() < 1e-5);
        assert_eq!(active_fill_range(0.75, false), (0.0, 0.75));
    }

    #[test]
    fn vertical_normalization_maps_top_to_one_and_bottom_to_zero() {
        let bounds = Bounds {
            origin: point(px(0.0), px(10.0)),
            size: size(px(30.0), px(120.0)),
        };
        let top = compute_normalized_vertical(px(19.0), bounds, 18.0, None);
        let mid = compute_normalized_vertical(px(70.0), bounds, 18.0, None);
        let bot = compute_normalized_vertical(px(121.0), bounds, 18.0, None);
        assert!((top - 1.0).abs() < 1e-4);
        assert!((mid - 0.5).abs() < 1e-4);
        assert!(bot.abs() < 1e-4);
    }

    #[test]
    fn circular_dial_angle_maps_clockwise_from_top() {
        let b = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(40.0), px(40.0)),
        };
        let top = compute_dial_normalized(point(px(20.0), px(2.0)), b, None);
        let right = compute_dial_normalized(point(px(38.0), px(20.0)), b, None);
        let bottom = compute_dial_normalized(point(px(20.0), px(38.0)), b, None);
        let left = compute_dial_normalized(point(px(2.0), px(20.0)), b, None);
        assert!(top < 0.01 || top > 0.99);
        assert!((right - 0.25).abs() < 0.02);
        assert!((bottom - 0.50).abs() < 0.02);
        assert!((left - 0.75).abs() < 0.02);
    }
}

/// Computes normalized `0.0..=1.0` clockwise dial angle starting at 12 o'clock (`-π/2`).
fn compute_dial_normalized(
    mouse: gpui::Point<Pixels>,
    bounds: Bounds<Pixels>,
    ticks: Option<usize>,
) -> f32 {
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
    let dx = f32::from(mouse.x) - cx;
    let dy = f32::from(mouse.y) - cy;
    let angle = dy.atan2(dx) + std::f32::consts::FRAC_PI_2;
    let wrapped = angle.rem_euclid(std::f32::consts::TAU);
    let raw = wrapped / std::f32::consts::TAU;
    match ticks {
        Some(n) if n >= 2 => {
            let steps = n as f32;
            ((raw * steps).round() % steps) / steps
        }
        _ => raw.clamp(0.0, 1.0),
    }
}

/// Apple macOS 27 `CircularSlider` (`Sliders` → `Circular Slider (Dial)`).
///
/// A true Euclidean circular rotary dial with optional surrounding tick dots, active accent
/// indicator dot rotating clockwise from 12 o'clock (`0°..360°`), full continuous pointer drag,
/// and keyboard arrow stepping.
#[derive(IntoElement)]
pub struct CircularSlider {
    id: ElementId,
    value: f32, // 0.0..=1.0 -> 0°..360°
    diameter: Pixels,
    ticks: Option<usize>,
    label: Option<SharedString>,
    readout: Option<SharedString>,
    disabled: bool,
    on_change: Option<ValueChangeHandler>,
}

impl CircularSlider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        let value = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            id: id.into(),
            value,
            diameter: px(36.0),
            ticks: None,
            label: None,
            readout: None,
            disabled: false,
            on_change: None,
        }
    }

    pub fn diameter(mut self, diameter: Pixels) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = Some(count.max(4));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn readout(mut self, readout: impl Into<SharedString>) -> Self {
        self.readout = Some(readout.into());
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

impl RenderOnce for CircularSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let diameter = grid.snap_even(self.diameter.max(px(24.0)));
        let outer_pad = if self.ticks.is_some() { px(7.0) } else { px(0.0) };
        let frame_size = diameter + outer_pad * 2.0;
        let dial_spec = ui_theme::ContinuousCornerSpec::circle(diameter);
        let value = self.value.clamp(0.0, 1.0);
        let disabled = self.disabled;
        let tick_count = self.ticks;

        let dial_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_for_canvas = dial_bounds.clone();
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-dial-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let focus_down = focus_handle.clone();
        let focus_tokens = tokens.clone();

        let dragging_state = window.use_keyed_state(
            ElementId::Name(format!("{}-dial-drag", self.id).into()),
            cx,
            |_, _| false,
        );
        if disabled && *dragging_state.read(cx) {
            dragging_state.update(cx, |d, _| *d = false);
        }
        let is_dragging = *dragging_state.read(cx) && !disabled;
        let drag_down = dragging_state.clone();
        let drag_move = dragging_state.clone();
        let drag_up = dragging_state;

        let cb_down = self.on_change.clone();
        let cb_move = self.on_change.clone();
        let cb_key = self.on_change;
        let accent = tokens.control.accent;
        let tick_col = if tokens.mode.is_dark() {
            gpui::Hsla::from(gpui::rgba(0xEBEBF548))
        } else {
            gpui::Hsla::from(gpui::rgba(0x3C3C4340))
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(5.0))
            .when(disabled, |s| s.opacity(0.40))
            .when_some(self.readout, |col, readout| {
                col.child(
                    div()
                        .text_size(tokens.typography.caption)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens.text.primary)
                        .child(readout),
                )
            })
            .child(
                div()
                    .id(self.id.clone())
                    .relative()
                    .w(frame_size)
                    .h(frame_size)
                    .rounded(frame_size * 0.5)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!disabled, |el| {
                        el.cursor_pointer()
                            .track_focus(&focus_handle)
                            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    })
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                bounds_for_canvas.set(Some(bounds));
                            },
                            move |bounds, (), window, _| {
                                // Paint optional radial outer tick dots
                                if let Some(n) = tick_count {
                                    let cx_p = f32::from(bounds.origin.x)
                                        + f32::from(bounds.size.width) * 0.5;
                                    let cy_p = f32::from(bounds.origin.y)
                                        + f32::from(bounds.size.height) * 0.5;
                                    let r_ring = f32::from(diameter) * 0.5 + 4.0;
                                    let dot_r = 1.25_f32;
                                    for i in 0..n {
                                        let a = (i as f32 / n as f32) * std::f32::consts::TAU
                                            - std::f32::consts::FRAC_PI_2;
                                        let px_x = cx_p + r_ring * a.cos();
                                        let px_y = cy_p + r_ring * a.sin();
                                        let mut pb = gpui::PathBuilder::fill();
                                        let k = dot_r * 0.552_284_8;
                                        pb.move_to(gpui::point(px(px_x), px(px_y - dot_r)));
                                        pb.cubic_bezier_to(
                                            gpui::point(px(px_x + dot_r), px(px_y)),
                                            gpui::point(px(px_x + k), px(px_y - dot_r)),
                                            gpui::point(px(px_x + dot_r), px(px_y - k)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(px_x), px(px_y + dot_r)),
                                            gpui::point(px(px_x + dot_r), px(px_y + k)),
                                            gpui::point(px(px_x + k), px(px_y + dot_r)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(px_x - dot_r), px(px_y)),
                                            gpui::point(px(px_x - k), px(px_y + dot_r)),
                                            gpui::point(px(px_x - dot_r), px(px_y + k)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(px_x), px(px_y - dot_r)),
                                            gpui::point(px(px_x - dot_r), px(px_y - k)),
                                            gpui::point(px(px_x - k), px(px_y - dot_r)),
                                        );
                                        pb.close();
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, tick_col);
                                        }
                                    }
                                }

                                if !is_dragging {
                                    return;
                                }
                                let dm = drag_move.clone();
                                let cb = cb_move.clone();
                                window.on_mouse_event(
                                    move |event: &MouseMoveEvent, phase, window, cx| {
                                        if phase != DispatchPhase::Bubble || !*dm.read(cx) {
                                            return;
                                        }
                                        if event.pressed_button != Some(MouseButton::Left) {
                                            dm.update(cx, |d, cx| {
                                                *d = false;
                                                cx.notify();
                                            });
                                            window.refresh();
                                            return;
                                        }
                                        if let Some(handler) = cb.as_ref() {
                                            let next = compute_dial_normalized(
                                                event.position,
                                                bounds,
                                                tick_count,
                                            );
                                            handler(next, window, cx);
                                        }
                                    },
                                );
                                let du = drag_up.clone();
                                window.on_mouse_event(
                                    move |event: &MouseUpEvent, phase, window, cx| {
                                        if phase != DispatchPhase::Bubble
                                            || event.button != MouseButton::Left
                                        {
                                            return;
                                        }
                                        let changed = du.update(cx, |d, cx| {
                                            if *d {
                                                *d = false;
                                                cx.notify();
                                                true
                                            } else {
                                                false
                                            }
                                        });
                                        if changed {
                                            window.refresh();
                                        }
                                    },
                                );
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    // Circular Liquid Glass knob disk + rotating indicator dot
                    .child(
                        div()
                            .relative()
                            .w(diameter)
                            .h(diameter)
                            .rounded(diameter * 0.5)
                            .shadow(tokens.glass.thumb_shadow.clone())
                            .child(liquid_glass_layer(
                                dial_spec,
                                tokens.glass.thumb_bg,
                                tokens.glass.platter_top_sheen,
                                tokens.glass.thumb_outer_rim,
                                tokens.glass.thumb_specular_rim,
                                tokens.glass.platter_specular_fade,
                                hairline,
                            ))
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        let w = f32::from(bounds.size.width);
                                        let h = f32::from(bounds.size.height);
                                        let cx_p = f32::from(bounds.origin.x) + w * 0.5;
                                        let cy_p = f32::from(bounds.origin.y) + h * 0.5;
                                        let angle = value * std::f32::consts::TAU
                                            - std::f32::consts::FRAC_PI_2;
                                        let r_pos = w.min(h) * 0.30;
                                        let dx = cx_p + r_pos * angle.cos();
                                        let dy = cy_p + r_pos * angle.sin();
                                        let dot_r = (w.min(h) * 0.085).clamp(2.2, 3.8);
                                        let k = dot_r * 0.552_284_8;
                                        let mut pb = gpui::PathBuilder::fill();
                                        pb.move_to(gpui::point(px(dx), px(dy - dot_r)));
                                        pb.cubic_bezier_to(
                                            gpui::point(px(dx + dot_r), px(dy)),
                                            gpui::point(px(dx + k), px(dy - dot_r)),
                                            gpui::point(px(dx + dot_r), px(dy - k)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(dx), px(dy + dot_r)),
                                            gpui::point(px(dx + dot_r), px(dy + k)),
                                            gpui::point(px(dx + k), px(dy + dot_r)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(dx - dot_r), px(dy)),
                                            gpui::point(px(dx - k), px(dy + dot_r)),
                                            gpui::point(px(dx - dot_r), px(dy + k)),
                                        );
                                        pb.cubic_bezier_to(
                                            gpui::point(px(dx), px(dy - dot_r)),
                                            gpui::point(px(dx - dot_r), px(dy - k)),
                                            gpui::point(px(dx - k), px(dy - dot_r)),
                                        );
                                        pb.close();
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, accent);
                                        }
                                    },
                                )
                                .absolute()
                                .inset_0(),
                            ),
                    )
                    .when(!disabled, |el| {
                        el.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            window.focus(&focus_down, cx);
                            drag_down.update(cx, |d, cx| {
                                if !*d {
                                    *d = true;
                                    cx.notify();
                                }
                            });
                            window.refresh();
                            if let (Some(bounds), Some(handler)) =
                                (dial_bounds.get(), cb_down.as_ref())
                            {
                                let next =
                                    compute_dial_normalized(event.position, bounds, tick_count);
                                handler(next, window, cx);
                            }
                        })
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let step = match tick_count {
                                Some(n) if n >= 2 => 1.0 / n as f32,
                                _ => {
                                    if event.keystroke.modifiers.shift {
                                        0.125
                                    } else {
                                        1.0 / 24.0
                                    }
                                }
                            };
                            let next = match event.keystroke.key.as_str() {
                                "left" | "down" => Some((value - step).rem_euclid(1.0)),
                                "right" | "up" => Some((value + step).rem_euclid(1.0)),
                                "home" => Some(0.0),
                                "end" => Some(0.75),
                                _ => None,
                            };
                            if let Some(next) = next {
                                window.prevent_default();
                                cx.stop_propagation();
                                if let Some(handler) = cb_key.as_ref() {
                                    handler(next, window, cx);
                                }
                            }
                        })
                    }),
            )
            .when_some(self.label, |col, label| {
                col.child(
                    div()
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.secondary)
                        .child(label),
                )
            })
    }
}
