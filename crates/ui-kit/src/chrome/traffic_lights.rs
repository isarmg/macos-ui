//! Pixel-accurate Apple HIG macOS Traffic Lights (`Close` / `Minimize` / `Zoom`).
//!
//! Specifications:
//! - Three `12×12px` circular orbs spaced `8px` apart (`20px` center-to-center).
//! - Active colors: Close `#FF5F57`, Minimize `#FEBC2E`, Zoom `#28C840`, each with a
//!   1-physical-pixel hairline rim.
//! - Inactive window state: all three orbs converge to uniform muted gray, and restore to
//!   full color + glyphs simultaneously when the pointer hovers anywhere over the 3-orb group.
//! - Crisp GPU vector glyphs (`×`, `−`, and macOS opposing fullscreen triangles) rendered via
//!   `PathBuilder` so they stay razor-sharp at 100% / 125% / 150% / 200% DPI.
//! - Each orb binds `WindowControlArea::{Close, Min, Max}` so hovering the green orb even
//!   supports native Windows 11 Snap Layouts when used in macOS-chrome mode.

use gpui::{
    App, BoxShadow, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, PathBuilder,
    Pixels, RenderOnce, StatefulInteractiveElement, Styled, Window, WindowControlArea, canvas, div,
    point, px, rgba,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrafficLightKind {
    Close,
    Minimize,
    Zoom,
}

#[derive(IntoElement)]
pub struct TrafficLights;

impl Default for TrafficLights {
    fn default() -> Self {
        Self::new()
    }
}

impl TrafficLights {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for TrafficLights {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let tl = tokens.traffic_lights;
        let is_active = tokens.activity.is_active();
        let grid = PhysicalPixelGrid::from_window(window);
        let stroke_w = grid.hairline();

        let group_name = "macos-traffic-lights";

        div()
            .id("macos-traffic-lights-group")
            .group(group_name)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .pl(px(12.0))
            .pr(px(10.0))
            .h_full()
            .flex_shrink_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(render_orb(
                "tl-close",
                TrafficLightKind::Close,
                WindowControlArea::Close,
                is_active,
                tl.close_bg,
                tl.close_border,
                tl.close_active,
                tl.close_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                stroke_w,
                group_name,
            ))
            .child(render_orb(
                "tl-minimize",
                TrafficLightKind::Minimize,
                WindowControlArea::Min,
                is_active,
                tl.minimize_bg,
                tl.minimize_border,
                tl.minimize_active,
                tl.minimize_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                stroke_w,
                group_name,
            ))
            .child(render_orb(
                "tl-zoom",
                TrafficLightKind::Zoom,
                WindowControlArea::Max,
                is_active,
                tl.zoom_bg,
                tl.zoom_border,
                tl.zoom_active,
                tl.zoom_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                stroke_w,
                group_name,
            ))
    }
}

#[allow(clippy::too_many_arguments)]
fn render_orb(
    id: &'static str,
    kind: TrafficLightKind,
    control_area: WindowControlArea,
    is_active: bool,
    active_bg: Hsla,
    active_border: Hsla,
    pressed_bg: Hsla,
    glyph_color: Hsla,
    inactive_bg: Hsla,
    inactive_border: Hsla,
    hairline: Pixels,
    group_name: &'static str,
) -> impl IntoElement {
    let base_bg = if is_active { active_bg } else { inactive_bg };
    let base_border = if is_active {
        active_border
    } else {
        inactive_border
    };

    let inner_glint = BoxShadow {
        color: Hsla::from(rgba(0xFFFFFF4D)),
        offset: point(px(0.0), px(0.5)),
        blur_radius: px(0.5),
        spread_radius: px(0.0),
        inset: true,
    };

    div()
        .id(id)
        .relative()
        .w(px(12.0))
        .h(px(12.0))
        .rounded(px(999.0))
        .bg(base_bg)
        .border(hairline)
        .border_color(base_border)
        .shadow(vec![inner_glint])
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(control_area)
        // macOS signature: hovering ANY orb illuminates all three (even in Inactive state)
        .group_hover(group_name, move |s| {
            s.bg(active_bg).border_color(active_border)
        })
        .active(move |s| s.bg(pressed_bg))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, _| match kind {
            TrafficLightKind::Close => window.remove_window(),
            TrafficLightKind::Minimize => window.minimize_window(),
            TrafficLightKind::Zoom => window.zoom_window(),
        })
        .child(
            div()
                .size_full()
                .opacity(0.0)
                .group_hover(group_name, |s| s.opacity(1.0))
                .child(render_glyph_canvas(kind, glyph_color)),
        )
}

fn render_glyph_canvas(kind: TrafficLightKind, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.left()) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.top()) + f32::from(bounds.size.height) * 0.5;

            match kind {
                TrafficLightKind::Close => {
                    let r = 2.6;
                    let mut p = PathBuilder::stroke(px(1.25));
                    p.move_to(point(px(cx - r), px(cy - r)));
                    p.line_to(point(px(cx + r), px(cy + r)));
                    p.move_to(point(px(cx + r), px(cy - r)));
                    p.line_to(point(px(cx - r), px(cy + r)));
                    if let Ok(path) = p.build() {
                        window.paint_path(path, color);
                    }
                }
                TrafficLightKind::Minimize => {
                    let r = 3.1;
                    let mut p = PathBuilder::stroke(px(1.3));
                    p.move_to(point(px(cx - r), px(cy)));
                    p.line_to(point(px(cx + r), px(cy)));
                    if let Ok(path) = p.build() {
                        window.paint_path(path, color);
                    }
                }
                TrafficLightKind::Zoom => {
                    // Iconic macOS opposing corner triangles (top-left & bottom-right)
                    let o = 2.9;
                    let i = 0.65;
                    let mut top_left = PathBuilder::fill();
                    top_left.move_to(point(px(cx - o), px(cy - o)));
                    top_left.line_to(point(px(cx + i), px(cy - o)));
                    top_left.line_to(point(px(cx - o), px(cy + i)));
                    top_left.close();
                    if let Ok(path) = top_left.build() {
                        window.paint_path(path, color);
                    }

                    let mut bottom_right = PathBuilder::fill();
                    bottom_right.move_to(point(px(cx + o), px(cy + o)));
                    bottom_right.line_to(point(px(cx - i), px(cy + o)));
                    bottom_right.line_to(point(px(cx + o), px(cy - i)));
                    bottom_right.close();
                    if let Ok(path) = bottom_right.build() {
                        window.paint_path(path, color);
                    }
                }
            }
        },
    )
    .size_full()
}
