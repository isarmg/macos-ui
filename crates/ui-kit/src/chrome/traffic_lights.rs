//! Pixel-accurate Apple HIG macOS Traffic Lights (`Close` / `Minimize` / `Zoom`).
//!
//! Specifications:
//! - Three `12×12pt` mathematically exact GPU vector circles spaced `8pt` apart (`20pt` center-to-center),
//!   snapped to exact integer physical pixels so they remain true circles (`rx == ry`) at 100% / 125% /
//!   150% / 200% DPI without quad-rounding oval distortion or inset-shadow flattening.
//! - Active colors: Close `#FF5F57`, Minimize `#FEBC2E`, Zoom `#28C840`, each with a
//!   1-physical-pixel circular hairline rim and restrained 135° top-left specular glint.
//! - Inactive window state: all three orbs converge to uniform muted gray, and restore to
//!   full color + glyphs simultaneously when the pointer hovers anywhere over the 3-orb group.
//! - Crisp GPU vector glyphs (`×`, `−`, and macOS opposing fullscreen triangles) rendered via
//!   `PathBuilder` centered at the exact circle center `(cx, cy)`.
//! - Each orb binds `WindowControlArea::{Close, Min, Max}` so hovering the green orb even
//!   supports native Windows 11 Snap Layouts when used in macOS-chrome mode.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, ElementId, Hitbox, HitboxBehavior, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, PathBuilder, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, WindowControlArea, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::build_circle_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrafficLightKind {
    Close,
    Minimize,
    Zoom,
}

type TrafficLightAction = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TrafficLights {
    scope_id: SharedString,
    control_size: crate::controls::ControlSize,
    window_controls: bool,
    on_close: Option<TrafficLightAction>,
    on_minimize: Option<TrafficLightAction>,
    on_zoom: Option<TrafficLightAction>,
}

impl Default for TrafficLights {
    fn default() -> Self {
        Self::new()
    }
}

impl TrafficLights {
    pub fn new() -> Self {
        Self {
            scope_id: SharedString::from("macos-traffic-lights"),
            control_size: crate::controls::ControlSize::Regular,
            window_controls: true,
            on_close: None,
            on_minimize: None,
            on_zoom: None,
        }
    }

    /// Scopes all orb `ElementId`s and group-hover names so multiple `TrafficLights` instances
    /// (e.g. a host window titlebar and an in-window `UtilityPanel`) never collide.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.scope_id = id.into();
        self
    }

    /// Adjusts orb diameter (e.g. `ControlSize::Small` for compact 10pt Utility Panel orbs).
    pub fn control_size(mut self, size: crate::controls::ControlSize) -> Self {
        self.control_size = size;
        self
    }

    /// Controls whether the orbs bind OS `WindowControlArea` and default host window actions
    /// (`remove_window`, `minimize_window`, `toggle_maximize`). Set to `false` for in-window
    /// panels or previews.
    pub fn window_controls(mut self, enabled: bool) -> Self {
        self.window_controls = enabled;
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn on_minimize(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_minimize = Some(Rc::new(handler));
        self
    }

    pub fn on_zoom(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TrafficLights {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let tl = tokens.traffic_lights;
        let is_active = tokens.activity.is_active();
        let grid = PhysicalPixelGrid::from_window(window);
        let stroke_w = grid.hairline();
        let orb_d = grid.snap_even(self.control_size.traffic_light_px());
        let gap = grid.snap(if f32::from(orb_d) <= 10.5 { px(6.0) } else { px(8.0) });
        let pad_l = grid.snap(px(12.0));
        let pad_r = grid.snap(px(10.0));

        let group_name = self.scope_id.clone();
        let group_id = ElementId::Name(format!("{}-group", self.scope_id).into());
        let close_id = ElementId::Name(format!("{}-close", self.scope_id).into());
        let min_id = ElementId::Name(format!("{}-minimize", self.scope_id).into());
        let zoom_id = ElementId::Name(format!("{}-zoom", self.scope_id).into());
        let group_hitbox: Rc<RefCell<Option<Hitbox>>> = Rc::new(RefCell::new(None));
        let group_hb_writer = group_hitbox.clone();
        let window_controls = self.window_controls;

        div()
            .id(group_id)
            .relative()
            .group(group_name.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(gap)
            .pl(pad_l)
            .pr(pad_r)
            .h_full()
            .flex_shrink_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            // Non-blocking group hitbox prepainted before the 3 orbs so hovering any orb
            // illuminates all 3 orbs + reveals all 3 glyphs simultaneously.
            .child(
                canvas(
                    move |bounds, window, _| {
                        let hb = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                        *group_hb_writer.borrow_mut() = Some(hb);
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(render_orb(
                close_id,
                TrafficLightKind::Close,
                window_controls.then_some(WindowControlArea::Close),
                window_controls,
                self.on_close,
                is_active,
                tl.close_bg,
                tl.close_border,
                tl.close_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                orb_d,
                stroke_w,
                group_name.clone(),
                group_hitbox.clone(),
            ))
            .child(render_orb(
                min_id,
                TrafficLightKind::Minimize,
                window_controls.then_some(WindowControlArea::Min),
                window_controls,
                self.on_minimize,
                is_active,
                tl.minimize_bg,
                tl.minimize_border,
                tl.minimize_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                orb_d,
                stroke_w,
                group_name.clone(),
                group_hitbox.clone(),
            ))
            .child(render_orb(
                zoom_id,
                TrafficLightKind::Zoom,
                window_controls.then_some(WindowControlArea::Max),
                window_controls,
                self.on_zoom,
                is_active,
                tl.zoom_bg,
                tl.zoom_border,
                tl.zoom_glyph,
                tl.inactive_bg,
                tl.inactive_border,
                orb_d,
                stroke_w,
                group_name,
                group_hitbox,
            ))
    }
}

#[allow(clippy::too_many_arguments)]
fn render_orb(
    id: ElementId,
    kind: TrafficLightKind,
    control_area: Option<WindowControlArea>,
    window_controls: bool,
    custom_action: Option<TrafficLightAction>,
    is_active: bool,
    active_bg: Hsla,
    active_border: Hsla,
    glyph_color: Hsla,
    inactive_bg: Hsla,
    inactive_border: Hsla,
    orb_d: Pixels,
    hairline: Pixels,
    group_name: SharedString,
    group_hitbox: Rc<RefCell<Option<Hitbox>>>,
) -> impl IntoElement {
    div()
        .id(id)
        .relative()
        .w(orb_d)
        .h(orb_d)
        .flex_shrink_0()
        .when_some(control_area, |el, area| el.window_control_area(area))
        // Keep GPUI hover/active repaint tracking engaged
        .group_hover(group_name, |s| s)
        .active(|s| s.opacity(0.82))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if let Some(ref handler) = custom_action {
                handler(window, cx);
            } else if window_controls {
                match kind {
                    TrafficLightKind::Close => window.remove_window(),
                    TrafficLightKind::Minimize => window.minimize_window(),
                    TrafficLightKind::Zoom => PlatformContext::global(cx).toggle_maximize(window),
                }
            }
        })
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let group_hovered = group_hitbox
                        .borrow()
                        .as_ref()
                        .is_some_and(|hb| hb.is_hovered(window));
                    let fill_color = if is_active || group_hovered {
                        active_bg
                    } else {
                        inactive_bg
                    };
                    let rim_color = if is_active || group_hovered {
                        active_border
                    } else {
                        inactive_border
                    };

                    // Snap center and equal radius strictly on the physical pixel grid so the orb
                    // is always a mathematically exact circle (`rx == ry`, zero subpixel squashing).
                    let scale = window.scale_factor();
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let d_phys = (w.min(h) * scale).floor().max(2.0);
                    let r = (d_phys * 0.5) / scale;
                    let cx_p = ((f32::from(bounds.origin.x) + w * 0.5) * scale).round() / scale;
                    let cy_p = ((f32::from(bounds.origin.y) + h * 0.5) * scale).round() / scale;
                    let sw = f32::from(hairline);

                    // 1. Exact Euclidean vector circle fill
                    if let Some(fill_path) = build_circle_path(cx_p, cy_p, r, None) {
                        window.paint_path(fill_path, fill_color);
                    }

                    // 2. Crisp 1-physical-pixel circular containment rim (zero inner glow)
                    if rim_color.a > 0.001
                        && let Some(rim_path) =
                            build_circle_path(cx_p, cy_p, (r - sw * 0.5).max(0.5), Some(hairline))
                    {
                        window.paint_path(rim_path, rim_color);
                    }

                    // 3. Centered crisp vector glyph on group hover
                    if group_hovered {
                        paint_glyph(kind, cx_p, cy_p, glyph_color, window);
                    }
                },
            )
            .size_full(),
        )
}

fn paint_glyph(kind: TrafficLightKind, cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    match kind {
        TrafficLightKind::Close => {
            let r = 2.55;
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
            let r = 3.05;
            let mut p = PathBuilder::stroke(px(1.3));
            p.move_to(point(px(cx - r), px(cy)));
            p.line_to(point(px(cx + r), px(cy)));
            if let Ok(path) = p.build() {
                window.paint_path(path, color);
            }
        }
        TrafficLightKind::Zoom => {
            // Iconic macOS opposing corner triangles (top-left & bottom-right)
            let o = 2.85;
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
}
