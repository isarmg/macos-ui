//! OS-neutral custom transparent `Titlebar`.
//!
//! Consumes `TitlebarInsets` from `ui-platform` so:
//! - On Windows 11, renders crisp trailing 46px Min / Max (Snap Layouts) / Close controls
//!   bound to GPUI `WindowControlArea::{Min, Max, Close}` with `WindowControlArea::Drag`
//!   spanning the open caption region.
//! - On macOS (Phase 2), automatically reserves `leading = 78px` for native traffic lights
//!   and hides custom trailing controls without touching a single line here.

use gpui::{
    AnyElement, App, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    PathBuilder, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    WindowControlArea, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid, ThemeTokens};

use crate::chrome::TrafficLights;

/// Selects which window control style the titlebar presents (strictly OS-agnostic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowControlsStyle {
    /// Follows `PlatformAdapter::titlebar_insets` (Windows 11 trailing 3×46px; macOS native leading).
    #[default]
    PlatformDefault,
    /// Renders custom Apple HIG macOS traffic lights (`12×12px` red/yellow/green) on the leading edge.
    MacosTrafficLights,
    /// Renders Windows 11 `3×46px` Min/Max(Snap Layouts)/Close controls on the trailing edge.
    Windows11,
}

#[derive(IntoElement)]
pub struct Titlebar {
    title: Option<SharedString>,
    controls_style: WindowControlsStyle,
    leading: Vec<AnyElement>,
    center: Option<AnyElement>,
    trailing: Vec<AnyElement>,
}

impl Default for Titlebar {
    fn default() -> Self {
        Self::new()
    }
}

impl Titlebar {
    pub fn new() -> Self {
        Self {
            title: None,
            controls_style: WindowControlsStyle::PlatformDefault,
            leading: Vec::new(),
            center: None,
            trailing: Vec::new(),
        }
    }

    pub fn controls_style(mut self, style: WindowControlsStyle) -> Self {
        self.controls_style = style;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn leading_child(mut self, child: impl IntoElement) -> Self {
        self.leading.push(child.into_any_element());
        self
    }

    pub fn center_child(mut self, child: impl IntoElement) -> Self {
        self.center = Some(child.into_any_element());
        self
    }

    pub fn trailing_child(mut self, child: impl IntoElement) -> Self {
        self.trailing.push(child.into_any_element());
        self
    }
}

impl RenderOnce for Titlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let platform = PlatformContext::global(cx);
        let is_maximized = window.is_maximized();
        let is_fullscreen = window.is_fullscreen();
        let insets = platform.titlebar_insets(is_maximized, is_fullscreen);
        let grid = PhysicalPixelGrid::from_window(window);

        let height = grid.snap(insets.height);
        let (show_custom_traffic_lights, show_win11_controls, leading_inset, trailing_pad) =
            match self.controls_style {
                WindowControlsStyle::PlatformDefault => (
                    false,
                    insets.render_custom_window_controls,
                    insets.leading,
                    if insets.render_custom_window_controls {
                        tokens.spacing.sm
                    } else {
                        insets.trailing
                    },
                ),
                WindowControlsStyle::MacosTrafficLights => {
                    // On macOS native host (render_custom_window_controls == false), native traffic
                    // lights already occupy `insets.leading`; otherwise render our custom TrafficLights.
                    if !insets.render_custom_window_controls {
                        (false, false, insets.leading, insets.trailing)
                    } else {
                        (true, false, px(0.0), px(10.0))
                    }
                }
                WindowControlsStyle::Windows11 => (false, true, px(10.0), tokens.spacing.sm),
            };

        div()
            .id("ui-kit-titlebar")
            .w_full()
            .h(height)
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .bg(tokens.surface.l0_titlebar_tint)
            // Leading macOS traffic lights OR platform safe-area inset
            .when(show_custom_traffic_lights, |this| {
                this.child(TrafficLights::new())
            })
            .when(!show_custom_traffic_lights, |this| {
                this.child(drag_region().w(leading_inset).flex_shrink_0())
            })
            // Leading controls + optional title
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing.sm)
                    .h_full()
                    .children(self.leading)
                    .when_some(self.title, |this, title| {
                        this.child(
                            drag_region()
                                .flex()
                                .items_center()
                                .text_size(tokens.typography.body)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tokens.text.titlebar)
                                .child(title),
                        )
                    }),
            )
            // Flexible drag spacer + centered toolbar slot
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(drag_region().flex_1())
                    .when_some(self.center, |this, center| this.child(center))
                    .child(drag_region().flex_1()),
            )
            // Trailing toolbar slot
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing.xs)
                    .pr(trailing_pad)
                    .children(self.trailing),
            )
            // Platform-directed custom window controls (Windows 11 Min / Max-SnapLayouts / Close)
            .when(show_win11_controls, |this| {
                this.child(render_window_controls(&tokens, grid, height, is_maximized))
            })
    }
}

// GPUI resolves the first matching window control hitbox. Never overlap the native
// caption hitbox with a toolbar button or the Windows Snap Layouts target.
fn drag_region() -> gpui::Div {
    div()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
        .on_mouse_down(MouseButton::Left, |event, window, cx| {
            if event.click_count == 2 {
                window.zoom_window();
                cx.stop_propagation();
            }
        })
}

fn render_window_controls(
    tokens: &ThemeTokens,
    grid: PhysicalPixelGrid,
    titlebar_height: gpui::Pixels,
    is_maximized: bool,
) -> impl IntoElement {
    let stroke = grid.hairline();
    let close_half_y = px(((f32::from(titlebar_height) - 10.0) * 0.5).max(0.0));
    let icon_color = tokens.text.titlebar;
    let hover_bg = tokens.control.fill_ghost_hover;
    let active_bg = tokens.control.fill_ghost_active;
    let close_hover = tokens.control.window_close_hover;
    let close_active = tokens.control.window_close_active;
    let on_close_hover = tokens.text.on_accent;

    div()
        .h_full()
        .flex()
        .flex_row()
        .flex_shrink_0()
        // Minimize button (physical-pixel GPU vector dash)
        .child(
            div()
                .id("win-ctrl-minimize")
                .w(px(46.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .window_control_area(WindowControlArea::Min)
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(active_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, window, _| window.minimize_window())
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let ox = f32::from(bounds.origin.x);
                            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
                            let w = f32::from(bounds.size.width);
                            let mut pb = PathBuilder::stroke(stroke);
                            pb.move_to(point(px(ox), px(cy)));
                            pb.line_to(point(px(ox + w), px(cy)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, icon_color);
                            }
                        },
                    )
                    .w(px(10.0))
                    .h(px(10.0)),
                ),
        )
        // Maximize / Restore button — `WindowControlArea::Max` enables native Win11 Snap Layouts!
        .child(
            div()
                .id("win-ctrl-maximize")
                .w(px(46.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .window_control_area(WindowControlArea::Max)
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(active_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, window, _| window.zoom_window())
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let mut pb = PathBuilder::stroke(stroke);
                            if is_maximized {
                                // Front square (bottom-left 8×8)
                                pb.move_to(point(px(ox + 0.5), px(oy + 2.5)));
                                pb.line_to(point(px(ox + w - 2.5), px(oy + 2.5)));
                                pb.line_to(point(px(ox + w - 2.5), px(oy + h - 0.5)));
                                pb.line_to(point(px(ox + 0.5), px(oy + h - 0.5)));
                                pb.close();
                                // Back L-corner (top-right offset by 2px)
                                pb.move_to(point(px(ox + 2.5), px(oy + 2.5)));
                                pb.line_to(point(px(ox + 2.5), px(oy + 0.5)));
                                pb.line_to(point(px(ox + w - 0.5), px(oy + 0.5)));
                                pb.line_to(point(px(ox + w - 0.5), px(oy + h - 2.5)));
                                pb.line_to(point(px(ox + w - 2.5), px(oy + h - 2.5)));
                            } else {
                                pb.move_to(point(px(ox + 0.5), px(oy + 0.5)));
                                pb.line_to(point(px(ox + w - 0.5), px(oy + 0.5)));
                                pb.line_to(point(px(ox + w - 0.5), px(oy + h - 0.5)));
                                pb.line_to(point(px(ox + 0.5), px(oy + h - 0.5)));
                                pb.close();
                            }
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, icon_color);
                            }
                        },
                    )
                    .w(px(10.0))
                    .h(px(10.0)),
                ),
        )
        // Close button (crisp physical-pixel GPU vector cross)
        .child(
            div()
                .id("win-ctrl-close")
                .w(px(46.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .window_control_area(WindowControlArea::Close)
                .hover(move |s| s.bg(close_hover))
                .active(move |s| s.bg(close_active))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, window, _| window.remove_window())
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let mouse = window.mouse_position();
                            let hovered = mouse.x >= bounds.left() - px(18.0)
                                && mouse.x <= bounds.right() + px(18.0)
                                && mouse.y >= bounds.top() - close_half_y
                                && mouse.y <= bounds.bottom() + close_half_y;
                            let col = if hovered { on_close_hover } else { icon_color };
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let mut pb = PathBuilder::stroke(stroke);
                            pb.move_to(point(px(ox + 0.5), px(oy + 0.5)));
                            pb.line_to(point(px(ox + w - 0.5), px(oy + h - 0.5)));
                            pb.move_to(point(px(ox + w - 0.5), px(oy + 0.5)));
                            pb.line_to(point(px(ox + 0.5), px(oy + h - 0.5)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, col);
                            }
                        },
                    )
                    .w(px(10.0))
                    .h(px(10.0)),
                ),
        )
}
