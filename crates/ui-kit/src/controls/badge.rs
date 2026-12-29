//! Apple Finder `TagDot` (7-color tag circles with selection-aware halo) and semantic `Badge`.

use gpui::{
    App, Hsla, IntoElement, ParentElement, PathBuilder, RenderOnce, SharedString, Styled, Window,
    canvas, div, point, prelude::FluentBuilder, px, rgba,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid, RadiusScale};

use crate::surface::continuous_layer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinderTagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

impl FinderTagColor {
    /// Official Apple macOS 27 System Colors for Finder Tags (`Apple macOS 27 UI Kit.sketch`).
    pub fn color(self) -> Hsla {
        match self {
            Self::Red => Hsla::from(rgba(0xFF383CFF)),
            Self::Orange => Hsla::from(rgba(0xFF8D28FF)),
            Self::Yellow => Hsla::from(rgba(0xFFCC00FF)),
            Self::Green => Hsla::from(rgba(0x34C759FF)),
            Self::Blue => Hsla::from(rgba(0x0088FFFF)),
            Self::Purple => Hsla::from(rgba(0xCB30E0FF)),
            Self::Gray => Hsla::from(rgba(0x8E8E93FF)),
        }
    }
}

#[derive(IntoElement)]
pub struct TagDot {
    tag: FinderTagColor,
    on_selection: bool,
}

impl TagDot {
    pub fn new(tag: FinderTagColor) -> Self {
        Self {
            tag,
            on_selection: false,
        }
    }

    /// Adds a crisp white halo ring when sitting atop a highlighted Accent selection row
    /// (so e.g. a Blue Finder tag remains unmistakably visible on a Blue selected row).
    pub fn on_selection(mut self, selected: bool) -> Self {
        self.on_selection = selected;
        self
    }
}

impl RenderOnce for TagDot {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let grid = PhysicalPixelGrid::from_window(window);
        let dot_d = grid.snap_even(px(9.0));
        let stroke_w = if self.on_selection {
            grid.snap(px(1.0))
        } else {
            grid.hairline()
        };
        let fill = self.tag.color();
        let rim = if self.on_selection {
            Hsla::from(rgba(0xFFFFFFD9))
        } else {
            Hsla::from(rgba(0x00000020))
        };

        div().w(dot_d).h(dot_d).flex_shrink_0().child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    const KAPPA: f32 = 0.552_284_8;
                    let scale = window.scale_factor();
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let r = ((w.min(h) * scale).floor().max(2.0) * 0.5) / scale;
                    let cx_p = ((f32::from(bounds.origin.x) + w * 0.5) * scale).round() / scale;
                    let cy_p = ((f32::from(bounds.origin.y) + h * 0.5) * scale).round() / scale;
                    let trace = |pb: &mut PathBuilder, rad: f32| {
                        let c = rad * KAPPA;
                        pb.move_to(point(px(cx_p), px(cy_p - rad)));
                        pb.cubic_bezier_to(
                            point(px(cx_p + rad), px(cy_p)),
                            point(px(cx_p + c), px(cy_p - rad)),
                            point(px(cx_p + rad), px(cy_p - c)),
                        );
                        pb.cubic_bezier_to(
                            point(px(cx_p), px(cy_p + rad)),
                            point(px(cx_p + rad), px(cy_p + c)),
                            point(px(cx_p + c), px(cy_p + rad)),
                        );
                        pb.cubic_bezier_to(
                            point(px(cx_p - rad), px(cy_p)),
                            point(px(cx_p - c), px(cy_p + rad)),
                            point(px(cx_p - rad), px(cy_p + c)),
                        );
                        pb.cubic_bezier_to(
                            point(px(cx_p), px(cy_p - rad)),
                            point(px(cx_p - rad), px(cy_p - c)),
                            point(px(cx_p - c), px(cy_p - rad)),
                        );
                        pb.close();
                    };
                    let mut fill_pb = PathBuilder::fill();
                    trace(&mut fill_pb, r);
                    if let Ok(path) = fill_pb.build() {
                        window.paint_path(path, fill);
                    }
                    let rim_r = (r - f32::from(stroke_w) * 0.5).max(0.5);
                    let mut rim_pb = PathBuilder::stroke(stroke_w);
                    trace(&mut rim_pb, rim_r);
                    if let Ok(path) = rim_pb.build() {
                        window.paint_path(path, rim);
                    }
                },
            )
            .size_full(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Destructive,
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    capsule: bool,
    height: ControlHeight,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>, height: ControlHeight) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Neutral,
            capsule: true,
            height,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn accent(mut self) -> Self {
        self.variant = BadgeVariant::Accent;
        self
    }

    pub fn success(mut self) -> Self {
        self.variant = BadgeVariant::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.variant = BadgeVariant::Warning;
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = BadgeVariant::Destructive;
        self
    }

    /// Explicitly choose the same visible capsule specification as buttons.
    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
        self
    }

    pub fn capsule(mut self, capsule: bool) -> Self {
        self.capsule = capsule;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let is_dark = tokens.mode.is_dark();
        let radius = if self.capsule {
            RadiusScale::capsule(metrics.height)
        } else {
            tokens.radius.badge
        };

        let (bg, fg, border) = match self.variant {
            BadgeVariant::Neutral => (
                tokens.control.track_well,
                tokens.text.secondary,
                tokens.border.subtle,
            ),
            BadgeVariant::Accent => (
                tokens.control.accent_tinted_bg,
                tokens.control.accent_tinted_text,
                tokens.control.accent_tinted_rim,
            ),
            BadgeVariant::Success => {
                let (fill_c, fg_c) = if is_dark {
                    (Hsla::from(rgba(0x30D158FF)), Hsla::from(rgba(0x52E073FF)))
                } else {
                    let c = Hsla::from(rgba(0x248A3DFF));
                    (c, c)
                };
                (
                    fill_c.opacity(if is_dark { 0.22 } else { 0.12 }),
                    fg_c,
                    fill_c.opacity(if is_dark { 0.30 } else { 0.24 }),
                )
            }
            BadgeVariant::Warning => {
                let (fill_c, fg_c) = if is_dark {
                    (Hsla::from(rgba(0xFF9F0AFF)), Hsla::from(rgba(0xFFB340FF)))
                } else {
                    let c = Hsla::from(rgba(0xC95E00FF));
                    (c, c)
                };
                (
                    fill_c.opacity(if is_dark { 0.22 } else { 0.12 }),
                    fg_c,
                    fill_c.opacity(if is_dark { 0.30 } else { 0.24 }),
                )
            }
            BadgeVariant::Destructive => {
                let fill_c = if is_dark {
                    Hsla::from(rgba(0xFF453AFF))
                } else {
                    tokens.destructive_ink()
                };
                let fg_c = tokens.destructive_ink();
                (
                    fill_c.opacity(if is_dark { 0.22 } else { 0.12 }),
                    fg_c,
                    fill_c.opacity(if is_dark { 0.30 } else { 0.26 }),
                )
            }
        };

        let badge_spec = if self.capsule {
            tokens.capsule_corner(metrics.height)
        } else {
            tokens.corner(tokens.radius.badge)
        };

        let audit = super::capsule_audit_box(format!("badge-H{}-{:?}-{}", self.height.get(), self.variant, self.label), self.label.clone(), badge_spec, metrics);
        let (label, h_pad) = super::capsule_label::centered_label_layout(self.label.clone(), metrics, fg, window, cx);
        div()
            .relative()
            .h(metrics.height)
            .min_w(metrics.minimum_width(self.capsule && !self.label.trim().is_empty(),grid))
            .px(h_pad)
            .rounded(radius)
            .flex()
            .items_center()
            .justify_center()
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(fg)
            .child(continuous_layer(
                badge_spec,
                Some(bg),
                Some((border, hairline)),
                None,
            ))
            .when_some(audit, |b, a| b.child(a))
            .child(label)
    }
}
