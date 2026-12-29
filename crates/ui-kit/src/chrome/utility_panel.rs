//! Apple macOS 27 `UtilityPanel` (`Windows` → `Utility Panel`).
//!
//! Compact floating inspector / HUD panel chrome with a `28pt` header bar, small-scale (`10pt`)
//! macOS Traffic Lights, centered title, 1 physical-pixel hairline divider, and L2 Hardware G⁴
//! elevated Liquid Glass surface.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::chrome::TrafficLights;
use crate::controls::{ControlSize, Separator};
use crate::surface::l2_elevated_panel;

#[derive(IntoElement)]
pub struct UtilityPanel {
    title: SharedString,
    width: Pixels,
    show_traffic_lights: bool,
    children: Vec<AnyElement>,
}

impl UtilityPanel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: px(280.0),
            show_traffic_lights: true,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn show_traffic_lights(mut self, show: bool) -> Self {
        self.show_traffic_lights = show;
        self
    }
}

impl ParentElement for UtilityPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for UtilityPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let header_h = grid.snap_even(px(28.0));

        let inner = div()
            .w(grid.snap(self.width))
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(header_h)
                    .flex()
                    .flex_row()
                    .items_center()
                    .when(self.show_traffic_lights, |bar| {
                        bar.child(TrafficLights::new().control_size(ControlSize::Small))
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pr(if self.show_traffic_lights {
                                px(48.0)
                            } else {
                                px(12.0)
                            })
                            .pl(if self.show_traffic_lights {
                                px(0.0)
                            } else {
                                px(12.0)
                            })
                            .text_center()
                            .truncate()
                            .text_size(tokens.typography.caption)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens.text.primary)
                            .child(self.title),
                    ),
            )
            .child(Separator::horizontal())
            .child(
                div()
                    .w_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .children(self.children),
            );

        l2_elevated_panel(&tokens, grid, tokens.radius.popover, inner)
    }
}
