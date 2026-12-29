//! Apple macOS 27 `GroupBox` (`Group Boxes` page: subtle `#000000 @ 3%` Light / `#FFFFFF @ 3%`
//! Dark translucent well with `10pt` G⁴ continuous corners, 1px hairline rim, and optional title).

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::continuous_layer;

#[derive(IntoElement)]
pub struct GroupBox {
    title: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Default for GroupBox {
    fn default() -> Self {
        Self::new()
    }
}

impl GroupBox {
    pub fn new() -> Self {
        Self {
            title: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl ParentElement for GroupBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GroupBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);
        let fill = tokens.group_box_fill();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .when_some(self.title, |this, title| {
                this.child(
                    div()
                        .px(px(4.0))
                        .text_size(tokens.typography.body_sm)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens.text.primary)
                        .child(title),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .p(px(12.0))
                    .rounded(radius)
                    .child(continuous_layer(
                        spec,
                        Some(fill),
                        Some((tokens.border.subtle, hairline)),
                        None,
                    ))
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .children(self.children),
                    ),
            )
    }
}
