//! Core semantic Design Token structures.

use gpui::{BoxShadow, Hsla, Pixels};

use crate::continuous_corner::{ContinuousCornerSpec, CornerCurve};
use crate::metrics::{RadiusScale, SpacingScale, TypographyScale};
use crate::motion::MotionTokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppearanceMode {
    #[default]
    Light,
    Dark,
}

impl AppearanceMode {
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    /// Explicit launch preference for applications and reproducible visual checks.
    /// With no valid flag, the caller continues to follow system appearance.
    pub fn from_launch_args(args: impl IntoIterator<Item = impl AsRef<str>>) -> Option<Self> {
        args.into_iter().filter_map(|arg| match arg.as_ref() {
            "--appearance=light" => Some(Self::Light),
            "--appearance=dark" => Some(Self::Dark),
            _ => None,
        }).last()
    }

    pub fn from_gpui(appearance: gpui::WindowAppearance) -> Self {
        match appearance {
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark => Self::Dark,
            gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight => Self::Light,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowActivity {
    #[default]
    Active,
    Inactive,
}

impl WindowActivity {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }
}

/// Three-tier semantic surfaces mirroring macOS HIG depth hierarchy.
#[derive(Debug, Clone)]
pub struct SurfaceTokens {
    /// L0: Window frosted-glass backdrop (titlebar + sidebar base).
    /// Low-alpha tint when Win11 Mica / macOS Vibrancy is active; refined solid when opaque.
    pub l0_backdrop: Hsla,
    pub l0_sidebar_tint: Hsla,
    pub l0_titlebar_tint: Hsla,

    /// L1: High-contrast solid primary content area (canvas, lists, forms).
    pub l1_content: Hsla,
    pub l1_subtle: Hsla,
    pub l1_card: Hsla,

    /// L2: GPU self-drawn elevated floating surfaces (Popovers, Menus, Modals).
    pub l2_elevated: Hsla,
    /// 1 physical-pixel crisp inner highlight rim for glass-like depth.
    pub l2_inner_highlight: Hsla,
    /// 1 physical-pixel outer contour hairline.
    pub l2_outer_hairline: Hsla,
    /// Dual-layer soft contact + ambient elevation shadow.
    pub l2_shadow: Vec<BoxShadow>,
    /// Modal backdrop scrim.
    pub modal_scrim: Hsla,
}

#[derive(Debug, Clone)]
pub struct TextTokens {
    pub primary: Hsla,
    pub secondary: Hsla,
    pub tertiary: Hsla,
    pub disabled: Hsla,
    pub on_accent: Hsla,
    /// Titlebar label & chrome icons (visibly recedes when window is Inactive).
    pub titlebar: Hsla,
}

#[derive(Debug, Clone)]
pub struct ControlTokens {
    /// Primary accent fill (vibrant Apple accent when Active, calm neutral gray when Inactive).
    pub accent: Hsla,
    /// Top-edge optical highlight stop for dimensional macOS 27 Primary buttons & controls.
    pub accent_hi: Hsla,
    pub accent_hover: Hsla,
    pub accent_active: Hsla,
    /// Subtle accent-tinted drop bloom beneath Active primary capsule buttons (transparent when Inactive).
    pub accent_shadow: Hsla,

    /// macOS 27 Accent-Tinted Glass button / chip tokens (desaturates to neutral gray when Inactive).
    pub accent_tinted_bg: Hsla,
    pub accent_tinted_hover: Hsla,
    pub accent_tinted_text: Hsla,
    pub accent_tinted_rim: Hsla,

    /// Secondary neutral button / segmented thumb fill.
    pub fill_secondary: Hsla,
    pub fill_secondary_hover: Hsla,
    pub fill_secondary_active: Hsla,

    /// Subtle track background (e.g. SegmentedControl well).
    pub track_well: Hsla,

    /// Ghost / icon button hover & active states.
    pub fill_ghost_hover: Hsla,
    pub fill_ghost_active: Hsla,

    /// Input field interior & hairline states.
    pub input_bg: Hsla,
    pub input_bg_disabled: Hsla,
    pub input_border: Hsla,
    pub input_border_focus: Hsla,
    pub input_caret: Hsla,
    pub input_selection: Hsla,

    /// List & sidebar row selection (Active blue -> Inactive neutral gray).
    pub selection_bg: Hsla,
    pub selection_hover_bg: Hsla,
    pub selection_text: Hsla,
    pub sidebar_selection_bg: Hsla,
    pub sidebar_selection_text: Hsla,

    /// Soft keyboard-only focus ring (macOS 3px translucent halo).
    pub focus_ring_color: Hsla,
    pub focus_ring_width: Pixels,

    /// Destructive action tokens.
    pub destructive: Hsla,
    pub destructive_hover: Hsla,
    pub destructive_active: Hsla,

    /// Window close button hover (Win11 red close convention with refined tone).
    pub window_close_hover: Hsla,
    pub window_close_active: Hsla,
}

#[derive(Debug, Clone)]
pub struct BorderTokens {
    /// 1 physical-pixel hairline divider between panes and list rows.
    pub hairline: Hsla,
    /// Slightly stronger hairline for card/group boundaries.
    pub subtle: Hsla,
    /// Static control outline.
    pub control: Hsla,
    /// Subtle top-edge highlight/bevel on raised desktop buttons.
    pub control_top_bevel: Hsla,
}

/// Apple macOS system accent color palette (gracefully desaturates when window is Inactive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccentColor {
    #[default]
    Blue,
    Purple,
    Pink,
    Red,
    Orange,
    Green,
    Graphite,
}

impl AccentColor {
    pub const ALL: &'static [AccentColor] = &[
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Green,
        Self::Graphite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Blue => "蓝色",
            Self::Purple => "紫色",
            Self::Pink => "粉色",
            Self::Red => "红色",
            Self::Orange => "橙色",
            Self::Green => "绿色",
            Self::Graphite => "石墨色",
        }
    }
}

/// High-level Apple HIG design language (macOS 27 Refined Liquid Glass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesignLanguage {
    /// macOS 27 Refined Liquid Glass: floating inset glass sidebar (`16pt` concentric inside `26pt` window),
    /// cohesive capsule glass toolbar platters, capsule buttons/inputs, Accent-Tinted glass buttons,
    /// morphing elongated glass thumbs on Switches & Sliders, bright 135° specular inner rims,
    /// Apple G⁴ continuous corners (`1.528665R`), and user-tunable Glass Clarity.
    #[default]
    Macos27LiquidGlass,
}

impl DesignLanguage {
    pub fn is_liquid_glass(self) -> bool {
        matches!(self, Self::Macos27LiquidGlass)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Macos27LiquidGlass => "macOS 27 Liquid Glass",
        }
    }
}

/// macOS 27 official Liquid Glass clarity presets (`Clear` / `Balanced` / `Tinted` / `Opaque`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassClarity {
    /// High-translucency refractive glass (`frost = 0.15`, macOS System Settings "Clear").
    Clear,
    /// Balanced macOS 27 Liquid Glass (`frost = 0.45`).
    #[default]
    Balanced,
    /// Higher-opacity frosted glass for maximum text legibility (`frost = 0.82`, macOS "Tinted").
    Tinted,
    /// Accessibility Reduce Transparency (`frost = 1.0`, fully opaque high-contrast surfaces).
    Opaque,
}

impl GlassClarity {
    pub fn frost(self) -> f32 {
        match self {
            Self::Clear => 0.15,
            Self::Balanced => 0.45,
            Self::Tinted => 0.82,
            Self::Opaque => 1.0,
        }
    }

    pub fn is_opaque(self) -> bool {
        matches!(self, Self::Opaque)
    }

    pub fn from_frost(frost: f32) -> Self {
        if frost >= 0.98 {
            Self::Opaque
        } else if frost < 0.30 {
            Self::Clear
        } else if frost > 0.65 {
            Self::Tinted
        } else {
            Self::Balanced
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Balanced => "Balanced",
            Self::Tinted => "Tinted",
            Self::Opaque => "Opaque",
        }
    }
}

/// Liquid Glass refraction, specular highlight, and floating platter tokens (macOS 27).
#[derive(Debug, Clone)]
pub struct GlassTokens {
    /// Cohesive toolbar platter & pill control glass fill (modulated by `glass_frost`).
    pub platter_bg: Hsla,
    pub platter_hover_bg: Hsla,
    /// Subtle darkened outer rim framing refractive glass against light & dark content.
    pub platter_outer_rim: Hsla,
    /// Crisp 1-physical-pixel bright specular inner highlight (top-left incident light).
    pub platter_specular_rim: Hsla,
    /// Secondary caustic fade for the bottom-right specular gradient stop.
    pub platter_specular_fade: Hsla,
    /// Subtle top sheen overlay for curved Liquid Glass fill gradient.
    pub platter_top_sheen: Hsla,
    /// Subtle bottom inner shade giving Liquid Glass real convex lens thickness.
    pub platter_bottom_shade: Hsla,
    /// Soft ambient float shadow beneath glass platters and floating sidebars.
    pub platter_shadow: Vec<BoxShadow>,
    /// Floating inset sidebar glass fill & elevation shadow.
    pub floating_sidebar_bg: Hsla,
    pub floating_sidebar_shadow: Vec<BoxShadow>,
    /// Elongated pill glass thumb (Switch & Slider).
    pub thumb_bg: Hsla,
    /// Translucent clear-lens thumb fill when actively dragged/pressed (macOS 27 refractive morph).
    pub thumb_active_bg: Hsla,
    pub thumb_outer_rim: Hsla,
    pub thumb_specular_rim: Hsla,
    pub thumb_shadow: Vec<BoxShadow>,
    /// Active switch ON track tint (Apple green `#34C759` / `#30D158`, muted when Inactive).
    pub switch_on_bg: Hsla,
    pub switch_off_bg: Hsla,
}

/// Apple HIG macOS window traffic light tokens (Close / Minimize / Zoom).
#[derive(Debug, Clone)]
pub struct TrafficLightTokens {
    pub close_bg: Hsla,
    pub close_border: Hsla,
    pub close_active: Hsla,
    pub close_glyph: Hsla,

    pub minimize_bg: Hsla,
    pub minimize_border: Hsla,
    pub minimize_active: Hsla,
    pub minimize_glyph: Hsla,

    pub zoom_bg: Hsla,
    pub zoom_border: Hsla,
    pub zoom_active: Hsla,
    pub zoom_glyph: Hsla,

    /// Uniform muted gray fill & rim when the window is Inactive (restores to full color on group hover).
    pub inactive_bg: Hsla,
    pub inactive_border: Hsla,
}

/// Complete resolved theme snapshot consumed by all `ui-kit` components.
#[derive(Debug, Clone)]
pub struct ThemeTokens {
    pub language: DesignLanguage,
    pub accent_color: AccentColor,
    pub mode: AppearanceMode,
    pub activity: WindowActivity,
    pub backdrop_translucent: bool,
    /// macOS 27 Liquid Glass Clarity / Frost slider (`0.0 = ultra-clear`, `1.0 = solid tinted`).
    pub glass_frost: f32,
    /// Apple Accessibility "Reduce Transparency" override (forces solid opaque surfaces & stronger rims).
    pub reduce_transparency: bool,
    pub corner_curve: CornerCurve,
    pub surface: SurfaceTokens,
    pub glass: GlassTokens,
    pub text: TextTokens,
    pub control: ControlTokens,
    pub border: BorderTokens,
    pub traffic_lights: TrafficLightTokens,
    pub radius: RadiusScale,
    pub spacing: SpacingScale,
    pub typography: TypographyScale,
    pub motion: MotionTokens,
}

impl ThemeTokens {
    /// Destructive ink on neutral surfaces; use the filled token only on filled controls.
    pub fn destructive_ink(&self) -> Hsla {
        if self.mode.is_dark() {
            Hsla::from(gpui::rgba(0xFFAAA8FF))
        } else {
            Hsla::from(gpui::rgba(0x982629FF))
        }
    }

    /// Builds a [`ContinuousCornerSpec`] using the active design-system corner curve.
    pub fn corner(&self, radius: Pixels) -> ContinuousCornerSpec {
        ContinuousCornerSpec::new(radius, self.corner_curve)
    }

    /// Builds a **True Single-Sided G⁴ Continuous Capsule** (`β = 40°`, `R_tip ≈ 0.483H`,
    /// `dx ≈ 0.818H`, `100°` nose arc) for all capsule controls (`20 / 24 / 28 / 36pt`).
    pub fn capsule_corner(&self, height: Pixels) -> ContinuousCornerSpec {
        ContinuousCornerSpec::continuous_capsule(height, self.corner_curve)
    }

    /// Builds a strictly concentric nested G⁴ capsule placed inside an outer capsule of height
    /// `outer_height` at uniform margin `inset` (`0.000px` normal gap error at every angle).
    pub fn concentric_capsule_corner(
        &self,
        outer_height: Pixels,
        inset: Pixels,
    ) -> ContinuousCornerSpec {
        ContinuousCornerSpec::concentric_capsule(outer_height, inset, self.corner_curve)
    }

    /// Resolves a control's outer corner radius token (used for shadow/clip layout hints).
    pub fn control_radius(&self, size: crate::ControlSize) -> Pixels {
        if self.language.is_liquid_glass() {
            RadiusScale::capsule(size.scaled_height(self.typography.scale))
        } else {
            size.radius(&self.radius)
        }
    }
}

#[cfg(test)]
mod launch_tests {
    use super::AppearanceMode;

    #[test]
    fn explicit_appearance_overrides_only_when_valid() {
        assert_eq!(AppearanceMode::from_launch_args(["gallery"]), None);
        assert_eq!(AppearanceMode::from_launch_args(["--appearance=invalid"]), None);
        assert_eq!(AppearanceMode::from_launch_args(["--appearance=dark"]), Some(AppearanceMode::Dark));
        assert_eq!(AppearanceMode::from_launch_args(["--appearance=dark", "--appearance=light"]), Some(AppearanceMode::Light));
    }
}
