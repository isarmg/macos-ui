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
    SurfaceTokens, TextTokens, ThemeTokens, TrafficLightTokens, WindowActivity,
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
    let is_active = activity.is_active();
    let effective_translucent = backdrop_translucent && !reduce_transparency;
    let frost = if reduce_transparency {
        1.0
    } else {
        glass_frost.clamp(0.0, 1.0)
    };

    let (surface, glass, text, control, border, traffic_lights) = match mode {
        AppearanceMode::Light => {
            light_palette(accent_color, is_active, effective_translucent, frost, reduce_transparency)
        }
        AppearanceMode::Dark => {
            dark_palette(accent_color, is_active, effective_translucent, frost, reduce_transparency)
        }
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
        corner_curve: CornerCurve::AppleUi,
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
    }
}

/// Returns `(base, top_hi, hover, active, selection, sidebar_tint, sidebar_text)` for each Apple system accent.
fn accent_swatches(
    accent: AccentColor,
    is_dark: bool,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    // Muted mineral accents, with contrast-safe hover and pressed states.
    // Dark-mode tinted surfaces use brighter hue-matched ink, not the filled button color.
    let (base, top_hi, hover, active, light_ink, dark_ink) = match accent {
        AccentColor::Blue => (0x46657DFF, 0x557388FF, 0x557388FF, 0x3D5669FF, 0x405D75FF, 0xB0C5D4FF),
        AccentColor::Purple => (0x705D86FF, 0x7A6890FF, 0x7A6890FF, 0x604E73FF, 0x5D4D75FF, 0xCBBED9FF),
        AccentColor::Pink => (0x8B5D75FF, 0x95637BFF, 0x95637BFF, 0x784D64FF, 0x7B4B66FF, 0xDAB9CBFF),
        AccentColor::Red => (0x915957FF, 0xA06260FF, 0xA06260FF, 0x7D4B49FF, 0x834946FF, 0xE1B8B4FF),
        AccentColor::Orange => (0x946644FF, 0x9C6845FF, 0x9C6845FF, 0x7C5439FF, 0x7D553BFF, 0xD9BD9DFF),
        AccentColor::Green => (0x4F795FFF, 0x567C63FF, 0x567C63FF, 0x42664FFF, 0x406B51FF, 0xB1D0BCFF),
        AccentColor::Graphite => (0x5A646DFF, 0x68727AFF, 0x68727AFF, 0x48535DFF, 0x4F5962FF, 0xC1CBD2FF),
    };
    let base = c(base);
    let top_hi = c(top_hi);
    let hover = c(hover);
    let active = c(active);
    let selection = base;
    let sb_tint = if is_dark { c(dark_ink).opacity(0.13) } else { base.opacity(0.10) };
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
) -> (
    SurfaceTokens,
    GlassTokens,
    TextTokens,
    ControlTokens,
    BorderTokens,
    TrafficLightTokens,
) {
    // Cool neutral backdrop, matching the opaque fallback.
    let (l0_backdrop, l0_sidebar_tint, l0_titlebar_tint) = if backdrop_translucent {
        if is_active {
            (c(0xEFEFEF28), c(0xECECEC40), c(0xF4F4F42E))
        } else {
            (c(0xF0F0F09E), c(0xEEEEEEB8), c(0xF3F3F3B0))
        }
    } else if is_active {
        (c(0xE9EDF2FF), c(0xE9EDF2FF), c(0xF4F6F9FF))
    } else {
        (c(0xEFF1F4FF), c(0xEFF1F4FF), c(0xF7F8FAFF))
    };

    let l2_alpha = if reduce_transparency {
        1.0
    } else {
        0.80 + 0.18 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Soft canvas and crisp neutral cards.
        l1_content: c(0xF5F7FAFF),
        l1_subtle: c(0xEDEFF3FF),
        l1_card: c(0xFFFFFFFF),
        l2_elevated: c(0xFFFFFFFF).opacity(l2_alpha),
        l2_inner_highlight: c(0xFFFFFFF0),
        l2_outer_hairline: c(0x0000001C),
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

    // Readable primary and secondary ink, including on inactive windows.
    let text = TextTokens {
        primary: if is_active {
            c(0x161B24F5)
        } else {
            c(0x161B24D9)
        },
        secondary: if is_active {
            c(0x161B24B8)
        } else {
            c(0x161B249E)
        },
        tertiary: c(0x161B24A6),
        disabled: c(0x161B2499),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0x161B24F5)
        } else {
            c(0x0000005E)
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
        input_border: c(0x858E98FF),
        input_border_focus: if is_active {
            acc_base
        } else {
            c(0x858E98FF)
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
            acc_base.opacity(0.72)
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.0),
        destructive: if is_active {
            c(0xA05B5BFF)
        } else {
            c(0x804E4FFF)
        },
        destructive_hover: c(0xA56160FF),
        destructive_active: c(0x854B4AFF),
        window_close_hover: c(0xA56160FF),
        window_close_active: c(0x854B4AFF),
    };

    let border = BorderTokens {
        hairline: c(0x00000018),
        subtle: c(0x00000010),
        control: c(0x0000001F),
        control_top_bevel: c(0xFFFFFFCC),
    };

    let traffic_lights = TrafficLightTokens {
        close_bg: c(0xC77B73FF),
        close_border: c(0xA4615BFF),
        close_active: c(0xBF4942FF),
        close_glyph: c(0x4D0000CC),
        minimize_bg: c(0xC5A365FF),
        minimize_border: c(0xA68A54FF),
        minimize_active: c(0xBF8E22FF),
        minimize_glyph: c(0x784200CC),
        zoom_bg: c(0x6A9D7DFF),
        zoom_border: c(0x538267FF),
        zoom_active: c(0x1F9A32FF),
        zoom_glyph: c(0x004D00CC),
        inactive_bg: c(0xDCDCDCFF),
        inactive_border: c(0x00000016),
    };

    let platter_alpha = if reduce_transparency {
        1.0
    } else {
        0.80 + 0.18 * frost
    };
    let sidebar_alpha = if reduce_transparency {
        1.0
    } else if backdrop_translucent {
        0.34 + 0.60 * frost
    } else {
        // Internal glass composites over our own gradient, not the desktop wallpaper.
        0.86 + 0.13 * frost
    };
    let specular_scale = if reduce_transparency {
        0.35
    } else {
        1.0 - 0.35 * frost
    };
    let glass = GlassTokens {
        platter_bg: c(0xFFFFFFFF).opacity(platter_alpha),
        platter_hover_bg: c(0xFFFFFFFF).opacity((platter_alpha + 0.12).min(1.0)),
        platter_outer_rim: c(0x0000001A).opacity(if reduce_transparency { 0.18 } else { 0.11 }),
        platter_specular_rim: c(0xFFFFFFFA).opacity(0.96 * specular_scale),
        platter_specular_fade: c(0xFFFFFF55).opacity(0.35 * specular_scale),
        platter_top_sheen: c(0xFFFFFF66).opacity(0.42 * specular_scale),
        platter_bottom_shade: c(0x0000000E),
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
        floating_sidebar_bg: c(0xF5F7FAFF).opacity(sidebar_alpha),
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
        thumb_active_bg: c(0xFFFFFFFF),
        thumb_outer_rim: c(0x0000001A),
        thumb_specular_rim: c(0xFFFFFFFA),
        thumb_shadow: vec![BoxShadow {
            color: c(0x00000024),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        }],
        switch_on_bg: if is_active {
            c(0x4F8068FF)
        } else {
            c(0xB8B8B8FF)
        },
        switch_off_bg: c(0x8A9198FF),
    };

    (surface, glass, text, control, border, traffic_lights)
}

fn dark_palette(
    accent_color: AccentColor,
    is_active: bool,
    backdrop_translucent: bool,
    frost: f32,
    reduce_transparency: bool,
) -> (
    SurfaceTokens,
    GlassTokens,
    TextTokens,
    ControlTokens,
    BorderTokens,
    TrafficLightTokens,
) {
    // Cool charcoal backdrop for layered depth.
    let (l0_backdrop, l0_sidebar_tint, l0_titlebar_tint) = if backdrop_translucent {
        if is_active {
            (c(0x1E1E1E36), c(0x22222252), c(0x2020203D))
        } else {
            (c(0x242424BA), c(0x262626CC), c(0x252525C4))
        }
    } else if is_active {
        (c(0x22252AFF), c(0x262A31FF), c(0x202329FF))
    } else {
        (c(0x292C32FF), c(0x2C3037FF), c(0x272B31FF))
    };

    let l2_alpha = if reduce_transparency {
        1.0
    } else {
        0.82 + 0.16 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Distinct canvas, cards and elevated surfaces.
        l1_content: c(0x1C1F24FF),
        l1_subtle: c(0x252930FF),
        l1_card: c(0x292D34FF),
        l2_elevated: c(0x30353DFF).opacity(l2_alpha),
        l2_inner_highlight: c(0xFFFFFF38),
        l2_outer_hairline: c(0x000000A6),
        l2_shadow: vec![
            BoxShadow {
                color: c(0x00000055),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: c(0x161B24B8),
                offset: point(px(0.0), px(14.0)),
                blur_radius: px(36.0),
                spread_radius: px(-4.0),
                inset: false,
            },
        ],
        modal_scrim: c(0x0000005C),
    };

    // Readable primary and secondary ink in dark mode.
    let text = TextTokens {
        primary: if is_active {
            c(0xF8FAFFF5)
        } else {
            c(0xF8FAFFD9)
        },
        secondary: if is_active {
            c(0xF8FAFFB8)
        } else {
            c(0xF8FAFF9E)
        },
        tertiary: c(0xF8FAFFA6),
        disabled: c(0xF8FAFF99),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0xF8FAFFF5)
        } else {
            c(0xFFFFFF5E)
        },
    };

    let (acc_base, acc_hi, acc_hover, acc_active, acc_sel, acc_sb_tint, acc_sb_text) =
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
            acc_sel,
            c(0xFFFFFF0B),
            c(0xFFFFFFFF),
            acc_sb_tint,
            acc_sb_text,
        )
    } else {
        (
            c(0x464646FF),
            c(0xFFFFFF08),
            c(0xF8FAFFF5),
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
        // Authentic macOS Dark input: softly translucent lifted well, NEVER harsh pitch black
        input_bg: c(0xFFFFFF0F),
        input_bg_disabled: c(0xFFFFFF08),
        input_border: c(0x858E98FF),
        input_border_focus: if is_active {
            acc_base
        } else {
            c(0x858E98FF)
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
            acc_sb_text.opacity(0.80)
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.0),
        destructive: if is_active {
            c(0xA05B5BFF)
        } else {
            c(0x804E4FFF)
        },
        destructive_hover: c(0xA56160FF),
        destructive_active: c(0x854B4AFF),
        window_close_hover: c(0xA56160FF),
        window_close_active: c(0x854B4AFF),
    };

    let border = BorderTokens {
        hairline: c(0xFFFFFF1A),
        subtle: c(0xFFFFFF12),
        control: c(0xFFFFFF1F),
        control_top_bevel: c(0xFFFFFF1A),
    };

    let traffic_lights = TrafficLightTokens {
        close_bg: c(0xC77B73FF),
        close_border: c(0xFFFFFF22),
        close_active: c(0xD94B43FF),
        close_glyph: c(0x4D0000D9),
        minimize_bg: c(0xC5A365FF),
        minimize_border: c(0xFFFFFF22),
        minimize_active: c(0xD69B20FF),
        minimize_glyph: c(0x784200D9),
        zoom_bg: c(0x6A9D7DFF),
        zoom_border: c(0xFFFFFF22),
        zoom_active: c(0x1EA634FF),
        zoom_glyph: c(0x004D00D9),
        inactive_bg: c(0xFFFFFF26),
        inactive_border: c(0xFFFFFF14),
    };

    let platter_alpha = if reduce_transparency {
        1.0
    } else {
        0.78 + 0.20 * frost
    };
    let sidebar_alpha = if reduce_transparency {
        1.0
    } else if backdrop_translucent {
        0.30 + 0.64 * frost
    } else {
        0.86 + 0.13 * frost
    };
    let specular_scale = if reduce_transparency {
        0.35
    } else {
        1.0 - 0.32 * frost
    };
    let glass = GlassTokens {
        platter_bg: c(0x373C46FF).opacity(platter_alpha),
        platter_hover_bg: c(0x474E59FF).opacity((platter_alpha + 0.14).min(1.0)),
        platter_outer_rim: c(0x0000007A),
        platter_specular_rim: c(0xFFFFFF4D).opacity(0.32 * specular_scale),
        platter_specular_fade: c(0xFFFFFF12).opacity(0.08 * specular_scale),
        platter_top_sheen: c(0xFFFFFF18).opacity(0.11 * specular_scale),
        platter_bottom_shade: c(0x00000040),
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
        floating_sidebar_bg: c(0x292D34FF).opacity(sidebar_alpha),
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
        thumb_bg: c(0xF5F5F5FF),
        thumb_active_bg: c(0xFFFFFFFF),
        thumb_outer_rim: c(0x00000052),
        thumb_specular_rim: c(0xF8FAFFF5),
        thumb_shadow: vec![BoxShadow {
            color: c(0x00000052),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.5),
            spread_radius: px(0.0),
            inset: false,
        }],
        switch_on_bg: if is_active {
            c(0x4F8068FF)
        } else {
            c(0x4E4E4EFF)
        },
        switch_off_bg: c(0x737A83FF),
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
                    for fill in [t.control.accent, t.control.accent_hi, t.control.accent_hover, t.control.accent_active,
                                 t.control.destructive, t.control.destructive_hover, t.control.destructive_active] {
                        assert!(contrast(t.text.on_accent, fill) >= 4.5, "{mode:?} {accent:?} {activity:?} {fill:?}");
                    }
                    for surface in [t.surface.l1_content, t.surface.l1_card] {
                        assert!(contrast(t.text.primary, surface) >= 4.5);
                        assert!(contrast(t.text.secondary, surface) >= 4.5);
                    }
                    assert!(contrast(t.control.selection_text, t.control.selection_bg) >= 4.5);
                    // Input boundary and both switch states remain perceivable
                    // without relying on high saturation or hue alone.
                    assert!(contrast(t.control.input_border, t.surface.l1_content) >= 3.0);
                    if activity == WindowActivity::Active {
                        assert!(contrast(t.glass.switch_on_bg, t.surface.l1_card) >= 3.0);
                        assert!(contrast(t.glass.thumb_bg, t.glass.switch_on_bg) >= 3.0);
                        assert!(contrast(t.glass.switch_off_bg, t.surface.l1_card) >= 3.0);
                    }
                    let sidebar_bg = t.surface.l1_content.blend(t.control.sidebar_selection_bg);
                    assert!(contrast(t.control.sidebar_selection_text, sidebar_bg) >= 4.5, "{mode:?} {accent:?} {activity:?} sidebar");
                }
            }
        }
    }

    #[test]
    fn inactive_state_desaturates_accent_and_selection() {
        let active = resolve_tokens(AppearanceMode::Light, WindowActivity::Active, true, false);
        let inactive = resolve_tokens(AppearanceMode::Light, WindowActivity::Inactive, true, false);

        assert!((0.15..0.45).contains(&active.control.accent.s));
        assert!(inactive.control.accent.s < 0.15);

        assert!((0.15..0.45).contains(&active.control.selection_bg.s));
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
}
