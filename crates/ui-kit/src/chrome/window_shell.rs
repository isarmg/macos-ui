//! Top-level `WindowShell` hosting the macOS 27 L0 frosted backdrop, typography font stack,
//! unified borderless titlebar slot, floating G⁴ sidebar slot, and L1 main content canvas
//! with progressive top scroll-edge softening.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use ui_platform::PlatformContext;
use ui_theme::ActiveThemeExt;

use crate::surface::scroll_edge_overlay;

#[derive(IntoElement)]
pub struct WindowShell {
    titlebar: Option<AnyElement>,
    sidebar: Option<AnyElement>,
    content: Option<AnyElement>,
    scroll_edge: bool,
}

impl Default for WindowShell {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowShell {
    pub fn new() -> Self {
        Self {
            titlebar: None,
            sidebar: None,
            content: None,
            scroll_edge: true,
        }
    }

    pub fn titlebar(mut self, titlebar: impl IntoElement) -> Self {
        self.titlebar = Some(titlebar.into_any_element());
        self
    }

    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Toggles the macOS 27 `.scrollEdgeEffectStyle(.soft)` progressive fade at the top of the content pane.
    pub fn scroll_edge(mut self, enabled: bool) -> Self {
        self.scroll_edge = enabled;
        self
    }
}

impl RenderOnce for WindowShell {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(tokens.surface.l0_backdrop)
            .text_color(tokens.text.primary)
            .font(fonts.ui_font())
            .text_size(tokens.typography.body)
            .when_some(self.titlebar, |this, tb| this.child(tb))
            // Main workspace split: floating L0 Liquid Glass sidebar + L1 solid content area
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .when_some(self.sidebar, |this, sb| this.child(sb))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .bg(tokens.surface.l1_content)
                            .when_some(self.content, |this, body| this.child(body))
                            .when(self.scroll_edge, |this| {
                                this.child(scroll_edge_overlay(&tokens, px(18.0)))
                            }),
                    ),
            )
    }
}
