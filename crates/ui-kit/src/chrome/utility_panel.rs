//! Apple macOS 27 `UtilityPanel` (`Windows` → `Utility Panel`).
//!
//! Compact floating inspector / HUD panel chrome with a `28pt` header bar, small-scale (`10pt`)
//! macOS Traffic Lights, centered title, 1 physical-pixel hairline divider, and L2 Hardware G⁴
//! elevated Liquid Glass surface.

use std::rc::Rc;

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::chrome::TrafficLights;
use crate::controls::{ControlSize, Separator};
use crate::surface::l2_elevated_panel;

type PanelAction = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct UtilityPanel {
    id: Option<SharedString>,
    title: SharedString,
    width: Pixels,
    show_traffic_lights: bool,
    on_close: Option<PanelAction>,
    children: Vec<AnyElement>,
}

impl UtilityPanel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            title: title.into(),
            width: px(280.0),
            show_traffic_lights: true,
            on_close: None,
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn show_traffic_lights(mut self, show: bool) -> Self {
        self.show_traffic_lights = show;
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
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
        let panel_scope = self
            .id
            .unwrap_or_else(|| SharedString::from(format!("utility-panel-{}", self.title)));
        let on_close = self.on_close;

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
                        let mut tl = TrafficLights::new()
                            .id(panel_scope)
                            .control_size(ControlSize::Small)
                            .window_controls(false);
                        if let Some(close_cb) = on_close {
                            tl = tl.on_close(move |w, cx| close_cb(w, cx));
                        }
                        bar.child(tl)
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
