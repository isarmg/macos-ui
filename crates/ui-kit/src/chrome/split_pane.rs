//! Apple macOS 27 pointer-draggable `SplitPane` (`NSSplitView`).
//!
//! Renders a horizontal two-pane split with:
//! - Configurable leading pane width + `[min_width, max_width]` clamping
//! - Comfortable `7px` hit-target divider displaying a crisp 1 physical-pixel hairline at rest
//!   that smoothly highlights in Accent color on pointer hover/drag
//! - Live continuous dragging computed directly against the split container's laid-out bounds.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, ElementId, InteractiveElement, IntoElement,
    MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, canvas, div, prelude::FluentBuilder, px,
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
        let raw_min = f32::from(self.min_leading);
        let min_w = if raw_min.is_finite() {
            raw_min.max(0.0)
        } else {
            0.0
        };
        let raw_max = f32::from(self.max_leading);
        let max_w = if raw_max.is_finite() {
            raw_max.max(min_w)
        } else {
            min_w
        };
        let raw_leading = f32::from(self.leading_width);
        let safe_leading = if raw_leading.is_finite() {
            raw_leading
        } else {
            min_w
        };
        let clamped_w = grid.snap(px(safe_leading.clamp(min_w, max_w)));

        let on_resize = self.on_resize.clone();
        let accent = tokens.control.accent;
        let line_idle = tokens.border.hairline;
        let divider_id = ElementId::Name(format!("{}-divider", self.id).into());
        let divider_group = SharedString::from(format!("{}-split-divider", self.id));
        let divider_group_hover = divider_group.clone();
        let dragging_state = window.use_keyed_state(
            ElementId::Name(format!("{}-drag-state", self.id).into()),
            cx,
            |_, _| false,
        );
        let is_dragging = *dragging_state.read(cx);
        let drag_down = dragging_state.clone();
        let drag_move = dragging_state.clone();
        let drag_up = dragging_state;

        div()
            .id(self.id)
            .relative()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let dm = drag_move.clone();
                        let cb = on_resize.clone();
                        window.on_mouse_event(
                            move |event: &MouseMoveEvent, phase, window, cx| {
                                if phase != DispatchPhase::Capture || !*dm.read(cx) {
                                    return;
                                }
                                cx.stop_propagation();
                                if event.pressed_button != Some(MouseButton::Left) {
                                    dm.update(cx, |d, cx| {
                                        *d = false;
                                        cx.notify();
                                    });
                                    window.refresh();
                                    return;
                                }
                                if let Some(handler) = cb.as_ref() {
                                    // Subtract half the 7px divider hit zone so drag aligns with divider center.
                                    let rel_x = f32::from(event.position.x)
                                        - f32::from(bounds.origin.x)
                                        - 3.5;
                                    let upper = (f32::from(bounds.size.width) - 120.0)
                                        .min(max_w)
                                        .max(min_w);
                                    let next = px(rel_x.clamp(min_w, upper));
                                    handler(next, window, cx);
                                }
                            },
                        );
                        let du = drag_up.clone();
                        window.on_mouse_event(
                            move |event: &MouseUpEvent, phase, window, cx| {
                                if phase != DispatchPhase::Capture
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
                                    cx.stop_propagation();
                                    window.refresh();
                                }
                            },
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            // Leading pane (shrinkable below container width so trailing pane + divider stay reachable)
            .child(
                div()
                    .relative()
                    .w(clamped_w)
                    .max_w(gpui::relative(0.82))
                    .h_full()
                    .flex_shrink_0()
                    .min_w(px(min_w.min(120.0)))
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
                    .group(divider_group)
                    .child(
                        div()
                            .w(if is_dragging { px(2.0) } else { hairline })
                            .h_full()
                            .bg(if is_dragging { accent } else { line_idle })
                            .group_hover(divider_group_hover, move |s| s.w(px(2.0)).bg(accent)),
                    )
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        drag_down.update(cx, |d, cx| {
                            if !*d {
                                *d = true;
                                cx.notify();
                            }
                        });
                        window.refresh();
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
    }
}

/// Proportional N-pane horizontal split layout (`MultiSplitPane`) with draggable 1px dividers
/// and automatic ratio normalization.
type MultiResizeHandler = Rc<dyn Fn(Vec<f32>, &mut Window, &mut App)>;

/// Adjusts two adjacent pane weights `(idx, idx + 1)` by `delta_ratio`, clamping each pane to `min_ratio`.
pub fn adjust_pane_ratios(ratios: &[f32], divider_idx: usize, delta_ratio: f32, min_ratio: f32) -> Vec<f32> {
    let mut out = ratios.to_vec();
    if divider_idx + 1 >= out.len() {
        return out;
    }
    let pair_sum = out[divider_idx] + out[divider_idx + 1];
    let min_r = min_ratio.min(pair_sum * 0.45);
    let next_left = (out[divider_idx] + delta_ratio).clamp(min_r, (pair_sum - min_r).max(min_r));
    out[divider_idx] = next_left;
    out[divider_idx + 1] = (pair_sum - next_left).max(min_r);
    out
}

#[derive(IntoElement)]
pub struct MultiSplitPane {
    id: ElementId,
    panes: Vec<AnyElement>,
    ratios: Vec<f32>,
    min_ratio: f32,
    on_resize: Option<MultiResizeHandler>,
}

impl MultiSplitPane {
    pub fn new(
        id: impl Into<ElementId>,
        panes: impl IntoIterator<Item = AnyElement>,
        ratios: Vec<f32>,
    ) -> Self {
        let panes: Vec<AnyElement> = panes.into_iter().collect();
        let norm = if ratios.len() == panes.len() && !panes.is_empty() {
            let clean: Vec<f32> = ratios
                .into_iter()
                .map(|r| if r.is_finite() { r.max(0.05) } else { 1.0 })
                .collect();
            let sum: f32 = clean.iter().sum();
            clean.into_iter().map(|r| r / sum.max(1e-4)).collect()
        } else if !panes.is_empty() {
            vec![1.0 / panes.len() as f32; panes.len()]
        } else {
            Vec::new()
        };
        Self {
            id: id.into(),
            panes,
            ratios: norm,
            min_ratio: 0.12,
            on_resize: None,
        }
    }

    pub fn min_ratio(mut self, ratio: f32) -> Self {
        self.min_ratio = ratio.clamp(0.05, 0.4);
        self
    }

    pub fn on_resize(
        mut self,
        handler: impl Fn(Vec<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MultiSplitPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let accent = tokens.control.accent;
        let line_idle = tokens.border.hairline;

        let drag_state = window.use_keyed_state(
            ElementId::Name(format!("{}-ms-drag", self.id).into()),
            cx,
            |_, _| Option::<(usize, f32, Vec<f32>)>::None,
        );
        let active_div = drag_state.read(cx).as_ref().map(|(i, _, _)| *i);
        let ds_move = drag_state.clone();
        let ds_up = drag_state.clone();
        let on_resize = self.on_resize.clone();
        let min_ratio = self.min_ratio;
        let total = self.panes.len();

        let mut row = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let dm = ds_move.clone();
                        let cb = on_resize.clone();
                        let dividers_w = (total.saturating_sub(1) as f32) * 7.0;
                        let total_w = (f32::from(bounds.size.width) - dividers_w).max(1.0);
                        window.on_mouse_event(
                            move |event: &MouseMoveEvent, phase, window, cx| {
                                if phase != DispatchPhase::Capture {
                                    return;
                                }
                                let Some((div_idx, start_x, start_ratios)) = dm.read(cx).clone()
                                else {
                                    return;
                                };
                                cx.stop_propagation();
                                if event.pressed_button != Some(MouseButton::Left) {
                                    dm.update(cx, |s, cx| {
                                        *s = None;
                                        cx.notify();
                                    });
                                    window.refresh();
                                    return;
                                }
                                if let Some(handler) = cb.as_ref() {
                                    let delta_r = (f32::from(event.position.x) - start_x) / total_w;
                                    let next = adjust_pane_ratios(
                                        &start_ratios,
                                        div_idx,
                                        delta_r,
                                        min_ratio,
                                    );
                                    handler(next, window, cx);
                                }
                            },
                        );
                        let du = ds_up.clone();
                        window.on_mouse_event(
                            move |event: &MouseUpEvent, phase, window, cx| {
                                if phase == DispatchPhase::Capture
                                    && event.button == MouseButton::Left
                                    && du.read(cx).is_some()
                                {
                                    cx.stop_propagation();
                                    du.update(cx, |s, cx| {
                                        *s = None;
                                        cx.notify();
                                    });
                                    window.refresh();
                                }
                            },
                        );
                    },
                )
                .absolute()
                .inset_0(),
            );

        for (idx, pane) in self.panes.into_iter().enumerate() {
            let weight = self.ratios.get(idx).copied().unwrap_or(1.0);
            row = row.child(
                div()
                    .relative()
                    .flex_grow(weight)
                    .flex_shrink(1.0)
                    .flex_basis(px(0.0))
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(pane),
            );
            if idx + 1 < total {
                let is_drag = active_div == Some(idx);
                let ds_down = drag_state.clone();
                let start_ratios = self.ratios.clone();
                let grp = SharedString::from(format!("{}-msdiv-{}", self.id, idx));
                let grp_hov = grp.clone();
                row = row.child(
                    div()
                        .id(ElementId::Name(format!("{}-div-{}", self.id, idx).into()))
                        .relative()
                        .w(px(7.0))
                        .h_full()
                        .flex_shrink_0()
                        .cursor(CursorStyle::ResizeLeftRight)
                        .flex()
                        .items_center()
                        .justify_center()
                        .group(grp)
                        .child(
                            div()
                                .w(if is_drag { px(2.0) } else { hairline })
                                .h_full()
                                .bg(if is_drag { accent } else { line_idle })
                                .group_hover(grp_hov, move |s| s.w(px(2.0)).bg(accent)),
                        )
                        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                            let sx = f32::from(ev.position.x);
                            let sr = start_ratios.clone();
                            ds_down.update(cx, |s, cx| {
                                *s = Some((idx, sx, sr));
                                cx.notify();
                            });
                            window.refresh();
                            cx.stop_propagation();
                        }),
                );
            }
        }

        row
    }
}

#[cfg(test)]
mod tests {
    use super::adjust_pane_ratios;

    #[test]
    fn multi_split_preserves_total_weight_and_clamps_minimum() {
        let init = vec![0.25, 0.50, 0.25];
        let next = adjust_pane_ratios(&init, 0, 0.15, 0.12);
        let sum: f32 = next.iter().sum();
        assert!((sum - 1.0).abs() < 1e-4);
        assert!((next[0] - 0.40).abs() < 1e-4);
        assert!((next[1] - 0.35).abs() < 1e-4);

        let clamped = adjust_pane_ratios(&init, 0, -0.50, 0.12);
        assert!(clamped[0] >= 0.12 - 1e-4);
    }
}
