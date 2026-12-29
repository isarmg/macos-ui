//! L2 elevated `Popover` backed by `gpui_base::Popover`.
//!
//! Reuses `gpui-base` anchored positioning, viewport collision flipping, outside-click
//! dismissal, Escape key handling, and focus capture/restoration, presented with
//! `surface::l2_elevated_panel` (dual shadow + 1px inner micro-highlight + concentric radius),
//! optional Apple macOS 27 directional pointer arrow / beak (`.arrow(true)`), and 150ms
//! restrained entrance motion, with automatic viewport boundary clamping.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, Bounds, Context, ElementId, FocusHandle,
    IntoElement, ParentElement, PathBuilder, Pixels, RenderOnce, Styled, Window, canvas, div,
    point, px, size,
};
use gpui_base::{PopoverState, Selectable};
use ui_theme::{ActiveThemeExt, MotionCurve, PhysicalPixelGrid};

use crate::surface::l2_elevated_panel;

pub use gpui::Anchor as PopoverAnchor;

type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type ContentBuilder = Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverSurfaceStyle {
    /// Anchored Popover (`16pt` outer radius; pair with `6pt` padding → `10pt` inner highlights).
    #[default]
    Popover,
    /// Context / Dropdown Menu (`14pt` outer radius; pair with `5pt` padding → `9pt` menu rows).
    Menu,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ArrowEdge {
    Top(f32),
    Bottom(f32),
    Left(f32),
    Right(f32),
}

/// Resolves which edge of the popup faces the trigger and the local offset along that edge.
fn resolve_arrow_edge(popup: Bounds<Pixels>, trigger: Bounds<Pixels>) -> Option<ArrowEdge> {
    let p_left = f32::from(popup.left());
    let p_right = f32::from(popup.right());
    let p_top = f32::from(popup.top());
    let p_bot = f32::from(popup.bottom());
    let p_w = (p_right - p_left).max(1.0);
    let p_h = (p_bot - p_top).max(1.0);

    let t_cx = f32::from(trigger.left()) + f32::from(trigger.size.width) * 0.5;
    let t_cy = f32::from(trigger.top()) + f32::from(trigger.size.height) * 0.5;

    let clamp_x = (t_cx - p_left).clamp(18.0, (p_w - 18.0).max(18.0));
    let clamp_y = (t_cy - p_top).clamp(18.0, (p_h - 18.0).max(18.0));

    if p_top >= f32::from(trigger.bottom()) - 4.0 {
        Some(ArrowEdge::Top(clamp_x))
    } else if p_bot <= f32::from(trigger.top()) + 4.0 {
        Some(ArrowEdge::Bottom(clamp_x))
    } else if p_left >= f32::from(trigger.right()) - 4.0 {
        Some(ArrowEdge::Left(clamp_y))
    } else if p_right <= f32::from(trigger.left()) + 4.0 {
        Some(ArrowEdge::Right(clamp_y))
    } else {
        Some(ArrowEdge::Top(clamp_x))
    }
}

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    anchor: Anchor,
    offset: Pixels,
    boundary: Option<Bounds<Pixels>>,
    viewport_margin: Pixels,
    arrow: bool,
    surface_style: PopoverSurfaceStyle,
    tracked_focus: Option<FocusHandle>,
    trigger: Option<TriggerBuilder>,
    content: Option<ContentBuilder>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::BottomLeft,
            offset: px(6.0),
            boundary: None,
            viewport_margin: px(10.0),
            arrow: false,
            surface_style: PopoverSurfaceStyle::Popover,
            tracked_focus: None,
            trigger: None,
            content: None,
        }
    }

    /// Uses Apple HIG `Menu` corner metrics (`14pt` outer radius for compact dropdown/context menus).
    pub fn menu_style(mut self) -> Self {
        self.surface_style = PopoverSurfaceStyle::Menu;
        self
    }

    /// Renders an Apple macOS 27 directional pointer beak pointing toward the trigger element,
    /// automatically flipping sides when the popover flips at viewport edges.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        if arrow && self.offset < px(9.0) {
            self.offset = px(9.0);
        }
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// Restricts collision flipping & clamping to a custom window-space boundary rectangle.
    /// Defaults to the full viewport inset by `viewport_margin`.
    pub fn boundary(mut self, boundary: Bounds<Pixels>) -> Self {
        self.boundary = Some(boundary);
        self
    }

    /// Safe clearance kept between the floating panel and every window edge (`10px` default).
    pub fn viewport_margin(mut self, margin: Pixels) -> Self {
        self.viewport_margin = margin.max(px(0.0));
        self
    }

    /// Move focus to a caller-owned content control on opening; restore the
    /// previous focus on dismissal through the platform interaction base.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.tracked_focus = Some(focus.clone());
        self
    }

    pub fn trigger<T: Selectable + IntoElement + 'static>(mut self, trigger: T) -> Self {
        self.trigger = Some(Box::new(move |is_open, _, _| {
            let open = trigger.is_open();
            trigger.open(open || is_open).into_any_element()
        }));
        self
    }

    /// Custom trigger builder receiving the live `is_open` state (e.g. `ColorWell` Selected bezel).
    pub fn trigger_with<F, E>(mut self, build: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(bool, &Window, &App) -> E + 'static,
    {
        self.trigger = Some(Box::new(move |is_open, window, cx| {
            build(is_open, window, cx).into_any_element()
        }));
        self
    }

    pub fn content<F, E>(mut self, build: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            build(state, window, cx).into_any_element()
        }));
        self
    }
}

/// Computes the safe inset viewport boundary rectangle used for collision flipping & clamping.
pub(crate) fn safe_viewport_boundary(
    viewport: gpui::Size<Pixels>,
    margin: Pixels,
) -> Bounds<Pixels> {
    let m = f32::from(margin).max(0.0);
    let w = (f32::from(viewport.width) - m * 2.0).max(1.0);
    let h = (f32::from(viewport.height) - m * 2.0).max(1.0);
    Bounds {
        origin: point(px(m), px(m)),
        size: size(px(w), px(h)),
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id_for_anim = self.id.clone();
        let viewport = window.viewport_size();
        let boundary = self
            .boundary
            .unwrap_or_else(|| safe_viewport_boundary(viewport, self.viewport_margin));

        let show_arrow = self.arrow;
        let arrow_edge: Rc<Cell<Option<ArrowEdge>>> = Rc::new(Cell::new(None));
        let arrow_writer = arrow_edge.clone();

        let mut pop = gpui_base::Popover::new(self.id)
            .anchor(self.anchor)
            .offset(self.offset)
            .boundary(boundary);

        if show_arrow {
            pop = pop.on_position(move |resolved, trigger_bounds| {
                arrow_writer.set(resolve_arrow_edge(resolved.bounds, trigger_bounds));
            });
        }

        if let Some(focus) = self.tracked_focus {
            pop = pop.track_focus(&focus);
        }

        if let Some(trigger) = self.trigger {
            pop = pop.trigger_with(trigger);
        }

        let surface_style = self.surface_style;
        let max_panel_h = px((f32::from(boundary.size.height) - 8.0).max(80.0));
        let max_panel_w = px((f32::from(boundary.size.width) - 8.0).max(120.0));
        if let Some(build_content) = self.content {
            pop = pop.content(move |state, window, cx| {
                let mut tokens = cx.theme_tokens().clone();
                if surface_style == PopoverSurfaceStyle::Menu {
                    tokens.surface.l2_elevated.a = 1.0;
                }
                let grid = PhysicalPixelGrid::from_window(window);
                let hairline = grid.hairline();
                let body = div()
                    .max_w(max_panel_w)
                    .max_h(max_panel_h)
                    .child(build_content(state, window, cx));
                let outer_radius = match surface_style {
                    PopoverSurfaceStyle::Popover => tokens.radius.popover,
                    PopoverSurfaceStyle::Menu => tokens.radius.menu,
                };
                let mut panel = l2_elevated_panel(&tokens, grid, outer_radius, body);

                if show_arrow {
                    let fill_col = tokens.surface.l2_elevated;
                    let rim_col = tokens.surface.l2_outer_hairline;
                    let arrow_reader = arrow_edge.clone();
                    panel = panel.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let Some(edge) = arrow_reader.get() else {
                                    return;
                                };
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let half_base = 8.0_f32;
                                let depth = 7.0_f32;

                                let (p0, tip, p1) = match edge {
                                    ArrowEdge::Top(x) => (
                                        point(px(ox + x - half_base), px(oy + 0.5)),
                                        point(px(ox + x), px(oy - depth)),
                                        point(px(ox + x + half_base), px(oy + 0.5)),
                                    ),
                                    ArrowEdge::Bottom(x) => (
                                        point(px(ox + x - half_base), px(oy + h - 0.5)),
                                        point(px(ox + x), px(oy + h + depth)),
                                        point(px(ox + x + half_base), px(oy + h - 0.5)),
                                    ),
                                    ArrowEdge::Left(y) => (
                                        point(px(ox + 0.5), px(oy + y - half_base)),
                                        point(px(ox - depth), px(oy + y)),
                                        point(px(ox + 0.5), px(oy + y + half_base)),
                                    ),
                                    ArrowEdge::Right(y) => (
                                        point(px(ox + w - 0.5), px(oy + y - half_base)),
                                        point(px(ox + w + depth), px(oy + y)),
                                        point(px(ox + w - 0.5), px(oy + y + half_base)),
                                    ),
                                };

                                let mut fill_pb = PathBuilder::fill();
                                fill_pb.move_to(p0);
                                fill_pb.line_to(tip);
                                fill_pb.line_to(p1);
                                fill_pb.close();
                                if let Ok(path) = fill_pb.build() {
                                    window.paint_path(path, fill_col);
                                }

                                let mut rim_pb = PathBuilder::stroke(hairline);
                                rim_pb.move_to(p0);
                                rim_pb.line_to(tip);
                                rim_pb.line_to(p1);
                                if let Ok(path) = rim_pb.build() {
                                    window.paint_path(path, rim_col);
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    );
                }

                if tokens.motion.reduced {
                    panel.into_any_element()
                } else {
                    let anim_id = ElementId::Name(format!("{}-pop-reveal", id_for_anim).into());
                    div()
                        .child(panel)
                        .with_animation(
                            anim_id,
                            Animation::new(tokens.motion.standard)
                                .with_easing(MotionCurve::eval_ease_out),
                            |el, delta| el.opacity(delta),
                        )
                        .into_any_element()
                }
            });
        }

        pop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_viewport_boundary_insets_evenly() {
        let b = safe_viewport_boundary(size(px(1200.0), px(800.0)), px(10.0));
        assert_eq!(b.origin, point(px(10.0), px(10.0)));
        assert_eq!(b.size, size(px(1180.0), px(780.0)));
    }

    #[test]
    fn arrow_edge_tracks_popup_side_relative_to_trigger() {
        let trigger = Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(80.0), px(28.0)),
        };
        let below = Bounds {
            origin: point(px(90.0), px(136.0)),
            size: size(px(200.0), px(120.0)),
        };
        let above = Bounds {
            origin: point(px(90.0), px(10.0)),
            size: size(px(200.0), px(80.0)),
        };
        assert!(matches!(resolve_arrow_edge(below, trigger), Some(ArrowEdge::Top(_))));
        assert!(matches!(resolve_arrow_edge(above, trigger), Some(ArrowEdge::Bottom(_))));
    }
}
