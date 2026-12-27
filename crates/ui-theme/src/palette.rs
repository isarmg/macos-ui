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
    let base = match (accent, is_dark) {
        (AccentColor::Blue, false) => c(0x007AFFFF),
        (AccentColor::Blue, true) => c(0x0A84FFFF),
        (AccentColor::Purple, false) => c(0x8944ABFF),
        (AccentColor::Purple, true) => c(0xBF5AF2FF),
        (AccentColor::Pink, false) => c(0xD83B8AFF),
        (AccentColor::Pink, true) => c(0xFF375FFF),
        (AccentColor::Red, false) => c(0xD93025FF),
        (AccentColor::Red, true) => c(0xFF453AFF),
        (AccentColor::Orange, false) => c(0xE06C00FF),
        (AccentColor::Orange, true) => c(0xFF9F0AFF),
        (AccentColor::Green, false) => c(0x248A3DFF),
        (AccentColor::Green, true) => c(0x30D158FF),
        (AccentColor::Graphite, false) => c(0x78787DFF),
        (AccentColor::Graphite, true) => c(0x8E8E93FF),
    };
    // Subtle macOS vertical button highlight (restrained +6% lightness, never glossy plastic)
    let top_hi = Hsla {
        l: (base.l + if is_dark { 0.06 } else { 0.07 }).min(0.82),
        ..base
    };
    let hover = if is_dark {
        Hsla {
            l: (base.l + 0.05).min(0.82),
            ..base
        }
    } else {
        Hsla {
            l: (base.l + 0.03).min(0.76),
            ..base
        }
    };
    let active = if is_dark {
        Hsla {
            l: (base.l - 0.08).max(0.18),
            ..base
        }
    } else {
        Hsla {
            l: (base.l - 0.09).max(0.15),
            ..base
        }
    };
    // macOS Dark Mode selectedContentBackgroundColor is deeper/calmer for comfortable white-text legibility
    let selection = if is_dark && matches!(accent, AccentColor::Blue) {
        c(0x0059D6FF)
    } else {
        base
    };
    let sb_tint = base.opacity(if is_dark { 0.22 } else { 0.12 });
    let sb_text = if is_dark {
        Hsla {
            l: (base.l + 0.14).min(0.88),
            ..base
        }
    } else {
        Hsla {
            l: (base.l - 0.04).max(0.22),
            ..base
        }
    };
    (base, top_hi, hover, active, selection, sb_tint, sb_text)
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
    // True achromatic Apple macOS Light neutral backdrop (zero blue-slate tint)
    let (l0_backdrop, l0_sidebar_tint, l0_titlebar_tint) = if backdrop_translucent {
        if is_active {
            (c(0xEFEFEF28), c(0xECECEC40), c(0xF4F4F42E))
        } else {
            (c(0xF0F0F09E), c(0xEEEEEEB8), c(0xF3F3F3B0))
        }
    } else if is_active {
        (c(0xECECECFF), c(0xEAEAEAFF), c(0xF2F2F2FF))
    } else {
        (c(0xF3F3F3FF), c(0xF1F1F1FF), c(0xF5F5F5FF))
    };

    let l2_alpha = if reduce_transparency {
        1.0
    } else {
        0.54 + 0.42 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Pure Apple Light canvas (`#F6F6F6` under-page + crisp `#FFFFFF` grouped cards)
        l1_content: c(0xF6F6F6FF),
        l1_subtle: c(0xEFEFEFFF),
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

    // Official Apple macOS labelColor opacity ladder (85% / 50% / 26%)
    let text = TextTokens {
        primary: if is_active {
            c(0x000000D9)
        } else {
            c(0x00000099)
        },
        secondary: if is_active {
            c(0x00000080)
        } else {
            c(0x00000060)
        },
        tertiary: c(0x00000045),
        disabled: c(0x00000038),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0x000000D9)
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
            c(0xDDDDDDFF),
            c(0xE6E6E6FF),
            c(0xD4D4D4FF),
            c(0xC8C8C8FF),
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
            c(0x000000D9),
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
                c(0x00000080),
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
        input_border: c(0x00000020),
        input_border_focus: if is_active {
            acc_base
        } else {
            c(0x00000020)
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
            acc_base.opacity(0.36)
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.0),
        destructive: if is_active {
            c(0xFF3B30FF)
        } else {
            c(0xC99794FF)
        },
        destructive_hover: c(0xE03126FF),
        destructive_active: c(0xC4281FFF),
        window_close_hover: c(0xC42B1CFF),
        window_close_active: c(0xA62216FF),
    };

    let border = BorderTokens {
        hairline: c(0x00000018),
        subtle: c(0x00000010),
        control: c(0x0000001F),
        control_top_bevel: c(0xFFFFFFCC),
    };

    let traffic_lights = TrafficLightTokens {
        close_bg: c(0xFF5F57FF),
        close_border: c(0xE0443EFF),
        close_active: c(0xBF4942FF),
        close_glyph: c(0x4D0000CC),
        minimize_bg: c(0xFEBC2EFF),
        minimize_border: c(0xD89E24FF),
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
        0.42 + 0.54 * frost
    };
    let sidebar_alpha = if reduce_transparency || !backdrop_translucent {
        1.0
    } else {
        0.34 + 0.60 * frost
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
            c(0x34C759FF)
        } else {
            c(0xB8B8B8FF)
        },
        switch_off_bg: c(0x00000022),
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
    // True achromatic Apple macOS Dark neutral carbon charcoal (zero blue-slate tint!)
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
        0.56 + 0.40 * frost
    };
    let surface = SurfaceTokens {
        l0_backdrop,
        l0_sidebar_tint,
        l0_titlebar_tint,
        // Authentic macOS Dark Mode neutral carbon (#1E1E1E canvas + #282828 grouped cards)
        l1_content: c(0x1E1E1EFF),
        l1_subtle: c(0x252525FF),
        l1_card: c(0x282828FF),
        l2_elevated: c(0x2C2C2CFF).opacity(l2_alpha),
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
                color: c(0x00000080),
                offset: point(px(0.0), px(14.0)),
                blur_radius: px(36.0),
                spread_radius: px(-4.0),
                inset: false,
            },
        ],
        modal_scrim: c(0x0000005C),
    };

    // Official Apple macOS Dark labelColor opacity ladder (85% / 55% / 26%)
    let text = TextTokens {
        primary: if is_active {
            c(0xFFFFFFD9)
        } else {
            c(0xFFFFFF99)
        },
        secondary: if is_active {
            c(0xFFFFFF8C)
        } else {
            c(0xFFFFFF60)
        },
        tertiary: c(0xFFFFFF45),
        disabled: c(0xFFFFFF38),
        on_accent: c(0xFFFFFFFF),
        titlebar: if is_active {
            c(0xFFFFFFD9)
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
            c(0xFFFFFFD9),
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
                c(0xFFFFFF8C),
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
        input_border: c(0xFFFFFF1F),
        input_border_focus: if is_active {
            acc_base
        } else {
            c(0xFFFFFF1F)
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
            acc_base.opacity(0.42)
        } else {
            c(0x00000000)
        },
        focus_ring_width: px(3.0),
        destructive: if is_active {
            c(0xFF453AFF)
        } else {
            c(0x8C5350FF)
        },
        destructive_hover: c(0xFF5D53FF),
        destructive_active: c(0xDF382EFF),
        window_close_hover: c(0xC42B1CFF),
        window_close_active: c(0xA62216FF),
    };

    let border = BorderTokens {
        hairline: c(0xFFFFFF1A),
        subtle: c(0xFFFFFF12),
        control: c(0xFFFFFF1F),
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
        0.22 + 0.68 * frost
    };
    let sidebar_alpha = if reduce_transparency || !backdrop_translucent {
        1.0
    } else {
        0.30 + 0.64 * frost
    };
    let specular_scale = if reduce_transparency {
        0.35
    } else {
        1.0 - 0.32 * frost
    };
    let glass = GlassTokens {
        platter_bg: c(0x383838FF).opacity(platter_alpha),
        platter_hover_bg: c(0x4A4A4AFF).opacity((platter_alpha + 0.14).min(1.0)),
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
        thumb_bg: c(0xF5F5F5FF),
        thumb_active_bg: c(0xFFFFFFFF),
        thumb_outer_rim: c(0x00000052),
        thumb_specular_rim: c(0xFFFFFFD9),
        thumb_shadow: vec![BoxShadow {
            color: c(0x00000052),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.5),
            spread_radius: px(0.0),
            inset: false,
        }],
        switch_on_bg: if is_active {
            c(0x30D158FF)
        } else {
            c(0x4E4E4EFF)
        },
        switch_off_bg: c(0xFFFFFF22),
    };

    (surface, glass, text, control, border, traffic_lights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_state_desaturates_accent_and_selection() {
        let active = resolve_tokens(AppearanceMode::Light, WindowActivity::Active, true, false);
        let inactive = resolve_tokens(AppearanceMode::Light, WindowActivity::Inactive, true, false);

        assert!(active.control.accent.s > 0.7);
        assert!(inactive.control.accent.s < 0.15);

        assert!(active.control.selection_bg.s > 0.7);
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
