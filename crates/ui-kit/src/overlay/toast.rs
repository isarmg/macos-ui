//! Apple macOS 27 floating `ToastBanner` (Notification Center style, `18pt` G⁴ Liquid Glass)
//! with true `0.2237×S` G⁴ App Icon squircle and crisp GPU vector dismiss cross.

use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathBuilder, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div,
    point, px, size,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::liquid_glass_layer;

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ToastBanner {
    id: ElementId,
    title: SharedString,
    body: SharedString,
    timestamp: SharedString,
    badge_glyph: SharedString,
    on_dismiss: Option<DismissHandler>,
}

impl ToastBanner {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: body.into(),
            timestamp: "现在".into(),
            badge_glyph: "✦".into(),
            on_dismiss: None,
        }
    }

    pub fn timestamp(mut self, ts: impl Into<SharedString>) -> Self {
        self.timestamp = ts.into();
        self
    }

    pub fn badge_glyph(mut self, glyph: impl Into<SharedString>) -> Self {
        self.badge_glyph = glyph.into();
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToastBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        // Snap pad and icon size to exact integer physical pixels so top == bottom == left == 45°
        // normal distance at 100% / 125% / 150% / 200% DPI with zero fractional rounding drift.
        let pad = grid.snap(px(10.0));
        let icon_size = grid.snap_even(px(36.0));
        let banner_h = icon_size + pad * 2.0;
        let radius = px(18.0);
        let spec = tokens.corner(radius);
        // Exact inward normal-offset G⁴ curve matching the outer banner's `18px` contour.
        // Adding `hairline` aligns the icon's outer edge at exact uniform distance from the
        // banner's inner border edge across straight edges AND 45° corners.
        let icon_spec = spec.inset(pad);
        let icon_fill = tokens.control.accent;
        let icon_outer_rim = tokens.glass.platter_outer_rim;
        let icon_specular = tokens.text.on_accent.opacity(0.55);
        let hover_bg = tokens.control.fill_ghost_hover;
        let x_color = tokens.text.tertiary;

        let dismiss_id = ElementId::Name(format!("{}-dismiss", self.id).into());
        let mut content = div()
            .relative()
            .w_full()
            .h(banner_h)
            .p(pad)
            .flex()
            .flex_row()
            .items_center()
            .gap(pad)
            // Leading macOS App Icon rendered via exact inward normal offset (`spec.inset(pad)`)
            .child(
                div()
                    .relative()
                    .w(icon_size)
                    .h(icon_size)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(tokens.typography.title3)
                    .text_color(tokens.text.on_accent)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let outer_bounds = Bounds {
                                    origin: point(bounds.origin.x - pad, bounds.origin.y - pad),
                                    size: size(
                                        bounds.size.width + pad * 2.0,
                                        bounds.size.height + pad * 2.0,
                                    ),
                                };
                                if let Some(fill_path) = icon_spec.build_fill_path(outer_bounds) {
                                    window.paint_path(fill_path, icon_fill);
                                }
                                if icon_outer_rim.a > 0.001
                                    && let Some(rim_path) =
                                        icon_spec.build_stroke_path(outer_bounds, hairline)
                                {
                                    window.paint_path(rim_path, icon_outer_rim);
                                }
                                if icon_specular.a > 0.001
                                    && let Some(inner_path) = icon_spec.build_inset_stroke_path(
                                        outer_bounds,
                                        hairline,
                                        hairline,
                                    )
                                {
                                    let inner_alpha = (icon_specular.a * 0.38).min(0.65);
                                    window.paint_path(inner_path, icon_specular.opacity(inner_alpha));
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(div().relative().child(self.badge_glyph)),
            )
            // Text block (strict single-line truncation so banner stays 56px tall & equidistant)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .text_size(tokens.typography.body_sm)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(self.title),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(tokens.typography.caption1)
                                    .text_color(tokens.text.tertiary)
                                    .child(self.timestamp),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.secondary)
                            .child(self.body),
                    ),
            );

        if let Some(on_dismiss) = self.on_dismiss {
            content = content.child(
                div()
                    .id(dismiss_id)
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .rounded(px(999.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, window, cx| on_dismiss(window, cx))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let mut pb = PathBuilder::stroke(px(1.3));
                                pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.22)));
                                pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.78)));
                                pb.move_to(point(px(ox + w * 0.78), px(oy + h * 0.22)));
                                pb.line_to(point(px(ox + w * 0.22), px(oy + h * 0.78)));
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, x_color);
                                }
                            },
                        )
                        .w(px(9.0))
                        .h(px(9.0)),
                    ),
            );
        }

        div()
            .relative()
            .w_full()
            .rounded(radius)
            .shadow(tokens.surface.l2_shadow.clone())
            .child(liquid_glass_layer(
                spec,
                tokens.surface.l2_elevated,
                tokens.glass.platter_top_sheen,
                tokens.surface.l2_outer_hairline,
                tokens.surface.l2_inner_highlight,
                tokens.glass.platter_specular_fade,
                hairline,
            ))
            .child(content)
    }
}
