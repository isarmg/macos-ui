//! Apple macOS 27 Liquid Glass document `TabBar` (Safari / Finder / Xcode tab strip).
//!
//! Features:
//! - Full-capsule recessed glass track with floating G⁴ active tab (`135°+315°` specular rim + lift shadow)
//! - Auto-hiding physical-pixel vertical dividers between unselected tabs
//! - Crisp GPU vector close `×` button per tab + optional trailing `+` new-tab capsule button.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ControlSize, PhysicalPixelGrid, RadiusScale};

use crate::surface::{continuous_layer, interactive_continuous_layer, liquid_glass_layer};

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

#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    tabs: Vec<TabBarItem>,
    active_id: SharedString,
    on_select: Option<SelectHandler>,
    on_close: Option<CloseHandler>,
    on_add: Option<AddHandler>,
}

impl TabBar {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: impl IntoIterator<Item = TabBarItem>,
        active_id: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            tabs: tabs.into_iter().collect(),
            active_id: active_id.into(),
            on_select: None,
            on_close: None,
            on_add: None,
        }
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
        let bar_h = grid.snap_even(ControlSize::Md.scaled_height(tokens.typography.scale));
        let inset = grid.snap(px(2.5));
        let track_r = RadiusScale::capsule(bar_h);
        let tab_r = RadiusScale::concentric(track_r, inset);
        let track_spec = tokens.capsule_corner(bar_h);
        let tab_spec = tokens.concentric_capsule_corner(bar_h, inset);

        let total = self.tabs.len();
        let active_idx = self.tabs.iter().position(|t| t.id == self.active_id);
        let ctl_scale = 1.0 + (tokens.typography.scale.factor() - 1.0) * 0.75;
        let div_h = grid.snap(px(13.0 * ctl_scale));
        let tab_shadow = tokens.glass.thumb_shadow.clone();

        let mut strip = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h(bar_h)
            .p(inset)
            .rounded(track_r)
            .flex()
            .flex_row()
            .items_center()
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
            let row_id = ElementId::Name(format!("{}-tab-{}", self.id, idx).into());
            let close_id = ElementId::Name(format!("{}-tab-x-{}", self.id, idx).into());
            let x_col = tokens.text.tertiary;
            let x_hov_bg = tokens.control.fill_ghost_active;

            let mut tab_el = div()
                .id(row_id)
                .relative()
                .flex_1()
                .min_w(px(72.0))
                .h_full()
                .px(px(10.0))
                .rounded(tab_r)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .text_size(tokens.typography.body_sm)
                .when(is_active, |el| {
                    el.text_color(tokens.text.primary)
                        .font_weight(FontWeight::MEDIUM)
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
                .child(div().relative().truncate().flex_1().child(tab.title))
                .when(tab.closable && on_close.is_some(), |el| {
                    let close_cb = on_close.clone();
                    el.child(
                        div()
                            .id(close_id)
                            .relative()
                            .w(px(15.0))
                            .h(px(15.0))
                            .flex_shrink_0()
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(move |s| s.bg(x_hov_bg))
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
                                .w(px(8.0))
                                .h(px(8.0)),
                            ),
                    )
                });

            if let Some(h) = on_select {
                tab_el = tab_el.on_click(move |_, window, cx| h(&tab_val, window, cx));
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
                    .shadow(tokens.glass.platter_shadow.clone())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(liquid_glass_layer(
                        add_spec,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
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
                        .w(px(11.0))
                        .h(px(11.0)),
                    ),
            );
        }

        outer
    }
}
