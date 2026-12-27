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
    APPLE_HARDWARE_G4_SETBACK_RATIO, APPLE_UI_G4_ARC_FRACTION, APPLE_UI_SETBACK_RATIO,
    ContinuousCornerSpec, CornerCurve, g4_setback_ratio,
};
pub use metrics::{
    CapsuleMetrics, ControlHeight, InvalidControlHeight, RadiusScale, SpacingScale, TextScale, TextStyle, TextStyleSpec, TypographyScale,
};
pub use motion::{MotionCurve, MotionTokens};
pub use palette::{accent_swatch, resolve_tokens};
pub use pixel_grid::PhysicalPixelGrid;
pub use state::{ActiveThemeExt, ThemeState};
pub use tokens::{
    AccentColor, AppearanceMode, BorderTokens, ControlTokens, DesignLanguage, GlassClarity,
    GlassTokens, SurfaceTokens, TextTokens, ThemeTokens, TrafficLightTokens, WindowActivity,
};
