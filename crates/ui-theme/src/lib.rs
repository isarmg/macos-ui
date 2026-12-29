//! Apple HIG-inspired semantic design system (`ui-theme`).
//!
//! Strictly OS-agnostic (zero `#[cfg(target_os)]`). Resolves semantic tokens
//! orthogonally across:
//! - Appearance (`Light` / `Dark`)
//! - Window Activation (`Active` / `Inactive`)
//! - Backdrop Translucency (`translucent_active: bool`)
//!
//! Also provides physical-pixel hairline alignment (`PhysicalPixelGrid`),
//! concentric corner geometry (`RadiusScale::concentric`), compact desktop density
//! (explicit caller-owned ControlHeight), and restrained micro-motion timings (120–180ms).

pub mod continuous_corner;
pub mod metrics;
pub mod motion;
pub mod palette;
pub mod pixel_grid;
pub mod state;
pub mod tokens;

pub use continuous_corner::{
    APPLE_HARDWARE_G4_SETBACK_RATIO, ContinuousCornerSpec, CornerCurve, g4_setback_ratio,
};
pub use metrics::{
    APPLE_27_APP_ICON_RADIUS_RATIO, APPLE_APP_ICON_RADIUS_RATIO, CAPSULE_END_PADDING_RATIO,
    CAPSULE_FONT_SIZE_RATIO, CAPSULE_MAX_FONT_HEIGHT_RATIO, CapsuleMetrics, ControlHeight,
    InvalidControlHeight, RadiusScale, SpacingScale, TextLeading, TextScale, TextStyle,
    TextStyleSpec, TypographyScale,
};
pub use motion::{MotionCurve, MotionTokens};
pub use palette::{accent_swatch, resolve_tokens, resolve_tokens_with_contrast};
pub use pixel_grid::PhysicalPixelGrid;
pub use state::{ActiveThemeExt, ThemeState};
pub use tokens::{
    AccentColor, AppearanceMode, BorderTokens, ControlTokens, DesignLanguage, GlassClarity,
    GlassTokens, MaterialThickness, SurfaceTokens, TextTokens, ThemeTokens, TrafficLightTokens,
    UiLocale, WindowActivity,
};
