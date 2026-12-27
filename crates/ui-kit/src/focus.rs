//! Soft macOS 27 double-layer keyboard focus ring helpers.
//!
//! Draws a crisp `1.5px` separation ring (`l1_content`) followed by a soft `3.5px`
//! translucent Accent halo via GPUI `.focus_visible(...)`, so focus rings remain razor-sharp
//! even around Accent-filled Primary buttons while staying invisible on pointer clicks.

use gpui::{BoxShadow, StyleRefinement, Styled, point, px};
use ui_theme::ThemeTokens;

/// Builds the macOS 27 double-layer focus halo box-shadow for active keyboard focus.
pub fn focus_ring_shadow(tokens: &ThemeTokens) -> Vec<BoxShadow> {
    if tokens.control.focus_ring_color.a <= 0.001 {
        return Vec::new();
    }
    let outer_spread = px(f32::from(tokens.control.focus_ring_width) + 1.0);
    vec![
        // Crisp 1.5px separation gap so Accent rings never bleed into Accent buttons
        BoxShadow {
            color: tokens.surface.l1_content,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(1.5),
            inset: false,
        },
        // Soft translucent Accent halo
        BoxShadow {
            color: tokens.control.focus_ring_color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(1.0),
            spread_radius: outer_spread,
            inset: false,
        },
    ]
}

/// Applies the soft focus ring refinement inside `.focus_visible(|s| apply_focus_ring(s, tokens))`.
pub fn apply_focus_ring(style: StyleRefinement, tokens: &ThemeTokens) -> StyleRefinement {
    let shadows = focus_ring_shadow(tokens);
    if shadows.is_empty() {
        style
    } else {
        style.shadow(shadows)
    }
}
