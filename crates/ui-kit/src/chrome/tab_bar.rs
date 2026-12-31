//! Apple macOS 27 Liquid Glass document `TabBar` (Safari / Finder / Xcode tab strip).
//!
//! Features:
//! - Full-capsule recessed glass track with floating G⁴ active tab (`135°+315°` specular rim + lift shadow)
//! - Auto-hiding physical-pixel vertical dividers between unselected tabs
//! - Crisp GPU vector close `×` button per tab + optional trailing `+` new-tab capsule button.

use std::rc::Rc;

use gpui::{
    App, AppContext, Context, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, PathBuilder, Render, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{
    ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid,
    RadiusScale,
};

use crate::surface::{
    continuous_layer, interactive_continuous_layer, interactive_glass_layer, liquid_glass_layer,
};

#[derive(Clone, Debug)]
struct TabDragPayload {
    bar_id: SharedString,
    from_index: usize,
    title: SharedString,
}

struct TabDragGhostView {
    title: SharedString,
}

impl Render for TabDragGhostView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        div()
            .px(px(10.0))
            .py(px(4.0))
            .rounded(px(8.0))
            .bg(tokens.surface.l2_elevated)
            .border_1()
            .border_color(tokens.control.accent)
            .text_size(tokens.typography.caption)
            .text_color(tokens.text.primary)
            .child(self.title.clone())
    }
}

/// Reorders a slice in-place by moving item `from` to index `to` (clamped).
pub fn reorder_slice<T>(items: &mut Vec<T>, from: usize, to: usize) {
    if from < items.len() && to < items.len() && from != to {
        let item = items.remove(from);
        items.insert(to, item);
    }
}

#[derive(Debug, Clone)]
pub struct TabBarItem {
    pub id: SharedString,
    pub title: SharedString,
    pub closable: bool,
}

impl TabBarItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            closable: true,
        }
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type CloseHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ReorderHandler = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    height: ControlHeight,
    tabs: Vec<TabBarItem>,
    active_id: SharedString,
    on_select: Option<SelectHandler>,
    on_close: Option<CloseHandler>,
    on_add: Option<AddHandler>,
    on_reorder: Option<ReorderHandler>,
}

impl TabBar {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: impl IntoIterator<Item = TabBarItem>,
        active_id: impl Into<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            height,
            tabs: tabs.into_iter().collect(),
            active_id: active_id.into(),
            on_select: None,
            on_close: None,
            on_add: None,
            on_reorder: None,
        }
    }

    /// Enables drag-and-drop tab reordering (`(from_index, to_index)`).
    pub fn on_reorder(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics=CapsuleMetrics::resolve(self.height,grid);
        let inset = grid.snap(metrics.height*0.08);
        let bar_h = metrics.enclosing_track_height(inset);
        let track_r = RadiusScale::capsule(bar_h);
        let tab_r = RadiusScale::concentric(track_r, inset);
        let track_spec = tokens.capsule_corner(bar_h);
        let tab_spec = tokens.concentric_capsule_corner(bar_h, inset);

        let total = self.tabs.len();
        let active_idx = self.tabs.iter().position(|t| t.id == self.active_id);
        let tab_ids: Vec<SharedString> = self.tabs.iter().map(|t| t.id.clone()).collect();
        let div_h = grid.snap(metrics.height * 0.45);
        let tab_shadow = tokens.glass.thumb_shadow.clone();
        let bar_key: SharedString = format!("{}", self.id).into();
        let accent_drop = tokens.control.accent;
        let on_key_select = self.on_select.clone();
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tab-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone();
        let focus_tokens = tokens.clone();

        let mut strip = div()
            .id(ElementId::Name(format!("{}-strip", self.id).into()))
            .track_focus(&focus_handle)
            .focus_visible(move |s| crate::focus::apply_focus_ring(s, &focus_tokens))
            .relative()
            .flex_1()
            .min_w_0()
            .h(bar_h)
            .p(inset)
            .rounded(track_r)
            .overflow_x_scroll()
            .flex()
            .flex_row()
            .items_center()
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if total == 0 {
                    return;
                }
                let next_idx = match ev.keystroke.key.as_str() {
                    "right" => Some(match active_idx {
                        Some(i) => (i + 1) % total,
                        None => 0,
                    }),
                    "left" => Some(match active_idx {
                        Some(i) => (i + total - 1) % total,
                        None => total - 1,
                    }),
                    _ => None,
                };
                if let (Some(n), Some(h)) = (next_idx, &on_key_select)
                    && let Some(id) = tab_ids.get(n)
                {
                    cx.stop_propagation();
                    h(id, window, cx);
                }
            })
            .child(continuous_layer(
                track_spec,
                Some(tokens.control.track_well),
                Some((tokens.border.subtle, hairline)),
                None,
            ));

        for (idx, tab) in self.tabs.into_iter().enumerate() {
            let is_active = tab.id == self.active_id;
            let tab_val = tab.id.clone();
            let close_val = tab.id.clone();
            let on_select = self.on_select.clone();
            let on_close = self.on_close.clone();
            let row_id = ElementId::Name(format!("{}-tab-{}", self.id, tab.id).into());
            let close_id = ElementId::Name(format!("{}-tab-x-{}", self.id, tab.id).into());
            let x_col = tokens.text.tertiary;
            let x_hov_bg = tokens.control.fill_ghost_active;

            let has_close = tab.closable && on_close.is_some();
            let pad_right = if has_close {
                grid.snap((metrics.height - metrics.icon_size) * 0.5)
            } else {
                metrics.padding
            };
            let drag_title = tab.title.clone();
            let mut tab_el = div()
                .id(row_id)
                .relative()
                .flex_1()
                .min_w(metrics.minimum_width(true,grid))
                .h_full()
                .pl(metrics.padding)
                .pr(pad_right)
                .rounded(tab_r)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .text_size(metrics.text_size)
                .line_height(metrics.line_height)
                .when(is_active, |el| {
                    el.text_color(tokens.text.primary)
                        .shadow(tab_shadow.clone())
                })
                .when(!is_active, |el| {
                    let pri = tokens.text.primary;
                    el.text_color(tokens.text.secondary)
                        .hover(move |s| s.text_color(pri))
                })
                .child(if is_active {
                    liquid_glass_layer(
                        tab_spec,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    )
                } else {
                    interactive_continuous_layer(
                        tab_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        false,
                        None,
                        None,
                    )
                })
                .child(div().relative().flex_1().min_w_0().truncate().child(tab.title))
                .when(tab.closable && on_close.is_some(), |el| {
                    let close_cb = on_close.clone();
                    let close_d = grid.snap_even(metrics.icon_size);
                    el.child(
                        div()
                            .id(close_id)
                            .relative()
                            .w(close_d)
                            .h(close_d)
                            .flex_shrink_0()
                            .rounded(close_d * 0.5)
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s)
                            .child(interactive_continuous_layer(
                                ContinuousCornerSpec::circle(close_d),
                                gpui::transparent_black(),
                                x_hov_bg,
                                false,
                                None,
                                None,
                            ))
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                if let Some(ref h) = close_cb {
                                    h(&close_val, window, cx);
                                }
                            })
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        let ox = f32::from(bounds.origin.x);
                                        let oy = f32::from(bounds.origin.y);
                                        let w = f32::from(bounds.size.width);
                                        let h = f32::from(bounds.size.height);
                                        let mut pb = PathBuilder::stroke(px(1.25));
                                        pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.22)));
                                        pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.78)));
                                        pb.move_to(point(px(ox + w * 0.78), px(oy + h * 0.22)));
                                        pb.line_to(point(px(ox + w * 0.22), px(oy + h * 0.78)));
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, x_col);
                                        }
                                    },
                                )
                                .w(metrics.icon_size*0.55)
                                .h(metrics.icon_size*0.55),
                            ),
                    )
                });

            if let Some(h) = on_select {
                tab_el = tab_el.on_click(move |_, window, cx| h(&tab_val, window, cx));
            }
            if let Some(ref reorder_cb) = self.on_reorder {
                let payload = TabDragPayload {
                    bar_id: bar_key.clone(),
                    from_index: idx,
                    title: drag_title,
                };
                let bar_match = bar_key.clone();
                let bar_over = bar_key.clone();
                let cb_drop = reorder_cb.clone();
                tab_el = tab_el
                    .on_drag(payload, |p, _, _, cx| {
                        let t = p.title.clone();
                        cx.new(move |_| TabDragGhostView { title: t })
                    })
                    .drag_over::<TabDragPayload>(move |style, p, _, _| {
                        if p.bar_id == bar_over && p.from_index != idx {
                            if p.from_index < idx {
                                style.border_r_2().border_color(accent_drop)
                            } else {
                                style.border_l_2().border_color(accent_drop)
                            }
                        } else {
                            style
                        }
                    })
                    .on_drop::<TabDragPayload>(move |p, window, cx| {
                        if p.bar_id == bar_match && p.from_index != idx {
                            cb_drop(p.from_index, idx, window, cx);
                        }
                    });
            }

            strip = strip.child(tab_el);

            if idx + 1 < total {
                let hide = active_idx == Some(idx) || active_idx == Some(idx + 1);
                strip = strip.child(
                    div()
                        .w(hairline)
                        .h(div_h)
                        .flex_shrink_0()
                        .bg(if hide {
                            gpui::transparent_black()
                        } else {
                            tokens.border.hairline
                        }),
                );
            }
        }

        let mut outer = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(strip);

        if let Some(on_add) = self.on_add {
            let add_id = ElementId::Name(format!("{}-add", self.id).into());
            let plus_color = tokens.text.secondary;
            let add_spec = tokens.corner(RadiusScale::capsule(bar_h));
            outer = outer.child(
                div()
                    .id(add_id)
                    .relative()
                    .w(bar_h)
                    .h(bar_h)
                    .flex_shrink_0()
                    .rounded(RadiusScale::capsule(bar_h))
                    .cursor_pointer()
                    .hover(|s| s)
                    .shadow(tokens.glass.platter_shadow.clone())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(interactive_glass_layer(
                        add_spec,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ))
                    .on_click(move |_, window, cx| on_add(window, cx))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let mut pb = PathBuilder::stroke(px(1.4));
                                pb.move_to(point(px(ox + w * 0.5), px(oy + h * 0.16)));
                                pb.line_to(point(px(ox + w * 0.5), px(oy + h * 0.84)));
                                pb.move_to(point(px(ox + w * 0.16), px(oy + h * 0.5)));
                                pb.line_to(point(px(ox + w * 0.84), px(oy + h * 0.5)));
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, plus_color);
                                }
                            },
                        )
                        .relative()
                        .w(metrics.icon_size*0.7)
                        .h(metrics.icon_size*0.7),
                    ),
            );
        }

        outer
    }
}
