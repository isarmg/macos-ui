//! Apple macOS 27 `Tooltip` (`Tooltips` page: Light `#E7E7E7 @ 85-90%`, Dark `#262626 @ 80-88%`,
//! dual shadow `(0,0) r=2` + `(0,2) r=8`, `6pt` G⁴ continuous contour, `11pt` caption text).
//!
//! Can be rendered directly as an element (`Tooltip::new("...")`) or attached to any GPUI
//! interactive element via `.tooltip(Tooltip::builder("..."))`.

use gpui::{
    AnyView, App, AppContext, BoxShadow, Context, IntoElement, ParentElement, Pixels, Render,
    RenderOnce, SharedString, Styled, Window, div, point, px, rgba,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::continuous_layer;

#[derive(IntoElement, Clone)]
pub struct Tooltip {
    text: SharedString,
    shortcut: Option<SharedString>,
    max_width: Pixels,
}

impl Tooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            shortcut: None,
            max_width: px(280.0),
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Maximum tooltip width before wrapping so tooltips stay inside narrow viewports.
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = width;
        self
    }

    /// Returns a GPUI `.tooltip(...)` closure constructing a styled macOS 27 tooltip view.
    pub fn builder(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        move |_window, cx| {
            let t = text.clone();
            cx.new(move |_| TooltipView {
                text: t,
                shortcut: None,
            })
            .into()
        }
    }

    /// Returns a GPUI `.tooltip(...)` closure with both label and right-aligned shortcut hint.
    pub fn builder_with_shortcut(
        text: impl Into<SharedString>,
        shortcut: impl Into<SharedString>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        let shortcut = shortcut.into();
        move |_window, cx| {
            let t = text.clone();
            let s = shortcut.clone();
            cx.new(move |_| TooltipView {
                text: t,
                shortcut: Some(s),
            })
            .into()
        }
    }
}

struct TooltipView {
    text: SharedString,
    shortcut: Option<SharedString>,
}

impl Render for TooltipView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tip = Tooltip::new(self.text.clone());
        if let Some(sc) = self.shortcut.clone() {
            tip = tip.shortcut(sc);
        }
        tip.render(window, cx)
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.tooltip;
        let spec = tokens.corner(radius);
        let (bg, rim) = tokens.tooltip_surface();
        let shadows = vec![
            BoxShadow {
                color: gpui::Hsla::from(rgba(0x00000038)),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: gpui::Hsla::from(rgba(0x00000028)),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ];

        let mut row = div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .text_size(tokens.typography.caption)
            .text_color(tokens.text.primary)
            .child(self.text);

        if let Some(sc) = self.shortcut {
            row = row.child(
                div()
                    .text_size(tokens.typography.caption1)
                    .text_color(tokens.text.secondary)
                    .child(sc),
            );
        }

        let viewport_w = f32::from(window.viewport_size().width);
        let max_w = px(f32::from(self.max_width).min((viewport_w - 24.0).max(120.0)));

        let font = ui_platform::PlatformContext::global(cx).font_stack().ui_font();
        div()
            .relative()
            .font(font)
            .max_w(max_w)
            .px(px(7.0))
            .py(px(3.0))
            .rounded(radius)
            .shadow(shadows)
            .child(continuous_layer(spec, Some(bg), Some((rim, hairline)), None))
            .child(row)
    }
}
