//! Top-level `WindowShell` hosting the macOS 27 L0 frosted backdrop, typography font stack,
//! unified borderless titlebar slot, floating G⁴ sidebar slot, and L1 main content canvas
//! with progressive top scroll-edge softening.

use gpui::{
    AnyElement, App, AppContext, BorrowAppContext, Div, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, Styled, Window, WindowControlArea, div,
    prelude::FluentBuilder, px, rgba,
};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid, ThemeState, ThemeTokens};

use crate::surface::{ScrollEdgeStyle, continuous_layer, l0_backdrop, scroll_edge_overlay_styled};

/// Full-height native titlebar drag spacer that also toggles maximize on left double-click.
pub fn drag_spacer() -> Div {
    div()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
        .on_mouse_down(MouseButton::Left, |event, window, cx| {
            if event.click_count == 2 {
                PlatformContext::global(cx).toggle_maximize(window);
                cx.stop_propagation();
            }
        })
}

/// Returns `radius` when the host platform draws client-side G⁴ rounded frames and the window
/// is neither maximized nor fullscreen; returns `0px` otherwise.
pub fn effective_window_outer_radius(window: &Window, radius: Pixels, cx: &App) -> Pixels {
    if PlatformContext::global(cx).supports_client_rounded_frame()
        && !window.is_maximized()
        && !window.is_fullscreen()
    {
        radius
    } else {
        px(0.0)
    }
}

/// Synchronizes the OS-specific transparent frameless window chrome with the active `ThemeState`.
pub fn sync_window_custom_frame(window: &mut Window, cx: &mut App) {
    let is_dark = cx.theme_tokens().mode.is_dark();
    let is_active = cx.theme_tokens().activity.is_active();
    PlatformContext::global(cx).apply_transparent_custom_frame(window, is_dark, is_active);
    cx.update_global::<ThemeState, _>(|theme, cx| {
        theme.set_backdrop_translucent(false, cx);
    });
}

/// Calibrated single-physical-pixel outer window contour hairline for frameless G⁴ windows.
pub fn outer_window_border_stroke(tokens: &ThemeTokens, hairline: Pixels) -> (Hsla, Pixels) {
    let color = match (tokens.mode.is_dark(), tokens.activity.is_active()) {
        (false, true) => Hsla::from(rgba(0x00000020)),
        (false, false) => Hsla::from(rgba(0x00000016)),
        (true, true) => Hsla::from(rgba(0xFFFFFF1C)),
        (true, false) => Hsla::from(rgba(0xFFFFFF12)),
    };
    (color, hairline)
}

/// Reusable frameless Hardware G⁴ (`26pt` unmaximized / `0pt` maximized) outer window frame
/// with clipped interior surface and single crisp physical-pixel outer hairline.
///
/// Eliminates boilerplate window-contour plumbing in consumer desktop apps.
#[derive(IntoElement)]
pub struct MacWindowFrame {
    outer_radius: Pixels,
    maximized: bool,
    children: Vec<AnyElement>,
}

impl Default for MacWindowFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl MacWindowFrame {
    pub fn new() -> Self {
        Self {
            outer_radius: px(26.0),
            maximized: false,
            children: Vec::new(),
        }
    }

    pub fn outer_radius(mut self, radius: Pixels) -> Self {
        self.outer_radius = radius;
        self
    }

    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for MacWindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();
        let radius = if self.maximized {
            px(0.0)
        } else {
            effective_window_outer_radius(window, self.outer_radius, cx)
        };
        let outer_spec = tokens.corner(radius);
        let mut frame = div()
            .relative()
            .size_full()
            .rounded(radius)
            .overflow_hidden()
            .font(fonts.ui_font())
            .text_size(tokens.typography.body)
            .text_color(tokens.text.primary)
            .child(continuous_layer(
                outer_spec,
                Some(tokens.surface.l1_content),
                None,
                None,
            ));

        for ch in self.children {
            frame = frame.child(ch);
        }

        if f32::from(radius) > 0.0 {
            frame = frame.child(continuous_layer(
                outer_spec,
                None,
                Some((tokens.border.hairline, hairline)),
                None,
            ));
        }

        frame
    }
}

/// Configuration for one-line frameless Hardware G⁴ window creation via [`open_mac_window`].
#[derive(Debug, Clone)]
pub struct MacWindowConfig {
    pub width: Pixels,
    pub height: Pixels,
    pub min_width: Pixels,
    pub min_height: Pixels,
    pub title: gpui::SharedString,
}

impl Default for MacWindowConfig {
    fn default() -> Self {
        Self {
            width: px(1120.0),
            height: px(740.0),
            min_width: px(760.0),
            min_height: px(520.0),
            title: "macOS UI".into(),
        }
    }
}

/// Opens a centered, transparent, frameless macOS 27 Hardware G⁴ window wrapped in
/// `gpui_base::Root` (enabling `Modal`, `Popover`, `DatePicker`, `MultiSelect`, etc.)
/// and automatically installs the OS-specific transparent custom frame.
pub fn open_mac_window<V: gpui::Render + 'static>(
    config: MacWindowConfig,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
) -> gpui::Task<gpui::Result<gpui::WindowHandle<gpui_base::Root>>> {
    let bounds = gpui::Bounds::centered(None, gpui::size(config.width, config.height), cx);
    let platform = PlatformContext::global(cx);
    let titlebar = platform.titlebar_options(Some(config.title.as_ref()));
    let options = gpui::WindowOptions {
        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
        window_min_size: Some(gpui::size(config.min_width, config.min_height)),
        window_background: platform.preferred_window_background(),
        titlebar: Some(titlebar),
        window_decorations: platform
            .supports_client_rounded_frame()
            .then_some(gpui::WindowDecorations::Client),
        ..Default::default()
    };
    cx.open_window(options, move |window, cx| {
        let is_dark = cx.theme_tokens().mode.is_dark();
        let is_active = window.is_window_active();
        PlatformContext::global(cx).apply_transparent_custom_frame(window, is_dark, is_active);
        let view = cx.new(|cx| build(window, cx));
        cx.new(|cx| gpui_base::Root::new(view, window, cx))
    })
}

#[derive(IntoElement)]
pub struct WindowShell {
    titlebar: Option<AnyElement>,
    sidebar: Option<AnyElement>,
    content: Option<AnyElement>,
    scroll_edge: bool,
    scroll_edge_style: ScrollEdgeStyle,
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
            scroll_edge: false,
            scroll_edge_style: ScrollEdgeStyle::Soft,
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

    /// Toggles the macOS 27 `.scrollEdgeEffectStyle(...)` edge treatment at the top of the content pane.
    pub fn scroll_edge(mut self, enabled: bool) -> Self {
        self.scroll_edge = enabled;
        self
    }

    /// Selects Apple 27 `ScrollEdgeStyle::Soft` (gradient fade) or `ScrollEdgeStyle::Hard` (hairline bar).
    pub fn scroll_edge_style(mut self, style: ScrollEdgeStyle) -> Self {
        self.scroll_edge_style = style;
        self
    }
}

impl RenderOnce for WindowShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let hairline = PhysicalPixelGrid::from_window(window).hairline();
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();
        let scroll_edge_style = self.scroll_edge_style;

        l0_backdrop(&tokens)
            .size_full()
            .flex()
            .flex_col()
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
                                this.child(scroll_edge_overlay_styled(
                                    &tokens,
                                    px(18.0),
                                    scroll_edge_style,
                                    hairline,
                                ))
                            }),
                    ),
            )
    }
}
