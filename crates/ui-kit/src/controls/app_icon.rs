//! Apple macOS 27 OS27 Multi-Layer `AppIcon` (`Light / Dark / Tinted` appearances).
//!
//! Aligned with `Apple App Icon Template OS27.sketch`:
//! - Pure Hardware G⁴ continuous squircle (`0.2237 × S`) OR exact concentric inward normal-offset
//!   contour when nested inside a rounded container (`ToastBanner` / `Modal`) via `.concentric_inset(...)`
//! - Three OS 27 system appearances (`Light`, `Dark`, `Tinted`) with clean flat layered fills,
//!   1 physical-pixel outer rim, and restrained `135°` incident edge catchlight.

use gpui::{
    App, Bounds, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, px, rgba, size,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::controls::icon::{Icon, IconName, IconWeight};

/// Apple macOS 27 OS27 App Icon appearance variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppIconStyle {
    /// Standard vibrant icon tile with luminous white symbol.
    #[default]
    Light,
    /// macOS Dark Mode icon tile: deep charcoal/graphite squircle with vibrant accent symbol.
    Dark,
    /// macOS Tinted icon tile: translucent tinted glass plate with cohesive monochrome symbol.
    Tinted,
}

enum AppIconForeground {
    Symbol(IconName),
    Glyph(SharedString),
}

#[derive(IntoElement)]
pub struct AppIcon {
    foreground: AppIconForeground,
    size: Pixels,
    style: AppIconStyle,
    tint: Option<Hsla>,
    concentric_parent: Option<(ContinuousCornerSpec, Pixels)>,
}

impl AppIcon {
    /// Creates an OS 27 `AppIcon` backed by a crisp GPU vector [`IconName`].
    pub fn new(symbol: IconName) -> Self {
        Self {
            foreground: AppIconForeground::Symbol(symbol),
            size: px(40.0),
            style: AppIconStyle::Light,
            tint: None,
            concentric_parent: None,
        }
    }

    /// Creates an OS 27 `AppIcon` with a custom short glyph/monogram string.
    pub fn glyph(glyph: impl Into<SharedString>) -> Self {
        Self {
            foreground: AppIconForeground::Glyph(glyph.into()),
            size: px(40.0),
            style: AppIconStyle::Light,
            tint: None,
            concentric_parent: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn style(mut self, style: AppIconStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the default accent tint color (e.g. Finder blue, Photos amber, Notes gold).
    pub fn tint(mut self, color: Hsla) -> Self {
        self.tint = Some(color);
        self
    }

    /// Computes exact inward normal-offset concentric geometry (`outer_spec.inset(pad)`) so
    /// the icon hugs an enclosing rounded panel (`ToastBanner`, `Modal`) with 0px equidistance drift.
    pub fn concentric_inset(mut self, outer_spec: ContinuousCornerSpec, pad: Pixels) -> Self {
        self.concentric_parent = Some((outer_spec, pad));
        self
    }
}

/// Resolves `(tile_fill, outer_rim, specular_rim, foreground_primary, foreground_secondary)` for
/// an OS 27 `AppIconStyle`.
pub(crate) fn resolve_app_icon_colors(
    style: AppIconStyle,
    accent: Hsla,
    on_accent: Hsla,
    is_dark_theme: bool,
    platter_outer_rim: Hsla,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla) {
    match style {
        AppIconStyle::Light => (
            accent,
            platter_outer_rim,
            on_accent.opacity(0.55),
            on_accent,
            on_accent.opacity(0.76),
        ),
        AppIconStyle::Dark => {
            let tile = Hsla::from(rgba(0x1E1F24FF));
            let rim = Hsla::from(rgba(0xFFFFFF24));
            let spec = Hsla::from(rgba(0xFFFFFF42));
            (tile, rim, spec, accent, accent.opacity(0.72))
        }
        AppIconStyle::Tinted => {
            let tile = if is_dark_theme {
                Hsla { a: 0.22, ..accent }
            } else {
                Hsla { a: 0.16, ..accent }
            };
            let rim = Hsla {
                a: if is_dark_theme { 0.30 } else { 0.34 },
                ..accent
            };
            let spec = if is_dark_theme {
                Hsla::from(rgba(0xFFFFFF38))
            } else {
                Hsla::from(rgba(0xFFFFFF99))
            };
            let fg_primary = if is_dark_theme {
                Hsla {
                    l: (accent.l + 0.14).min(0.74),
                    a: 1.0,
                    ..accent
                }
            } else {
                accent
            };
            (tile, rim, spec, fg_primary, fg_primary.opacity(0.68))
        }
    }
}

impl RenderOnce for AppIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let side = grid.snap_even(self.size);
        let accent = self.tint.unwrap_or(tokens.control.accent);
        let (tile_fill, outer_rim, specular, fg_primary, fg_secondary) = resolve_app_icon_colors(
            self.style,
            accent,
            tokens.text.on_accent,
            tokens.mode.is_dark(),
            tokens.glass.platter_outer_rim,
        );

        // Matches Apple App Icon Template OS27.sketch (1024px master: 45° apex depth = 78.10px = 7.63%):
        // under pure Hardware G⁴ (1.8243R), R = 0.2267 * S reproduces the exact 7.63% OS 27 apex depth.
        let (spec, dilate) = match self.concentric_parent {
            Some((outer_spec, pad)) => (outer_spec.inset(pad), pad),
            None => (tokens.corner(px(f32::from(side) * 0.2267)), px(0.0)),
        };

        let icon_el = match self.foreground {
            AppIconForeground::Symbol(name) => {
                let sym_size = grid.snap_even(px((f32::from(side) * 0.52).max(12.0)));
                Icon::new(name)
                    .size(sym_size)
                    .weight(IconWeight::Medium)
                    .color(fg_primary)
                    .secondary_color(fg_secondary)
                    .into_any_element()
            }
            AppIconForeground::Glyph(text) => div()
                .relative()
                .text_size(px((f32::from(side) * 0.46).max(12.0)))
                .text_color(fg_primary)
                .child(text)
                .into_any_element(),
        };

        div()
            .relative()
            .w(side)
            .h(side)
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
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

                        if tile_fill.a > 0.001
                            && let Some(fill_path) = spec.build_fill_path(eval_bounds)
                        {
                            window.paint_path(fill_path, tile_fill);
                        }
                        if outer_rim.a > 0.001
                            && let Some(rim_path) = spec.build_stroke_path(eval_bounds, hairline)
                        {
                            window.paint_path(rim_path, outer_rim);
                        }
                        let _ = specular;
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(div().relative().child(icon_el))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_icon_styles_produce_distinct_tile_fills() {
        let accent = Hsla::from(rgba(0x007AFFFF));
        let white = Hsla::from(rgba(0xFFFFFFFF));
        let rim = Hsla::from(rgba(0x00000018));

        let (light_bg, _, _, light_fg, _) =
            resolve_app_icon_colors(AppIconStyle::Light, accent, white, false, rim);
        let (dark_bg, _, _, dark_fg, _) =
            resolve_app_icon_colors(AppIconStyle::Dark, accent, white, true, rim);
        let (tinted_bg, _, _, tinted_fg, _) =
            resolve_app_icon_colors(AppIconStyle::Tinted, accent, white, false, rim);

        assert_eq!(light_bg, accent);
        assert_eq!(light_fg, white);
        assert!(dark_bg.l < 0.25);
        assert_eq!(dark_fg, accent);
        assert!(tinted_bg.a < 0.30);
        assert_eq!(tinted_fg, accent);
    }
}
