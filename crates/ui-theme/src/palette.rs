//! Apple macOS 27 HIG semantic color palette resolver across Light/Dark × Active/Inactive × Backdrop.
//!
//! Strictly calibrated to true achromatic Apple macOS neutral grays (zero blue-slate web cast):
//! - Light Mode: pure neutral `#ECECEC` / `#F6F6F6` / `#FFFFFF` surfaces, `85%/50%/25%` black ink,
//!   whisper-soft contact shadows on controls.
//! - Dark Mode: true neutral carbon `#1E1E1E` / `#262626` / `#2A2A2A` surfaces, `85%/55%/25%` white ink,
//!   subtly lighter recessed translucent inputs (`rgba(255,255,255,0.06)`), rich non-glaring `#0064E1` selection.

use gpui::{BoxShadow, Hsla, point, px, rgba};

use crate::continuous_corner::CornerCurve;
use crate::metrics::{RadiusScale, SpacingScale, TypographyScale};
use crate::motion::MotionTokens;
use crate::tokens::{
    AccentColor, AppearanceMode, BorderTokens, ControlTokens, DesignLanguage, GlassTokens,
    SurfaceTokens, TextTokens, ThemeTokens, TrafficLightTokens, UiLocale, WindowActivity,
};

/// Pure deterministic resolver for all semantic design tokens.
pub fn resolve_tokens(
    mode: AppearanceMode,
    activity: WindowActivity,
    backdrop_translucent: bool,
    reduced_motion: bool,
) -> ThemeTokens {
    resolve_tokens_for(
        DesignLanguage::Macos27LiquidGlass,
        AccentColor::Blue,
        mode,
        activity,
        backdrop_translucent,
        0.45,
        reduced_motion,
    )
}

/// Full resolver parameterized by [`DesignLanguage`], [`AccentColor`], and `glass_frost` (`0.0..=1.0`).
pub fn resolve_tokens_for(
    language: DesignLanguage,
    accent_color: AccentColor,
    mode: AppearanceMode,
    activity: WindowActivity,
    backdrop_translucent: bool,
    glass_frost: f32,
    reduced_motion: bool,
) -> ThemeTokens {
    resolve_tokens_full(
        language,
        accent_color,
        mode,
        activity,
        backdrop_translucent,
        glass_frost,
        false,
        reduced_motion,
    )
}

/// Complete resolver including Apple Accessibility `reduce_transparency`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_tokens_full(
    language: DesignLanguage,
    accent_color: AccentColor,
    mode: AppearanceMode,
    activity: WindowActivity,
    backdrop_translucent: bool,
    glass_frost: f32,
    reduce_transparency: bool,
    reduced_motion: bool,
) -> ThemeTokens {
    resolve_tokens_with_contrast(
        language,
        accent_color,
        mode,
        activity,
        backdrop_translucent,
        glass_frost,
        reduce_transparency,
        false,
        reduced_motion,
    )
}

/// Complete Apple 27 resolver including both `reduce_transparency` and `increased_contrast`
/// (calibrated against Apple's official 27 `Color Contrast` variable collection).
#[allow(clippy::too_many_arguments)]
pub fn resolve_tokens_with_contrast(
    language: DesignLanguage,
    accent_color: AccentColor,
    mode: AppearanceMode,
    activity: WindowActivity,
    backdrop_translucent: bool,
    glass_frost: f32,
    reduce_transparency: bool,
    increased_contrast: bool,
    reduced_motion: bool,
) -> ThemeTokens {
    let is_active = activity.is_active();
    let effective_translucent = backdrop_translucent && !reduce_transparency;
    let frost = if reduce_transparency {
        1.0
    } else if glass_frost.is_finite() {
        glass_frost.clamp(0.0, 1.0)
    } else {
        0.45
    };

    let (surface, glass, text, control, border, traffic_lights) = match mode {
        AppearanceMode::Light => light_palette(
            accent_color,
            is_active,
            effective_translucent,
            frost,
            reduce_transparency,
            increased_contrast,
        ),
        AppearanceMode::Dark => dark_palette(
            accent_color,
            is_active,
            effective_translucent,
            frost,
            reduce_transparency,
            increased_contrast,
        ),
    };

    let radius = match language {
        DesignLanguage::Macos27LiquidGlass => RadiusScale::macos27(),
    };

    ThemeTokens {
        language,
        accent_color,
        mode,
        activity,
        backdrop_translucent: effective_translucent,
        glass_frost: frost,
        reduce_transparency,
        increased_contrast,
        corner_curve: CornerCurve::AppleHardwareG4,
        surface,
        glass,
        text,
        control,
        border,
        traffic_lights,
        radius,
        spacing: SpacingScale::default(),
        typography: TypographyScale::default(),
        motion: MotionTokens::new(reduced_motion),
        locale: UiLocale::default(),
    }
}

fn relative_luminance(col: gpui::Rgba) -> f32 {
    let linear = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(col.r) + 0.7152 * linear(col.g) + 0.0722 * linear(col.b)
}

fn wcag_contrast(fg: Hsla, bg: Hsla) -> f32 {
    let bg_rgb = gpui::Rgba::from(bg);
    let fg_rgb = bg_rgb.blend(gpui::Rgba::from(fg));
    let (a, b) = (relative_luminance(fg_rgb), relative_luminance(bg_rgb));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Derives a harmonious, WCAG-AA-verified `(base, top_hi, hover, active, selection, sb_tint, sb_text)`
/// swatch family from any arbitrary custom brand color (`0xRRGGBBFF`).
fn custom_accent_swatches(hex_rgba: u32, is_dark: bool) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    let raw = c(hex_rgba | 0xFF);
    let is_achromatic = raw.s < 0.08;
    let mut base = Hsla {
        h: raw.h,
        s: if is_achromatic {
            raw.s
        } else {
            raw.s.clamp(0.25, 0.96)
        },
        l: if is_dark {
            raw.l.clamp(0.42, 0.60)
        } else {
            raw.l.clamp(0.32, 0.50)
        },
        a: 1.0,
    };
    // Ensure white ink (`text.on_accent`) maintains readable WCAG contrast on high-luminance
    // hues (e.g. yellow/lime) by stepping lightness down along the brand hue.
    let white = c(0xFFFFFFFF);
    for _ in 0..16 {
        if wcag_contrast(white, base) >= 4.5 || base.l <= 0.24 {
            break;
        }
        base.l = (base.l - 0.025).max(0.24);
    }
    let top_hi = Hsla {
        l: (base.l + 0.08).min(0.80),
        ..base
    };
    let hover = Hsla {
        l: if is_dark {
            (base.l + 0.05).min(0.72)
        } else {
            (base.l - 0.05).max(0.22)
        },
        ..base
    };
    let active = Hsla {
        l: (base.l - 0.10).max(0.18),
        ..base
    };
    let selection = if is_dark { active } else { base };
    let sb_tint = base.opacity(if is_dark { 0.22 } else { 0.12 });
    // Calibrate against the worst-case surface where tinted badges/items appear
    // (`#282828` floating sidebar / L1 cards in Dark Mode, `#EFEFEF` subtle surface in Light Mode).
    let surface = if is_dark { c(0x282828FF) } else { c(0xEFEFEFFF) };
    let effective_bg = surface.blend(sb_tint);

    // Deterministically adjust lightness along the brand hue until WCAG AA (>= 4.8:1) is met.
    let mut sb_text = Hsla {
        h: base.h,
        s: if is_achromatic {
            raw.s
        } else {
            base.s.clamp(0.45, 0.95)
        },
        l: if is_dark { 0.68 } else { 0.34 },
        a: 1.0,
    };
    for _ in 0..24 {
        if wcag_contrast(sb_text, effective_bg) >= 4.8 {
            break;
        }
        if is_dark {
            sb_text.l = (sb_text.l + 0.025).min(0.96);
        } else {
            sb_text.l = (sb_text.l - 0.025).max(0.10);
        }
    }
    (base, top_hi, hover, active, selection, sb_tint, sb_text)
}

/// Returns `(base, top_hi, hover, active, selection, sidebar_tint, sidebar_text)` for each Apple system accent.
fn accent_swatches(
    accent: AccentColor,
    is_dark: bool,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    if let AccentColor::Custom(hex_rgba) = accent {
        return custom_accent_swatches(hex_rgba, is_dark);
    }
    // Official Apple macOS 27 vibrant System Colors (`Apple macOS 27 UI Kit.sketch`):
    // Pure high-chroma Apple hues with crisp Light/Dark adaptive sidebar & tinted-button ink.
    let (base, top_hi, hover, active, selection, light_ink, dark_ink) = match (accent, is_dark) {
        (AccentColor::Blue, false) => (
            0x007AFFFF, 0x268EFFFF, 0x0070F3FF, 0x005EC4FF, 0x007AFFFF, 0x005EC4FF, 0x52A8FFFF,
        ),
        (AccentColor::Blue, true) => (
            0x0A84FFFF, 0x3399FFFF, 0x2492FFFF, 0x006AD9FF, 0x0064E1FF, 0x005EC4FF, 0x52A8FFFF,
        ),
        (AccentColor::Purple, false) => (
            0xAF52DEFF, 0xC273EAFF, 0x9F42D1FF, 0x8932B8FF, 0xAF52DEFF, 0x7D28ADFF, 0xD892FFFF,
        ),
        (AccentColor::Purple, true) => (
            0xBF5AF2FF, 0xCF7BF7FF, 0xC86AF5FF, 0xA642DBFF, 0x9D42D1FF, 0x7D28ADFF, 0xD892FFFF,
        ),
        (AccentColor::Pink, false) => (
            0xFF2D55FF, 0xFF5475FF, 0xEB2148FF, 0xCC183BFF, 0xFF2D55FF, 0xBD1536FF, 0xFF7090FF,
        ),
        (AccentColor::Pink, true) => (
            0xFF375FFF, 0xFF5C7CFF, 0xFF4D70FF, 0xDB2449FF, 0xD9264BFF, 0xBD1536FF, 0xFF7090FF,
        ),
        (AccentColor::Red, false) => (
            0xFF383CFF, 0xFF5E62FF, 0xEB2A2EFF, 0xCC1F23FF, 0xFF383CFF, 0xBF1B1FFF, 0xFF6961FF,
        ),
        (AccentColor::Red, true) => (
            0xFF453AFF, 0xFF6961FF, 0xFF594FFF, 0xD93229FF, 0xD93229FF, 0xBF1B1FFF, 0xFF6961FF,
        ),
        (AccentColor::Orange, false) => (
            0xFF8D28FF, 0xFFA452FF, 0xEB7E1CFF, 0xCC6910FF, 0xFF8D28FF, 0xA64B00FF, 0xFFB340FF,
        ),
        (AccentColor::Orange, true) => (
            0xFF9F0AFF, 0xFFB338FF, 0xFFAA24FF, 0xDB8300FF, 0xD97F00FF, 0xA64B00FF, 0xFFB340FF,
        ),
        (AccentColor::Green, false) => (
            0x28B84EFF, 0x45CC69FF, 0x22A845FF, 0x1A8C38FF, 0x28B84EFF, 0x166B2DFF, 0x52E073FF,
        ),
        (AccentColor::Green, true) => (
            0x30D158FF, 0x52DE75FF, 0x42D968FF, 0x24B548FF, 0x24A845FF, 0x166B2DFF, 0x52E073FF,
        ),
        (AccentColor::Graphite, false) => (
            0x78787DFF, 0x8E8E93FF, 0x6C6C70FF, 0x58585CFF, 0x78787DFF, 0x4E4E52FF, 0xC0C0C6FF,
        ),
        (AccentColor::Graphite, true) => (
            0x8E8E93FF, 0xA2A2A7FF, 0x9A9AA0FF, 0x74747AFF, 0x6E6E73FF, 0x4E4E52FF, 0xC0C0C6FF,
        ),
        (AccentColor::Custom(_), _) => unreachable!("handled above"),
    };
    let base = c(base);
    let top_hi = c(top_hi);
    let hover = c(hover);
    let active = c(active);
    let selection = c(selection);
    let sb_tint = base.opacity(if is_dark { 0.22 } else { 0.12 });
    let sb_text = c(if is_dark { dark_ink } else { light_ink });
    (base, top_hi, hover, active, selection, sb_tint, sb_text)
}

/// Exact accent fill used by controls; picker swatches use this same source.
pub fn accent_swatch(accent: AccentColor, mode: AppearanceMode) -> Hsla {
    accent_swatches(accent, mode.is_dark()).0
}

fn c(hex_rgba: u32) -> Hsla {
    Hsla::from(rgba(hex_rgba))
}

fn light_palette(
    accent_color: AccentColor,
    is_active: bool,
    backdrop_translucent: bool,
    frost: f32,
    reduce_transparency: bool,
    increased_contrast: bool,
) -> (
    SurfaceTokens,
    GlassTokens,
    TextTokens,
    ControlTokens,
    BorderTokens,
    TrafficLightTokens,
) {
    // Pure achromatic Apple macOS 27 Light neutral backdrop (zero blue-slate cast)
    let (l0_backdrop, l0_sidebar_tint, l0_titlebar_tint) = if backdrop_translucent {
        if is_active {
            (c(0xEFEFEF28), c(0xECECEC40), c(0xF4F4F42E))
        } else {
            (c(0xF0F0F09E), c(0xEEEEEEB8), c(0xF3F3F3B0))
        }
    } else if is_active {
        (c(0xECECECFF), c(0xF0F0F0FF), c(0xF6F6F6FF))
    } else {
        (c(0xF3F3F3FF), c(0xF4F4F4FF), c(0xF8F8F8FF))
    };

    let l2_alpha = if reduce_transparency {
        1.0
    } else {
        0.88 + 0.11 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Pure Apple macOS Light canvas (`#F6F6F6` under-page + crisp `#FFFFFF` cards)
        l1_content: c(0xF6F6F6FF),
        l1_subtle: c(0xEFEFEFFF),
        l1_card: c(0xFFFFFFFF),
        l2_elevated: c(0xFFFFFFFF).opacity(l2_alpha),
        l2_inner_highlight: c(0xFFFFFFF0),
        l2_outer_hairline: if increased_contrast {
            c(0x00000066)
        } else {
            c(0x0000001A)
        },
        l2_shadow: vec![
            BoxShadow {
                color: c(0x00000012),
                offset: point(px(0.0), px(1.5)),
                blur_radius: px(4.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x00000024),
                offset: point(px(0.0), px(12.0)),
                blur_radius: px(32.0),
                spread_radius: px(-4.0),
                inset: false,
            },
        ],
        modal_scrim: c(0x0000002E),
    };

    // Official Apple macOS 27 Light labelColor ladder (pure black ink, zero slate cast)
    let text = TextTokens {
        primary: if is_active || increased_contrast {
            c(0x000000DF)
        } else {
            c(0x000000B3)
        },
        secondary: if increased_contrast {
            c(0x000000B8)
        } else if is_active {
            c(0x00000099)
        } else {
            c(0x00000092)
        },
        tertiary: if increased_contrast {
            c(0x0000009E)
        } else {
            c(0x00000066)
        },
        disabled: c(0x00000048),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0x000000DF)
        } else if increased_contrast {
            c(0x000000B0)
        } else {
            c(0x00000094)
        },
    };

    let (acc_base, acc_hi, acc_hover, acc_active, acc_sel, acc_sb_tint, acc_sb_text) =
        accent_swatches(accent_color, false);

    // Apple HIG Inactive behavior: Accent & Selection desaturate cleanly to true neutral gray.
    let (accent, accent_hi, accent_hover, accent_active, accent_shadow) = if is_active {
        (
            acc_base,
            acc_hi,
            acc_hover,
            acc_active,
            acc_base.opacity(0.24),
        )
    } else {
        (
            c(0x626262FF),
            c(0x686868FF),
            c(0x686868FF),
            c(0x545454FF),
            c(0x00000000),
        )
    };

    let (
        selection_bg,
        selection_hover_bg,
        selection_text,
        sidebar_selection_bg,
        sidebar_selection_text,
    ) = if is_active {
        (
            acc_sel,
            c(0x00000009),
            c(0xFFFFFFFF),
            acc_sb_tint,
            acc_sb_text,
        )
    } else {
        (
            c(0xDCDCDCFF),
            c(0x00000007),
            c(0x161B24F5),
            c(0x00000010),
            c(0x000000B8),
        )
    };

    let (accent_tinted_bg, accent_tinted_hover, accent_tinted_text, accent_tinted_rim) =
        if is_active {
            (
                acc_base.opacity(0.12),
                acc_base.opacity(0.18),
                acc_sb_text,
                acc_base.opacity(0.20),
            )
        } else {
            (
                c(0x0000000C),
                c(0x00000012),
                c(0x161B24B8),
                c(0x00000012),
            )
        };

    let control = ControlTokens {
        accent,
        accent_hi,
        accent_hover,
        accent_active,
        accent_shadow,
        accent_tinted_bg,
        accent_tinted_hover,
        accent_tinted_text,
        accent_tinted_rim,
        fill_secondary: c(0xFFFFFFFF),
        fill_secondary_hover: c(0xF7F7F7FF),
        fill_secondary_active: c(0xEDEDEDFF),
        track_well: c(0x0000000D),
        fill_ghost_hover: c(0x0000000A),
        fill_ghost_active: c(0x00000014),
        input_bg: c(0xFFFFFFFF),
        input_bg_disabled: c(0xF3F3F3FF),
        input_border: if increased_contrast {
            c(0x00000066)
        } else {
            c(0x00000022)
        },
        input_border_focus: if is_active {
            acc_base
        } else if increased_contrast {
            c(0x00000066)
        } else {
            c(0x00000022)
        },
        input_caret: acc_base,
        input_selection: if is_active {
            acc_base.opacity(0.22)
        } else {
            c(0x8E8E9338)
        },
        selection_bg,
        selection_hover_bg,
        selection_text,
        sidebar_selection_bg,
        sidebar_selection_text,
        focus_ring_color: if is_active {
            acc_base.opacity(if increased_contrast { 0.85 } else { 0.42 })
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.5),
        destructive: if is_active {
            c(0xFF383CFF)
        } else {
            c(0xA87070FF)
        },
        destructive_hover: c(0xE62E32FF),
        destructive_active: c(0xCC2226FF),
        destructive_tinted_bg: if is_active {
            c(0xFF383CFF).opacity(if increased_contrast { 0.18 } else { 0.13 })
        } else {
            c(0x0000000C)
        },
        destructive_tinted_hover: if is_active {
            c(0xFF383CFF).opacity(if increased_contrast { 0.25 } else { 0.19 })
        } else {
            c(0x00000012)
        },
        destructive_tinted_rim: if is_active {
            c(0xFF383CFF).opacity(if increased_contrast { 0.42 } else { 0.22 })
        } else {
            c(0x00000012)
        },
        window_close_hover: c(0xC42B1CFF),
        window_close_active: c(0xA62216FF),
    };

    let border = BorderTokens {
        // Apple 27 Separators: crisp translucent hairline by default, opaque `#C6C6C8` in Increased Contrast.
        hairline: if increased_contrast {
            c(0x9E9EA4FF)
        } else {
            c(0x00000018)
        },
        subtle: if increased_contrast {
            c(0xB8B8BEFF)
        } else {
            c(0x00000010)
        },
        control: if increased_contrast {
            c(0x76767CFF)
        } else {
            c(0x0000001F)
        },
        control_top_bevel: c(0xFFFFFFCC),
    };

    // Authentic vibrant Apple macOS Traffic Lights
    let traffic_lights = TrafficLightTokens {
        close_bg: c(0xFF5F57FF),
        close_border: c(0xE0443EFF),
        close_active: c(0xBF4942FF),
        close_glyph: c(0x4D0000CC),
        minimize_bg: c(0xFEBC2EFF),
        minimize_border: c(0xDEA123FF),
        minimize_active: c(0xBF8E22FF),
        minimize_glyph: c(0x784200CC),
        zoom_bg: c(0x28C840FF),
        zoom_border: c(0x1AAB29FF),
        zoom_active: c(0x1F9A32FF),
        zoom_glyph: c(0x004D00CC),
        inactive_bg: c(0xDCDCDCFF),
        inactive_border: c(0x00000016),
    };

    let platter_alpha = if reduce_transparency {
        1.0
    } else {
        0.58 + 0.38 * frost
    };
    let sidebar_alpha = if reduce_transparency {
        1.0
    } else if backdrop_translucent {
        0.32 + 0.60 * frost
    } else {
        // Internal floating glass composites over our calibrated luminous ambient backdrop.
        0.64 + 0.33 * frost
    };
    let specular_scale = if reduce_transparency {
        0.35
    } else {
        1.0 - 0.34 * frost
    };
    let glass = GlassTokens {
        platter_bg: c(0xFFFFFFFF).opacity(platter_alpha),
        platter_hover_bg: c(0xFFFFFFFF).opacity((platter_alpha + 0.14).min(1.0)),
        platter_outer_rim: c(0x000000FF).opacity(if increased_contrast {
            0.34
        } else if reduce_transparency {
            0.16
        } else {
            0.10
        }),
        platter_specular_rim: c(0xFFFFFFFF).opacity(0.88 * specular_scale),
        platter_specular_fade: c(0xFFFFFFFF).opacity(0.08 * specular_scale),
        platter_top_sheen: c(0xFFFFFFFF).opacity(0.0),
        platter_bottom_shade: c(0x00000000),
        // Whisper-crisp macOS desktop contact shadow (never bloated Material blur)
        platter_shadow: vec![
            BoxShadow {
                color: c(0x00000014),
                offset: point(px(0.0), px(0.5)),
                blur_radius: px(1.5),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x0000000C),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(6.0),
                spread_radius: px(-1.0),
                inset: false,
            },
        ],
        floating_sidebar_bg: c(0xF6F6F6FF).opacity(sidebar_alpha),
        floating_sidebar_shadow: vec![
            BoxShadow {
                color: c(0x0000000E),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(4.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x00000014),
                offset: point(px(0.0), px(6.0)),
                blur_radius: px(18.0),
                spread_radius: px(-3.0),
                inset: false,
            },
        ],
        thumb_bg: c(0xFFFFFFFF),
        // Apple 27 Pressed Liquid Glass Lens (`Sliders` / `Toggles` pressed state):
        // translucent refractive glass when dragging; stays solid white under Reduce Transparency.
        thumb_active_bg: if reduce_transparency {
            c(0xFFFFFFFF)
        } else {
            c(0xFFFFFF38)
        },
        thumb_outer_rim: c(0x000000FF).opacity(if increased_contrast { 0.34 } else { 0.14 }),
        thumb_specular_rim: c(0xFFFFFFFA),
        // Apple 27 official dual-layer slider/switch knob shadow (`(0, 0.5) r=4` + `(0, 4) r=10` @ 12%)
        thumb_shadow: vec![
            BoxShadow {
                color: c(0x0000001F),
                offset: point(px(0.0), px(0.5)),
                blur_radius: px(3.5),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x0000001C),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(10.0),
                spread_radius: px(-1.0),
                inset: false,
            },
        ],
        // Official Apple macOS 27 vibrant Green Switch ON (`#34C759`) & crisp light OFF track
        switch_on_bg: if is_active {
            c(0x34C759FF)
        } else {
            c(0xB8B8BEFF)
        },
        switch_off_bg: if increased_contrast {
            c(0x0000003B)
        } else {
            c(0x0000001F)
        },
    };

    (surface, glass, text, control, border, traffic_lights)
}

fn dark_palette(
    accent_color: AccentColor,
    is_active: bool,
    backdrop_translucent: bool,
    frost: f32,
    reduce_transparency: bool,
    increased_contrast: bool,
) -> (
    SurfaceTokens,
    GlassTokens,
    TextTokens,
    ControlTokens,
    BorderTokens,
    TrafficLightTokens,
) {
    // True achromatic Apple macOS 27 Dark neutral carbon charcoal (zero blue-slate cast)
    let (l0_backdrop, l0_sidebar_tint, l0_titlebar_tint) = if backdrop_translucent {
        if is_active {
            (c(0x1E1E1E36), c(0x22222252), c(0x2020203D))
        } else {
            (c(0x242424BA), c(0x262626CC), c(0x252525C4))
        }
    } else if is_active {
        (c(0x222222FF), c(0x252525FF), c(0x202020FF))
    } else {
        (c(0x282828FF), c(0x2A2A2AFF), c(0x272727FF))
    };

    let l2_alpha = if reduce_transparency {
        1.0
    } else {
        0.88 + 0.11 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Authentic macOS Dark Mode neutral carbon (#1E1E1E canvas + #282828 cards)
        l1_content: c(0x1E1E1EFF),
        l1_subtle: c(0x252525FF),
        l1_card: c(0x282828FF),
        // Clean flat Dark Mode elevated panel with crisp single 1px neutral hairline (zero halo)
        l2_elevated: c(0x2E2E2EFF).opacity(l2_alpha),
        l2_inner_highlight: c(0x00000000),
        l2_outer_hairline: if increased_contrast {
            c(0xFFFFFF44)
        } else {
            c(0xFFFFFF1C)
        },
        l2_shadow: vec![
            BoxShadow {
                color: c(0x00000055),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x000000B8),
                offset: point(px(0.0), px(14.0)),
                blur_radius: px(36.0),
                spread_radius: px(-4.0),
                inset: false,
            },
        ],
        modal_scrim: c(0x0000005C),
    };

    // Official Apple macOS 27 Dark pure white labelColor ladder
    let text = TextTokens {
        primary: if is_active || increased_contrast {
            c(0xFFFFFFEB)
        } else {
            c(0xFFFFFFC4)
        },
        secondary: if increased_contrast {
            c(0xFFFFFFCC)
        } else if is_active {
            c(0xFFFFFFA3)
        } else {
            c(0xFFFFFF94)
        },
        tertiary: if increased_contrast {
            c(0xFFFFFFB3)
        } else {
            c(0xFFFFFF5E)
        },
        disabled: c(0xFFFFFF4D),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0xFFFFFFEB)
        } else if increased_contrast {
            c(0xFFFFFFBA)
        } else {
            c(0xFFFFFF94)
        },
    };

    let (acc_base, acc_hi, acc_hover, acc_active, _acc_sel, acc_sb_tint, acc_sb_text) =
        accent_swatches(accent_color, true);

    let (accent, accent_hi, accent_hover, accent_active, accent_shadow) = if is_active {
        (
            acc_base,
            acc_hi,
            acc_hover,
            acc_active,
            acc_base.opacity(0.32),
        )
    } else {
        (
            c(0x474747FF),
            c(0x525252FF),
            c(0x555555FF),
            c(0x3D3D3DFF),
            c(0x00000000),
        )
    };

    let (
        selection_bg,
        selection_hover_bg,
        selection_text,
        sidebar_selection_bg,
        sidebar_selection_text,
    ) = if is_active {
        (
            acc_sb_tint,
            c(0xFFFFFF0B),
            acc_sb_text,
            acc_sb_tint,
            acc_sb_text,
        )
    } else {
        (
            c(0xFFFFFF16),
            c(0xFFFFFF08),
            c(0xFFFFFFB8),
            c(0xFFFFFF16),
            c(0xFFFFFFB8),
        )
    };

    let (accent_tinted_bg, accent_tinted_hover, accent_tinted_text, accent_tinted_rim) =
        if is_active {
            (
                acc_base.opacity(0.22),
                acc_base.opacity(0.30),
                acc_sb_text,
                acc_base.opacity(0.30),
            )
        } else {
            (
                c(0xFFFFFF14),
                c(0xFFFFFF1C),
                c(0xF8FAFFB8),
                c(0xFFFFFF12),
            )
        };

    let control = ControlTokens {
        accent,
        accent_hi,
        accent_hover,
        accent_active,
        accent_shadow,
        accent_tinted_bg,
        accent_tinted_hover,
        accent_tinted_text,
        accent_tinted_rim,
        fill_secondary: c(0xFFFFFF17),
        fill_secondary_hover: c(0xFFFFFF22),
        fill_secondary_active: c(0xFFFFFF12),
        track_well: c(0xFFFFFF12),
        fill_ghost_hover: c(0xFFFFFF12),
        fill_ghost_active: c(0xFFFFFF1C),
        // Authentic macOS Dark input: softly translucent lifted charcoal well, NEVER harsh pitch black or pale gray
        input_bg: c(0xFFFFFF12),
        input_bg_disabled: c(0xFFFFFF08),
        input_border: if increased_contrast {
            c(0xFFFFFF66)
        } else {
            c(0xFFFFFF1E)
        },
        input_border_focus: if is_active {
            acc_base
        } else if increased_contrast {
            c(0xFFFFFF66)
        } else {
            c(0xFFFFFF22)
        },
        input_caret: acc_base,
        input_selection: if is_active {
            acc_base.opacity(0.32)
        } else {
            c(0x8E8E9340)
        },
        selection_bg,
        selection_hover_bg,
        selection_text,
        sidebar_selection_bg,
        sidebar_selection_text,
        focus_ring_color: if is_active {
            acc_sb_text.opacity(if increased_contrast { 0.90 } else { 0.50 })
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.5),
        destructive: if is_active {
            c(0xFF453AFF)
        } else {
            c(0x8E5E5CFF)
        },
        destructive_hover: c(0xFF5C52FF),
        destructive_active: c(0xD93229FF),
        destructive_tinted_bg: if is_active {
            c(0xFF453AFF).opacity(if increased_contrast { 0.28 } else { 0.22 })
        } else {
            c(0xFFFFFF14)
        },
        destructive_tinted_hover: if is_active {
            c(0xFF453AFF).opacity(if increased_contrast { 0.36 } else { 0.30 })
        } else {
            c(0xFFFFFF1C)
        },
        destructive_tinted_rim: if is_active {
            c(0xFF453AFF).opacity(if increased_contrast { 0.48 } else { 0.30 })
        } else {
            c(0xFFFFFF12)
        },
        window_close_hover: c(0xC42B1CFF),
        window_close_active: c(0xA62216FF),
    };

    let border = BorderTokens {
        hairline: if increased_contrast {
            c(0xFFFFFF44)
        } else {
            c(0xFFFFFF1A)
        },
        subtle: if increased_contrast {
            c(0xFFFFFF30)
        } else {
            c(0xFFFFFF12)
        },
        control: if increased_contrast {
            c(0xFFFFFF4D)
        } else {
            c(0xFFFFFF1F)
        },
        control_top_bevel: c(0xFFFFFF1A),
    };

    let traffic_lights = TrafficLightTokens {
        close_bg: c(0xFF5F57FF),
        close_border: c(0xFFFFFF22),
        close_active: c(0xD94B43FF),
        close_glyph: c(0x4D0000D9),
        minimize_bg: c(0xFEBC2EFF),
        minimize_border: c(0xFFFFFF22),
        minimize_active: c(0xD69B20FF),
        minimize_glyph: c(0x784200D9),
        zoom_bg: c(0x28C840FF),
        zoom_border: c(0xFFFFFF22),
        zoom_active: c(0x1EA634FF),
        zoom_glyph: c(0x004D00D9),
        inactive_bg: c(0xFFFFFF26),
        inactive_border: c(0xFFFFFF14),
    };

    let platter_alpha = if reduce_transparency {
        1.0
    } else {
        0.44 + 0.48 * frost
    };
    let sidebar_alpha = if reduce_transparency {
        1.0
    } else if backdrop_translucent {
        0.30 + 0.62 * frost
    } else {
        0.58 + 0.38 * frost
    };
    let specular_scale = if reduce_transparency {
        0.35
    } else {
        1.0 - 0.32 * frost
    };
    let glass = GlassTokens {
        platter_bg: c(0x3E3E42FF).opacity(platter_alpha),
        platter_hover_bg: c(0x4C4C52FF).opacity((platter_alpha + 0.12).min(1.0)),
        platter_outer_rim: if increased_contrast {
            c(0xFFFFFF44)
        } else {
            c(0xFFFFFF1A)
        },
        // Calibrated to Apple macOS 27 Dark Alerts/Materials (`#FFFFFF @ ~0.20` crisp rim, never chalky)
        platter_specular_rim: c(0xFFFFFFFF).opacity(0.26 * specular_scale),
        platter_specular_fade: c(0xFFFFFFFF).opacity(0.03 * specular_scale),
        platter_top_sheen: c(0xFFFFFFFF).opacity(0.0),
        platter_bottom_shade: c(0x00000000),
        platter_shadow: vec![
            BoxShadow {
                color: c(0x00000038),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(3.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x00000044),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(12.0),
                spread_radius: px(-2.0),
                inset: false,
            },
        ],
        floating_sidebar_bg: c(0x282828FF).opacity(sidebar_alpha),
        floating_sidebar_shadow: vec![
            BoxShadow {
                color: c(0x00000040),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x00000059),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(22.0),
                spread_radius: px(-4.0),
                inset: false,
            },
        ],
        thumb_bg: c(0xFFFFFFFF),
        thumb_active_bg: if reduce_transparency {
            c(0xFFFFFFFF)
        } else {
            c(0xFFFFFF2E)
        },
        thumb_outer_rim: if increased_contrast {
            c(0xFFFFFF55)
        } else {
            c(0x00000052)
        },
        thumb_specular_rim: c(0xFFFFFFF5),
        thumb_shadow: vec![
            BoxShadow {
                color: c(0x00000048),
                offset: point(px(0.0), px(0.5)),
                blur_radius: px(3.5),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x00000040),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(11.0),
                spread_radius: px(-1.0),
                inset: false,
            },
        ],
        switch_on_bg: if is_active {
            c(0x30D158FF).opacity(0.26)
        } else {
            c(0xFFFFFF1E)
        },
        switch_off_bg: if increased_contrast {
            c(0xFFFFFF44)
        } else {
            c(0xFFFFFF28)
        },
    };

    (surface, glass, text, control, border, traffic_lights)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(foreground: Hsla, background: Hsla) -> f32 {
        fn luminance(c: gpui::Rgba) -> f32 {
            let linear = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
        }
        let bg = gpui::Rgba::from(background);
        let fg = bg.blend(gpui::Rgba::from(foreground));
        let (a, b) = (luminance(fg), luminance(bg));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn readable_palette_across_every_accent_appearance_and_window_state() {
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            for accent in AccentColor::ALL.iter().copied() {
                for activity in [WindowActivity::Active, WindowActivity::Inactive] {
                    let t = resolve_tokens_full(DesignLanguage::Macos27LiquidGlass, accent, mode, activity, false, 0.45, false, false);
                    for surface in [t.surface.l1_content, t.surface.l1_card] {
                        assert!(
                            contrast(t.text.primary, surface) >= 4.5,
                            "{mode:?} {accent:?} {activity:?} primary"
                        );
                        assert!(
                            contrast(t.text.secondary, surface) >= 4.5,
                            "{mode:?} {accent:?} {activity:?} secondary"
                        );
                    }
                    assert!(
                        contrast(t.text.titlebar, t.surface.l0_titlebar_tint) >= 4.5,
                        "{mode:?} {accent:?} {activity:?} titlebar"
                    );
                    let sidebar_bg = t.surface.l1_content.blend(t.control.sidebar_selection_bg);
                    assert!(
                        contrast(t.control.sidebar_selection_text, sidebar_bg) >= 4.5,
                        "{mode:?} {accent:?} {activity:?} sidebar"
                    );
                    assert!(
                        contrast(t.destructive_ink(), t.surface.l1_content) >= 4.5,
                        "{mode:?} {accent:?} {activity:?} destructive_ink"
                    );
                    assert!(
                        contrast(t.text.on_accent, t.control.destructive) >= 3.0,
                        "{mode:?} {accent:?} {activity:?} destructive fill"
                    );
                    let sel_bg = t.surface.l1_content.blend(t.control.selection_bg);
                    assert!(
                        contrast(t.control.selection_text, sel_bg) >= 2.2,
                        "{mode:?} {accent:?} {activity:?} selection"
                    );
                }
            }
        }
    }

    #[test]
    fn inactive_state_desaturates_accent_and_selection() {
        let active = resolve_tokens(AppearanceMode::Light, WindowActivity::Active, true, false);
        let inactive = resolve_tokens(AppearanceMode::Light, WindowActivity::Inactive, true, false);

        // Active Apple Blue must stay vibrant (pure macOS hue, never washed-out gray)
        assert!(active.control.accent.s > 0.70, "active blue should stay vibrant, got s={}", active.control.accent.s);
        assert!(inactive.control.accent.s < 0.15);

        assert!(active.control.selection_bg.s > 0.70);
        assert!(inactive.control.selection_bg.s < 0.15);

        assert!(inactive.text.titlebar.a < active.text.titlebar.a);
    }

    #[test]
    fn opaque_fallback_raises_l0_alpha_to_full() {
        let mica = resolve_tokens(AppearanceMode::Dark, WindowActivity::Active, true, false);
        let opaque = resolve_tokens(AppearanceMode::Dark, WindowActivity::Active, false, false);

        assert!(mica.surface.l0_backdrop.a < 0.5);
        assert!((opaque.surface.l0_backdrop.a - 1.0).abs() < 1e-4);
    }

    #[test]
    fn reduce_transparency_forces_fully_opaque_glass_surfaces() {
        use crate::tokens::GlassClarity;

        let clear = resolve_tokens_full(
            DesignLanguage::Macos27LiquidGlass,
            AccentColor::Blue,
            AppearanceMode::Light,
            WindowActivity::Active,
            true,
            GlassClarity::Clear.frost(),
            false,
            false,
        );
        let tinted = resolve_tokens_full(
            DesignLanguage::Macos27LiquidGlass,
            AccentColor::Blue,
            AppearanceMode::Light,
            WindowActivity::Active,
            true,
            GlassClarity::Tinted.frost(),
            false,
            false,
        );
        let opaque = resolve_tokens_full(
            DesignLanguage::Macos27LiquidGlass,
            AccentColor::Blue,
            AppearanceMode::Light,
            WindowActivity::Active,
            true,
            GlassClarity::Clear.frost(),
            true,
            false,
        );

        assert!(clear.glass.platter_bg.a < tinted.glass.platter_bg.a);
        assert!(clear.glass.floating_sidebar_bg.a < tinted.glass.floating_sidebar_bg.a);
        assert!((opaque.glass.platter_bg.a - 1.0).abs() < 1e-4);
        assert!((opaque.glass.floating_sidebar_bg.a - 1.0).abs() < 1e-4);
        assert!((opaque.surface.l2_elevated.a - 1.0).abs() < 1e-4);
    }

    #[test]
    fn increased_contrast_raises_border_and_secondary_ink_legibility() {
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            let normal = resolve_tokens_with_contrast(
                DesignLanguage::Macos27LiquidGlass,
                AccentColor::Blue,
                mode,
                WindowActivity::Active,
                false,
                0.45,
                false,
                false,
                false,
            );
            let high = resolve_tokens_with_contrast(
                DesignLanguage::Macos27LiquidGlass,
                AccentColor::Blue,
                mode,
                WindowActivity::Active,
                false,
                0.45,
                false,
                true,
                false,
            );
            assert!(high.increased_contrast);
            assert!(
                contrast(high.border.hairline, high.surface.l1_content)
                    > contrast(normal.border.hairline, normal.surface.l1_content),
                "{mode:?} hairline contrast should increase"
            );
            assert!(
                contrast(high.text.secondary, high.surface.l1_content)
                    > contrast(normal.text.secondary, normal.surface.l1_content),
                "{mode:?} secondary text contrast should increase"
            );
            assert!(
                contrast(high.control.input_border, high.surface.l1_content)
                    > contrast(normal.control.input_border, normal.surface.l1_content),
                "{mode:?} input border contrast should increase"
            );
        }
    }

    #[test]
    fn macos27_material_thickness_increases_monotonically_and_goes_opaque_under_reduce_transparency() {
        use crate::tokens::MaterialThickness;
        let tiers = [
            MaterialThickness::UltraThin,
            MaterialThickness::Thin,
            MaterialThickness::Regular,
            MaterialThickness::Thick,
            MaterialThickness::UltraThick,
        ];
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            let normal = resolve_tokens(mode, WindowActivity::Active, true, false);
            let mut prev = 0.0f32;
            for tier in tiers {
                let a = normal.material_fill(tier).a;
                assert!(a > prev, "{mode:?} {tier:?} alpha={a} should exceed {prev}");
                prev = a;
            }
            let opaque = resolve_tokens_full(
                DesignLanguage::Macos27LiquidGlass,
                AccentColor::Blue,
                mode,
                WindowActivity::Active,
                true,
                0.45,
                true,
                false,
            );
            for tier in tiers {
                assert!((opaque.material_fill(tier).a - 1.0).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn non_finite_glass_frost_falls_back_cleanly_without_nan_poisoning() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let t = resolve_tokens_with_contrast(
                DesignLanguage::Macos27LiquidGlass,
                AccentColor::Blue,
                AppearanceMode::Light,
                WindowActivity::Active,
                false,
                bad,
                false,
                false,
                false,
            );
            assert!(t.glass_frost.is_finite());
            assert!(t.surface.l2_elevated.a.is_finite());
            assert!(t.glass.platter_bg.a.is_finite());
        }
    }

    #[test]
    fn glass_rims_and_specular_highlights_avoid_double_alpha_collapse() {
        for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
            let t = resolve_tokens(mode, WindowActivity::Active, false, false);
            assert!(t.glass.platter_outer_rim.a >= 0.10, "{mode:?} platter_outer_rim too faint: {}", t.glass.platter_outer_rim.a);
            assert!(t.glass.thumb_outer_rim.a >= 0.12, "{mode:?} thumb_outer_rim too faint: {}", t.glass.thumb_outer_rim.a);
            assert!(t.glass.platter_specular_rim.a >= 0.20, "{mode:?} platter_specular_rim too faint: {}", t.glass.platter_specular_rim.a);
        }
    }

    #[test]
    fn custom_brand_accent_colors_remain_readable_in_light_and_dark() {
        let brands = [
            AccentColor::custom_hex(0x00C7BE), // Teal
            AccentColor::custom_hex(0x5E5CE6), // Indigo
            AccentColor::custom_hex(0xD4A017), // Gold
            AccentColor::custom_hex(0xFFE600), // Bright Yellow
            AccentColor::custom_hex(0x808080), // Neutral Gray (must stay achromatic)
            AccentColor::custom_rgb(16, 185, 129), // Emerald
        ];
        for accent in brands {
            for mode in [AppearanceMode::Light, AppearanceMode::Dark] {
                let t = resolve_tokens_full(
                    DesignLanguage::Macos27LiquidGlass,
                    accent,
                    mode,
                    WindowActivity::Active,
                    false,
                    0.45,
                    false,
                    false,
                );
                let sb_bg = t.surface.l1_card.blend(t.control.sidebar_selection_bg);
                assert!(
                    contrast(t.control.sidebar_selection_text, sb_bg) >= 4.5,
                    "{mode:?} {accent:?} custom brand sidebar contrast failed"
                );
                assert!(
                    contrast(t.text.on_accent, t.control.accent) >= 4.5,
                    "{mode:?} {accent:?} custom brand on_accent contrast failed"
                );
            }
        }
        // Neutral gray custom accent must remain achromatic (not forced red)
        let gray_t = resolve_tokens_full(
            DesignLanguage::Macos27LiquidGlass,
            AccentColor::custom_hex(0x808080),
            AppearanceMode::Light,
            WindowActivity::Active,
            false,
            0.45,
            false,
            false,
        );
        assert!(gray_t.control.accent.s < 0.08);
        assert!(gray_t.control.sidebar_selection_text.s < 0.08);
    }
}
