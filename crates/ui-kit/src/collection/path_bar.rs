//! Apple Finder `PathBar` (compact clickable breadcrumb strip with GPU vector root drive icon
//! and G⁴ continuous hover pills).

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ControlHeight, PhysicalPixelGrid};

use crate::surface::{continuous_layer, interactive_continuous_layer};

type NavigateHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct PathBar {
    id: ElementId,
    height: ControlHeight,
    segments: Vec<SharedString>,
    on_navigate: Option<NavigateHandler>,
}

impl PathBar {
    pub fn new(
        id: impl Into<ElementId>,
        segments: impl IntoIterator<Item = impl Into<SharedString>>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            height,
            segments: segments.into_iter().map(Into::into).collect(),
            on_navigate: None,
        }
    }

    pub fn on_navigate(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_navigate = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PathBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);
        let pill_r = px((f32::from(radius) - 4.0).max(4.0));
        let pill_spec = tokens.corner(pill_r);
        let count = self.segments.len();
        let icon_color = tokens.text.tertiary;

        let mut row = div()
            .id(ElementId::Name(format!("{}-scroll", self.id).into()))
            .relative()
            .w_full()
            .overflow_x_scroll()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .text_size(self.height.font_size());

        for (idx, seg) in self.segments.into_iter().enumerate() {
            let is_leaf = idx + 1 == count;
            if idx > 0 {
                let chevron_color = tokens.text.tertiary;
                row = row.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let mut pb = PathBuilder::stroke(px(1.3));
                            pb.move_to(point(px(ox + w * 0.34), px(oy + h * 0.22)));
                            pb.line_to(point(px(ox + w * 0.66), px(oy + h * 0.50)));
                            pb.line_to(point(px(ox + w * 0.34), px(oy + h * 0.78)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, chevron_color);
                            }
                        },
                    )
                    .w(grid.snap(self.height.height()*0.36))
                    .h(grid.snap(self.height.height()*0.36))
                    .flex_shrink_0(),
                );
            }

            let seg_id = ElementId::Name(format!("{}-seg-{}", self.id, idx).into());
            let hover_bg = tokens.control.fill_ghost_hover;
            let on_nav = self.on_navigate.clone();
            let clickable = on_nav.is_some();

            let mut item = div()
                .id(seg_id)
                .relative()
                .flex_shrink_0()
                .whitespace_nowrap()
                .px(px(5.0))
                .py(grid.snap(self.height.height()*0.08))
                .rounded(pill_r)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .text_color(if is_leaf {
                    tokens.text.primary
                } else {
                    tokens.text.secondary
                })
                .font_weight(if is_leaf {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .when(clickable, |el| {
                    el.cursor_pointer().hover(|s| s).child(
                        interactive_continuous_layer(
                            pill_spec,
                            gpui::transparent_black(),
                            hover_bg,
                            false,
                            None,
                            None,
                        ),
                    )
                })
                .when(idx == 0, |el| {
                    el.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let mut pb = PathBuilder::stroke(px(1.2));
                                // Minimal Macintosh HD enclosure + indicator line
                                pb.move_to(point(px(ox + w * 0.14), px(oy + h * 0.24)));
                                pb.line_to(point(px(ox + w * 0.86), px(oy + h * 0.24)));
                                pb.line_to(point(px(ox + w * 0.86), px(oy + h * 0.78)));
                                pb.line_to(point(px(ox + w * 0.14), px(oy + h * 0.78)));
                                pb.close();
                                pb.move_to(point(px(ox + w * 0.24), px(oy + h * 0.60)));
                                pb.line_to(point(px(ox + w * 0.76), px(oy + h * 0.60)));
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, icon_color);
                                }
                            },
                        )
                        .relative()
                        .w(grid.snap(self.height.height()*0.44))
                        .h(grid.snap(self.height.height()*0.44))
                        .flex_shrink_0(),
                    )
                })
                .child(div().relative().child(seg));

            if let Some(h) = on_nav {
                item = item.on_click(move |_, window, cx| h(idx, window, cx));
            }
            row = row.child(item);
        }

        let bar_h = grid.snap(self.height.height());
        div()
            .relative()
            .w_full()
            .h(bar_h)
            .px(px(8.0))
            .rounded(radius)
            .overflow_hidden()
            .flex()
            .items_center()
            .child(continuous_layer(
                spec,
                Some(tokens.surface.l1_card),
                Some((tokens.border.subtle, hairline)),
                None,
            ))
            .child(row)
    }
}
