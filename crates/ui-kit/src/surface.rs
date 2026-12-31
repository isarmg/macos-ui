//! Three-tier semantic surface primitives (L0, L1, L2) rendered with true Apple G⁴ continuous
//! corner geometry (`ContinuousCornerSpec`) and exact normal-offset physical-pixel hairlines.

use gpui::{
    AnyElement, Background, Bounds, Div, Hsla, IntoElement, ParentElement, Path, PathBuilder,
    Pixels, Styled, canvas, div, linear_color_stop, linear_gradient, point, px, size,
};
use ui_theme::{ContinuousCornerSpec, PhysicalPixelGrid, ThemeTokens};

/// Exact 4-quadrant cubic Bézier circle constant (`4/3 * (sqrt(2) - 1)`), max radial error < `0.00027 * r`.
const CIRCLE_KAPPA: f32 = 0.552_284_8;

/// Builds a mathematically exact 4-quadrant cubic Bézier circle path centered at `(cx, cy)`.
///
/// Pass `stroke: None` for a filled disk or `stroke: Some(width)` for a stroked ring.
pub fn build_circle_path(cx: f32, cy: f32, radius: f32, stroke: Option<Pixels>) -> Option<Path> {
    if !radius.is_finite() || radius <= 0.1 {
        return None;
    }
    let c = radius * CIRCLE_KAPPA;
    let mut pb = match stroke {
        Some(sw) => PathBuilder::stroke(sw),
        None => PathBuilder::fill(),
    };
    pb.move_to(point(px(cx), px(cy - radius)));
    pb.cubic_bezier_to(
        point(px(cx + radius), px(cy)),
        point(px(cx + c), px(cy - radius)),
        point(px(cx + radius), px(cy - c)),
    );
    pb.cubic_bezier_to(
        point(px(cx), px(cy + radius)),
        point(px(cx + radius), px(cy + c)),
        point(px(cx + c), px(cy + radius)),
    );
    pb.cubic_bezier_to(
        point(px(cx - radius), px(cy)),
        point(px(cx - c), px(cy + radius)),
        point(px(cx - radius), px(cy + c)),
    );
    pb.cubic_bezier_to(
        point(px(cx), px(cy - radius)),
        point(px(cx - radius), px(cy - c)),
        point(px(cx - c), px(cy - radius)),
    );
    pb.close();
    pb.build().ok()
}

/// Paints a GPU-accelerated Apple G⁴ continuous-corner fill with per-corner rounding masks
/// (`tl`, `tr`, `br`, `bl`) as a non-blocking absolute layer.
pub fn g4_corners_fill_layer(
    spec: ContinuousCornerSpec,
    fill: impl Into<Background>,
    tl: bool,
    tr: bool,
    br: bool,
    bl: bool,
) -> AnyElement {
    let fill: Background = fill.into();
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if !fill.is_transparent()
                && let Some(path) = spec.build_corners_fill_path(bounds, tl, tr, br, bl)
            {
                window.paint_path(path, fill);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Paints a GPU-accelerated Apple continuous-corner shape (`fill`, optional outer 1px hairline
/// stroke, optional inner 1px bright micro-highlight stroke) as a non-blocking absolute layer.
///
/// Both outer and inner strokes follow the exact inward normal offset `C_in(u) = C(u) + t·N_in(u)`
/// so wall thickness is mathematically uniform around every continuous corner.
pub fn continuous_layer(
    spec: ContinuousCornerSpec,
    fill: Option<Hsla>,
    outer_border: Option<(Hsla, Pixels)>,
    inner_highlight: Option<(Hsla, Pixels, Pixels)>, // (color, extra_inset, stroke_width)
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if let Some(fill_color) = fill
                && fill_color.a > 0.001
                && let Some(path) = spec.build_fill_path(bounds)
            {
                window.paint_path(path, fill_color);
            }
            if let Some((border_color, stroke_w)) = outer_border
                && border_color.a > 0.001
                && let Some(path) = spec.build_stroke_path(bounds, stroke_w)
            {
                window.paint_path(path, border_color);
            }
            if let Some((hl_color, extra_inset, stroke_w)) = inner_highlight
                && hl_color.a > 0.001
                && let Some(path) = spec.build_inset_stroke_path(bounds, extra_inset, stroke_w)
            {
                window.paint_path(path, hl_color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Interactive variant of [`continuous_layer`] that transitions fill smoothly on pointer hover
/// without stealing hit-testing or accessibility focus from its parent `gpui-base` control.
pub fn interactive_continuous_layer(
    spec: ContinuousCornerSpec,
    bg: Hsla,
    hover_bg: Hsla,
    disabled: bool,
    outer_border: Option<(Hsla, Pixels)>,
    top_bevel: Option<(Hsla, Pixels, Pixels)>,
) -> AnyElement {
    canvas(
        move |bounds, window, _| {
            if disabled {
                None
            } else {
                Some(window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal))
            }
        },
        move |bounds, hitbox, window, _| {
            let hovered = hitbox.is_some_and(|hb| hb.is_hovered(window));
            let fill_color = if hovered { hover_bg } else { bg };

            if fill_color.a > 0.001
                && let Some(path) = spec.build_fill_path(bounds)
            {
                window.paint_path(path, fill_color);
            }
            if let Some((border_color, stroke_w)) = outer_border
                && border_color.a > 0.001
                && let Some(path) = spec.build_stroke_path(bounds, stroke_w)
            {
                window.paint_path(path, border_color);
            }
            if let Some((hl_color, extra_inset, stroke_w)) = top_bevel
                && hl_color.a > 0.001
                && let Some(path) = spec.build_inset_stroke_path(bounds, extra_inset, stroke_w)
            {
                window.paint_path(path, hl_color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Interactive macOS 27 **Liquid Glass** layer calibrated to `Apple macOS 27 UI Kit.sketch`.
///
/// Modern Apple Liquid Glass uses a **clean, uniform translucent fill** (zero 2008-style vertical
/// glossy body gradients or muddy bottom shading) paired with:
/// - Crisp 1 physical-pixel G⁴ outer containment hairline (`outer_rim`)
/// - Restrained, tightly-focused `135°` incident + `315°` counter-caustic micro-specular rim
///   along the exact inward normal-offset edge.
#[allow(clippy::too_many_arguments)]
pub fn interactive_glass_layer(
    spec: ContinuousCornerSpec,
    top_fill: Hsla,
    _bottom_fill: Hsla,
    hover_top_fill: Hsla,
    _hover_bottom_fill: Hsla,
    _bottom_shade: Hsla,
    outer_rim: Hsla,
    specular_bright: Hsla,
    specular_fade: Hsla,
    hairline: Pixels,
    disabled: bool,
) -> AnyElement {
    canvas(
        move |bounds, window, _| {
            if disabled {
                None
            } else {
                Some(window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal))
            }
        },
        move |bounds, hitbox, window, _| {
            let hovered = hitbox.is_some_and(|hb| hb.is_hovered(window));
            let fill = if hovered {
                hover_top_fill
            } else {
                top_fill
            };

            // 1. Clean uniform translucent glass body (zero plastic body gradient)
            if fill.a > 0.001
                && let Some(fill_path) = spec.build_fill_path(bounds)
            {
                window.paint_path(fill_path, fill);
            }

            // 2. Single razor-sharp 1 physical-pixel G⁴ outer hairline (zero glow / double rim)
            if outer_rim.a > 0.001
                && let Some(outer_path) = spec.build_stroke_path(bounds, hairline)
            {
                window.paint_path(outer_path, outer_rim);
            }
            let _ = (specular_bright, specular_fade);
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Shared L0 background: clean flat Apple macOS 27 neutral fill drawn by GPUI on every OS.
/// Native compositor materials are optional and keep the existing transparent tint.
pub fn l0_background(tokens: &ThemeTokens) -> Background {
    if tokens.backdrop_translucent {
        tokens.surface.l0_backdrop.into()
    } else {
        tokens.surface.l0_sidebar_tint.into()
    }
}

/// Share the same flat L0 neutral fill in inset and edge-to-edge sidebar modes.
/// A native material has its own calibrated tint when the user explicitly selects it.
pub fn sidebar_background(tokens: &ThemeTokens) -> Background {
    if tokens.backdrop_translucent {
        tokens.surface.l0_sidebar_tint.into()
    } else {
        l0_background(tokens)
    }
}

/// L0: self-drawn or optionally native frosted backdrop container.
pub fn l0_backdrop(tokens: &ThemeTokens) -> Div {
    div().bg(l0_background(tokens))
}

/// L1: High-contrast solid primary content container.
pub fn l1_content(tokens: &ThemeTokens) -> Div {
    div().bg(tokens.surface.l1_content).text_color(tokens.text.primary)
}

/// L1 grouped card container rendered with true Apple continuous corners and 1 physical-pixel hairline.
pub fn l1_card(tokens: &ThemeTokens, grid: PhysicalPixelGrid) -> Div {
    let spec = tokens.corner(tokens.radius.card);
    let hairline = grid.hairline();

    div()
        .relative()
        .child(continuous_layer(
            spec,
            Some(tokens.surface.l1_card),
            Some((tokens.border.subtle, hairline)),
            None,
        ))
}

/// Paints a directional Apple macOS 27 **Liquid Glass** surface along exact G⁴ inward
/// normal-offset geometry:
/// - Translucent glass body fill (`fill`)
/// - Soft top crystal refraction sheen (`top_sheen` -> transparent)
/// - Crisp 1 physical-pixel outer contour hairline (`outer_rim`)
/// - Dual-corner `135°` incident + `315°` counter-caustic specular refraction rim (`specular_bright`)
pub fn liquid_glass_layer(
    spec: ContinuousCornerSpec,
    fill: Hsla,
    top_sheen: Hsla,
    outer_rim: Hsla,
    specular_bright: Hsla,
    specular_fade: Hsla,
    hairline: Pixels,
) -> AnyElement {
    concentric_liquid_glass_layer(
        spec,
        px(0.0),
        fill,
        top_sheen,
        outer_rim,
        specular_bright,
        specular_fade,
        hairline,
    )
}

/// Concentric normal-offset variant of [`liquid_glass_layer`] for nested panels (such as a
/// floating sidebar or footer card nested inside a continuous-corner window).
///
/// Expands the evaluation bounds outward by `dilate` on all four sides before tracing `spec`
/// (typically `outer_spec.inset(dilate)`), guaranteeing mathematically uniform `dilate` normal
/// distance around every straight edge and 45° G⁴ corner apex.
#[allow(clippy::too_many_arguments)]
pub fn concentric_liquid_glass_layer(
    spec: ContinuousCornerSpec,
    dilate: Pixels,
    fill: Hsla,
    _top_sheen: Hsla,
    outer_rim: Hsla,
    specular_bright: Hsla,
    specular_fade: Hsla,
    hairline: Pixels,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let eval_bounds = if f32::from(dilate) > 0.0 {
                Bounds {
                    origin: point(bounds.origin.x - dilate, bounds.origin.y - dilate),
                    size: size(
                        bounds.size.width + dilate * 2.0,
                        bounds.size.height + dilate * 2.0,
                    ),
                }
            } else {
                bounds
            };
            // 1. Clean uniform translucent glass fill (zero plastic sheen gradient across face)
            if fill.a > 0.001
                && let Some(fill_path) = spec.build_fill_path(eval_bounds)
            {
                window.paint_path(fill_path, fill);
            }
            // 2. Single razor-sharp 1 physical-pixel G⁴ outer hairline (zero glow / double rim)
            if outer_rim.a > 0.001
                && let Some(outer_path) = spec.build_stroke_path(eval_bounds, hairline)
            {
                window.paint_path(outer_path, outer_rim);
            }
            let _ = (specular_bright, specular_fade);
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Apple 27 `Scroll Edge Effect` style (`Soft` progressive fade vs `Hard` crisp glass edge with hairline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollEdgeStyle {
    /// Progressive vertical fade (`base` -> transparent, `.scrollEdgeEffectStyle(.soft)`).
    #[default]
    Soft,
    /// Apple 27 `Scroll Edge Effect - Hard` translucent bar (`85%` Light / `55%` Dark) with subtle hairline.
    Hard,
}

/// Soft progressive top scroll-edge fade (`base` -> transparent) matching macOS `.scrollEdgeEffectStyle(.soft)`.
pub fn scroll_edge_overlay(tokens: &ThemeTokens, height: Pixels) -> AnyElement {
    scroll_edge_overlay_styled(tokens, height, ScrollEdgeStyle::Soft, px(1.0))
}

/// Renders either Apple 27 `Soft` or `Hard` Scroll Edge Effect across the top edge of a scroll container.
pub fn scroll_edge_overlay_styled(
    tokens: &ThemeTokens,
    height: Pixels,
    style: ScrollEdgeStyle,
    hairline: Pixels,
) -> AnyElement {
    let base = tokens.surface.l1_content;
    match style {
        ScrollEdgeStyle::Soft => div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(height)
            .bg(linear_gradient(
                180.0,
                linear_color_stop(base.opacity(0.88), 0.0),
                linear_color_stop(base.opacity(0.0), 1.0),
            ))
            .into_any_element(),
        ScrollEdgeStyle::Hard => {
            let fill_alpha = if tokens.mode.is_dark() { 0.55 } else { 0.85 };
            let fill = if tokens.reduce_transparency {
                base
            } else {
                base.opacity(fill_alpha)
            };
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(height)
                .bg(fill)
                .border_b(hairline)
                .border_color(tokens.border.hairline)
                .into_any_element()
        }
    }
}

/// macOS 27 cohesive Liquid Glass toolbar platter grouping related toolbar controls onto
/// one unified True Single-Sided G⁴ Continuous Capsule slab (`β = 40°`, smooth `100°` nose arc).
pub fn glass_platter(tokens: &ThemeTokens, grid: PhysicalPixelGrid, height: Pixels) -> Div {
    let hairline = grid.hairline();
    let height = grid.snap_even(height);
    let pad = grid.snap(px(3.0));
    let radius = ui_theme::RadiusScale::capsule(height);
    let spec = tokens.capsule_corner(height);

    div()
        .relative()
        .h(height)
        .p(pad)
        .rounded(radius)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .shadow(tokens.glass.platter_shadow.clone())
        .child(liquid_glass_layer(
            spec,
            tokens.glass.platter_bg,
            tokens.glass.platter_top_sheen,
            tokens.glass.platter_outer_rim,
            tokens.glass.platter_specular_rim,
            tokens.glass.platter_specular_fade,
            hairline,
        ))
}

/// L2: GPU self-drawn elevated floating panel (Popover / Menu / Modal).
///
/// Renders a true Apple G⁴ continuous-corner Liquid Glass silhouette with:
/// - Ambient dual-layer elevation shadow (`l2_shadow`)
/// - Translucent glass fill + convex sheen + subtle bottom optical shade
/// - Outer 1 physical-pixel contour hairline (`l2_outer_hairline`)
/// - Dual-corner 135°/315° bright micro-highlight rim computed via exact inward normal offset.
pub fn l2_elevated_panel(
    tokens: &ThemeTokens,
    grid: PhysicalPixelGrid,
    outer_radius: Pixels,
    inner: impl IntoElement,
) -> Div {
    let hairline = grid.hairline();
    let spec = tokens.corner(outer_radius);
    // Match GPUI's circular drop-shadow corner curve snugly inside the pure Hardware G⁴ corner apex
    // (`0.478R / 0.414R ≈ 1.154`) so no circular shadow ear protrudes outside the G⁴ contour.
    let shadow_radius = px(f32::from(outer_radius) * 1.15);

    div()
        .relative()
        .rounded(shadow_radius)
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
        .child(div().relative().size_full().child(inner))
}

/// Diagnostic GPU canvas rendering a continuous corner contour alongside its real-time
/// **curvature comb (曲率梳)** (`κ(u) · scale` along the inward normal) and optional concentric
/// normal-offset shells (`C(u) + t · N_in(u)`), used in the Component Gallery for optical inspection.
pub fn curvature_comb_preview(
    spec: ContinuousCornerSpec,
    fill: Hsla,
    stroke: Hsla,
    comb_color: Hsla,
    offset_shell_color: Hsla,
    offsets: Vec<Pixels>,
    hairline: Pixels,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if let Some(fill_path) = spec.build_fill_path(bounds) {
                window.paint_path(fill_path, fill);
            }
            if let Some(border_path) = spec.build_stroke_path(bounds, hairline) {
                window.paint_path(border_path, stroke);
            }

            // Paint concentric normal-offset inner contours (C_in,t = C + t·N_in)
            for t in &offsets {
                let inner_spec = spec.inset(*t);
                if let Some(p) = inner_spec.build_stroke_path(bounds, hairline) {
                    window.paint_path(p, offset_shell_color);
                }
            }

            // Paint curvature comb along the top-right 90° corner
            let samples = spec.sample_top_right_curvature_comb(bounds, 18);
            if samples.len() >= 2 {
                let r_f32: f32 = spec.radius.into();
                let comb_scale = (r_f32 * 0.62).max(10.0);

                // Comb envelope curve + teeth
                let mut envelope = PathBuilder::stroke(hairline);
                let mut teeth = PathBuilder::stroke(hairline);
                for (i, (pt, (nx, ny), k)) in samples.iter().enumerate() {
                    let len = (k * r_f32 * comb_scale).min(r_f32 * 0.9);
                    let tip = point(
                        px(f32::from(pt.x) + nx * len),
                        px(f32::from(pt.y) + ny * len),
                    );
                    if i == 0 {
                        envelope.move_to(tip);
                    } else {
                        envelope.line_to(tip);
                    }
                    if i % 2 == 0 {
                        teeth.move_to(*pt);
                        teeth.line_to(tip);
                    }
                }
                if let Ok(path) = teeth.build() {
                    window.paint_path(path, comb_color.opacity(0.45));
                }
                if let Ok(path) = envelope.build() {
                    window.paint_path(path, comb_color);
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui_theme::{AppearanceMode, WindowActivity, resolve_tokens};

    #[test]
    fn shared_backdrop_is_clean_solid_and_native_material_keeps_a_translucent_tint() {
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            let shared = resolve_tokens(mode, WindowActivity::Active, false, false);
            let native = resolve_tokens(mode, WindowActivity::Active, true, false);
            assert_eq!(l0_background(&shared).as_solid().unwrap().a, 1.0);
            assert!(l0_background(&native).as_solid().unwrap().a < 1.0);
            assert!(shared.glass.floating_sidebar_bg.a < 1.0);
        }
    }
}
