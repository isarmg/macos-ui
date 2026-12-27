//! Three-tier semantic surface primitives (L0, L1, L2) rendered with true Apple G⁴ continuous
//! corner geometry (`ContinuousCornerSpec`) and exact normal-offset physical-pixel hairlines.

use gpui::{
    AnyElement, Background, Div, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Styled, canvas, div,
    linear_color_stop, linear_gradient, point, px,
};
use ui_theme::{ContinuousCornerSpec, PhysicalPixelGrid, ThemeTokens};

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
        |_, _, _| (),
        move |bounds, _, window, _| {
            let hovered = !disabled && bounds.contains(&window.mouse_position());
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

/// Interactive macOS 27 flat translucent Liquid Glass layer (zero gradients).
///
/// Renders:
/// - Clean flat fill (`bottom_fill`, transitioning smoothly to `hover_bottom_fill` on hover)
/// - Crisp 1 physical-pixel G⁴ outer contour hairline (`outer_rim`)
/// - Subtle uniform 1 physical-pixel inner rim highlight (`specular_bright`)
#[allow(clippy::too_many_arguments)]
pub fn interactive_glass_layer(
    spec: ContinuousCornerSpec,
    _top_fill: Hsla,
    bottom_fill: Hsla,
    _hover_top_fill: Hsla,
    hover_bottom_fill: Hsla,
    _bottom_shade: Hsla,
    outer_rim: Hsla,
    specular_bright: Hsla,
    _specular_fade: Hsla,
    hairline: Pixels,
    disabled: bool,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let hovered = !disabled && bounds.contains(&window.mouse_position());
            let fill = if hovered {
                hover_bottom_fill
            } else {
                bottom_fill
            };

            if fill.a > 0.001
                && let Some(fill_path) = spec.build_fill_path(bounds)
            {
                window.paint_path(fill_path, fill);
            }

            if outer_rim.a > 0.001
                && let Some(outer_path) = spec.build_stroke_path(bounds, hairline)
            {
                window.paint_path(outer_path, outer_rim);
            }

            if specular_bright.a > 0.001
                && let Some(inner_path) = spec.build_inset_stroke_path(bounds, hairline, hairline)
            {
                let inner_alpha = (specular_bright.a * if hovered { 0.48 } else { 0.36 }).min(0.65);
                window.paint_path(inner_path, specular_bright.opacity(inner_alpha));
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Shared L0 background: a restrained vertical gradient drawn by GPUI on every OS.
/// Native compositor materials are optional and keep the existing transparent tint.
pub fn l0_background(tokens: &ThemeTokens) -> Background {
    if tokens.backdrop_translucent {
        tokens.surface.l0_backdrop.into()
    } else {
        linear_gradient(
            180.0,
            linear_color_stop(tokens.surface.l0_titlebar_tint, 0.0),
            linear_color_stop(tokens.surface.l0_sidebar_tint, 1.0),
        )
    }
}

/// Share the same gradient in inset and edge-to-edge sidebar modes.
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

/// Paints a clean flat translucent **Liquid Glass** surface with crisp outer contour hairline
/// and subtle uniform inner rim along exact G⁴ inward normal-offset geometry (zero gradients).
pub fn liquid_glass_layer(
    spec: ContinuousCornerSpec,
    fill: Hsla,
    _top_sheen: Hsla,
    outer_rim: Hsla,
    specular_bright: Hsla,
    _specular_fade: Hsla,
    hairline: Pixels,
) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if fill.a > 0.001
                && let Some(fill_path) = spec.build_fill_path(bounds)
            {
                window.paint_path(fill_path, fill);
            }
            if outer_rim.a > 0.001
                && let Some(outer_path) = spec.build_stroke_path(bounds, hairline)
            {
                window.paint_path(outer_path, outer_rim);
            }
            if specular_bright.a > 0.001
                && let Some(inner_path) = spec.build_inset_stroke_path(bounds, hairline, hairline)
            {
                let inner_alpha = (specular_bright.a * 0.38).min(0.65);
                window.paint_path(inner_path, specular_bright.opacity(inner_alpha));
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Clean translucent top scroll-edge scrim (flat neutral tint, zero gradients).
pub fn scroll_edge_overlay(tokens: &ThemeTokens, height: Pixels) -> AnyElement {
    let base = tokens.surface.l1_content;
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(height)
        .bg(base.opacity(0.86))
        .into_any_element()
}

/// macOS 27 cohesive Liquid Glass toolbar platter grouping related toolbar controls onto
/// one unified True Single-Sided G⁴ Continuous Capsule slab (`β = 40°`, smooth `100°` nose arc).
pub fn glass_platter(tokens: &ThemeTokens, grid: PhysicalPixelGrid, height: Pixels) -> Div {
    let hairline = grid.hairline();
    let radius = ui_theme::RadiusScale::capsule(height);
    let spec = tokens.capsule_corner(height);

    div()
        .relative()
        .h(height)
        .p(px(3.0))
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

    div()
        .relative()
        .rounded(outer_radius)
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
    fn shared_backdrop_is_a_gradient_and_native_material_keeps_a_translucent_tint() {
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            let shared = resolve_tokens(mode, WindowActivity::Active, false, false);
            let native = resolve_tokens(mode, WindowActivity::Active, true, false);
            assert!(l0_background(&shared).as_solid().is_none());
            assert!(!l0_background(&shared).is_transparent());
            assert!(l0_background(&native).as_solid().unwrap().a < 1.0);
            assert!(shared.glass.floating_sidebar_bg.a < 1.0);
        }
    }
}
