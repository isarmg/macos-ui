//! Apple macOS 27 desktop compact metrics, typography, and strictly concentric G⁴ radii.
//!
//! macOS-inspired continuous corner hierarchy with project-specific integer control sizes:
//! - Control height is supplied by the caller, any positive integer multiple of 5 logical px.
//! - Font size (`0.50 × H`) and line box height are strictly bounded to `≤ 2/3` of the capsule
//!   height so real rendered font metrics (`ascent + descent`) never exceed `2/3` across SF Pro,
//!   PingFang SC, and CJK fallback fonts.
//! - Concentric hierarchy:
//!   - Window `26pt` − `10pt` gutter = Floating Sidebar `16pt`
//!   - Floating Sidebar `16pt` − `6pt` pad = Sidebar Row `10pt`
//!   - Modal/Alert `26pt` − `12pt` inset = Bottom Capsule Button `14pt` (`H = 28pt`)
//!   - Popover `16pt` − `6pt` pad = Inner Item `10pt`
//!   - Menu `14pt` − `5pt` pad = Menu Row `9pt`
//!   - Toolbar Platter `30pt` (`R=15pt`) − `3pt` pad = Inner Icon Pill `12pt` (`H = 24pt`)
//!   - Form TextField / ComboBox / Stepper: `6.5pt` G⁴ squircle (vs full capsule SearchField & PushButton)
//!   - Grouped L1 Card: `10pt` G⁴; Checkbox `14×14pt`: `3.5pt` G⁴.

use gpui::{FontWeight, Pixels, px};
use crate::{PhysicalPixelGrid, continuous_corner::capsule_end_padding};

/// Legacy Apple App Icon squircle ratio (`R ≈ 0.2237 × S`, ~229px on a 1024px icon).
pub const APPLE_APP_ICON_RADIUS_RATIO: f32 = 0.2237;

/// Official Apple 27 App Icon squircle ratio (`R = 66.6 / 256 ≈ 0.26015625 × S`, ~266px on 1024px,
/// paired with `smooth = 0.60` G⁴ continuous corners and 80% optical circle grid).
pub const APPLE_27_APP_ICON_RADIUS_RATIO: f32 = 0.26015625;

/// Strict upper bound on rendered font height (`line_height` & `ascent + descent`) relative to
/// capsule height: font height must never exceed `2/3` (`66.67%`) of the capsule height.
pub const CAPSULE_MAX_FONT_HEIGHT_RATIO: f32 = 2.0 / 3.0;

/// Calibrated capsule nominal font-size ratio (`0.50 × H`, e.g. `20px → 10px`, `25px → 12.5px`,
/// `30px → 15px`): gives crisp Apple macOS 27 legibility on compact badges and buttons while
/// `line_height` and runtime `capsule_label` shaping keep rendered font height strictly `≤ 2/3 × H`.
pub const CAPSULE_FONT_SIZE_RATIO: f32 = 0.50;

/// Unified horizontal end padding ratio (`0.36 × H`, e.g. `~9px` at `25pt`, `~7px` at `20pt`,
/// `~11px` at `30pt`) for all text-bearing capsules: places text at a balanced Apple macOS 27
/// optical distance from the curved G⁴ nose (neither hollow nor cramped) uniformly across CJK,
/// Latin, and mixed labels.
pub const CAPSULE_END_PADDING_RATIO: f32 = 0.36;

/// Explicit caller-owned logical height. There is no standard-size enum,
/// no theme default, and no implicit Dynamic Type adjustment. Valid logical
/// heights are positive multiples of five (pairing with `0.50 × H` nominal font size
/// and a strict `≤ 2/3 × H` rendered font height cap).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ControlHeight(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidControlHeight {
    Zero,
    NotMultipleOfFive(u32),
    TooLarge(u32),
}

impl std::fmt::Display for InvalidControlHeight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Zero => write!(f,"control height must be positive"),
            Self::NotMultipleOfFive(v) => write!(f,"control height {v} is not a multiple of five; choose an explicit valid logical height"),
            Self::TooLarge(v) => write!(f,"control height {v} exceeds the supported logical-pixel range"),
        }
    }
}
impl std::error::Error for InvalidControlHeight {}

impl ControlHeight {
    /// Validates without rounding, changing or selecting the caller's height.
    /// The technical upper bound keeps logical integer arithmetic exact.
    pub const fn new(height: u32) -> Result<Self, InvalidControlHeight> {
        if height == 0 { return Err(InvalidControlHeight::Zero); }
        if !height.is_multiple_of(5) { return Err(InvalidControlHeight::NotMultipleOfFive(height)); }
        if height > 1_000_000 { return Err(InvalidControlHeight::TooLarge(height)); }
        Ok(Self(height))
    }
    pub const fn get(self) -> u32 { self.0 }
    pub fn height(self) -> Pixels { px(self.0 as f32) }
    pub fn font_size(self) -> Pixels { px(self.0 as f32 * CAPSULE_FONT_SIZE_RATIO) }

    /// Official macOS 27 rounded-rectangle field radius (`0.25 × height`: `16→4, 20→5, 24→6, 28→7, 36→9pt`).
    pub fn radius(self, _scale: &RadiusScale) -> Pixels {
        self.height() * 0.25
    }
}
impl TryFrom<u32> for ControlHeight {
    type Error=InvalidControlHeight;
    fn try_from(value:u32)->Result<Self,Self::Error> { Self::new(value) }
}

/// One source of truth for the **visible** text capsule, independent of
/// semantic/color state and of enclosing tracks or field housing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapsuleMetrics {
    /// Exact nominal logical height, before the raster's nearest-pixel snap.
    pub nominal_height: Pixels,
    pub height: Pixels,
    pub padding: Pixels,
    pub gap: Pixels,
    pub text_size: Pixels,
    pub line_height: Pixels,
    pub weight: FontWeight,
    pub icon_size: Pixels,
}

impl CapsuleMetrics {
    pub fn resolve(size: ControlHeight, grid: PhysicalPixelGrid) -> Self {
        let text_size = size.font_size();
        let nominal_height = size.height();
        let height = grid.snap(nominal_height);
        // Keep line box and visible control in the same physical-pixel parity while strictly
        // capping font height (`line_height`) to `<= 2/3` of the capsule height.
        let h_phys = (f32::from(height)*grid.scale_factor()).round() as u32;
        let parity = h_phys%2;
        let max_line_phys = (h_phys * 2) / 3;
        let line_phys = if max_line_phys >= parity {
            max_line_phys - ((max_line_phys - parity) % 2)
        } else {
            max_line_phys
        };
        let line_height = grid.physical_px(line_phys);
        let icon_size = grid.snap(nominal_height * 0.56);
        // Unified proportional end padding (`0.36 × H`, floored by curve-clearance safety) so
        // every capsule of height `H` places text at a balanced distance from its curved ends.
        let half_content = text_size.max(icon_size) * 0.5;
        let baseline_pad = grid.snap(nominal_height * CAPSULE_END_PADDING_RATIO);
        let padding = baseline_pad.max(Self::safe_end_padding(height, half_content, grid));
        Self {
            nominal_height,
            height,
            padding,
            gap: grid.snap(nominal_height * 0.20),
            text_size,
            line_height,
            // The same bundled physical Open Sans Regular face is used for
            // every capsule state. Selection/importance is expressed in
            // color and surface, not a different font advance.
            weight: FontWeight::NORMAL,
            icon_size,
        }
    }

    fn safe_end_padding(height: Pixels, half_content: Pixels, grid: PhysicalPixelGrid) -> Pixels {
        // 2 logical px clear of the outline, plus half a device pixel for
        // antialiasing/rounding on both the glyph and contour.
        let clearance = px(2.0).min(height*0.10) + grid.hairline() * 0.5;
        let half_content = half_content + grid.hairline() * 0.5;
        grid.snap_ceil(capsule_end_padding(height, half_content, clearance, grid.snap(px(2.0))))
    }

    /// Grow only when a shaped glyph really exceeds the standard em/icon
    /// envelope (e.g. extended accents or unusually tall fallback glyphs).
    /// In all normal text states and components the shared baseline wins.
    pub fn padding_for_ink(self, half_ink_height: Pixels, overhang: Pixels, grid: PhysicalPixelGrid) -> Pixels {
        self.padding.max(Self::safe_end_padding(self.height,
            half_ink_height.max(self.text_size.max(self.icon_size)*0.5), grid))
            + grid.snap_ceil(overhang.max(px(0.0)))
    }

    /// Text-bearing capsules stay wide enough (`>= 1.68 × H`, exceeding the `1.636 × H`
    /// 40° G⁴ shoulder threshold) so short 1–2 char pills never collapse their 40° G⁴ curve
    /// into a semicircle. Icon-only buttons retain their circular `H × H` minimum.
    pub fn minimum_width(self, has_text: bool, grid: PhysicalPixelGrid) -> Pixels {
        if has_text {
            let h = (f32::from(self.height) * grid.scale_factor()).round() as u32;
            // Smallest even physical-pixel width >= 1.68 * h (always > 1.636 * h for full 40° G⁴)
            let min_phys = (h as f32 * 1.68).ceil() as u32;
            let even_phys = min_phys + (min_phys % 2);
            grid.physical_px(even_phys)
        } else {
            self.height
        }
    }

    /// Text/icon group width uses an even physical-pixel envelope so both
    /// sides have identical room; never rounds down and clips a glyph.
    pub fn label_width(self, advance: Pixels, grid: PhysicalPixelGrid) -> Pixels {
        grid.snap_even_ceil(advance)
    }

    /// A nested segmented thumb has the same visible capsule height.
    /// Its enclosing track grows by the two independent snapped insets.
    pub fn enclosing_track_height(self, inset: Pixels) -> Pixels {
        self.height + inset * 2.0
    }
}

/// Apple macOS 27 HIG strictly concentric G⁴ corner radius hierarchy (`R_inner = max(0, R_outer - inset)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadiusScale {
    /// Unified toolbar window outer corner (`26pt`).
    pub window: Pixels,
    /// Floating inset Liquid Glass sidebar (`26 - 10 = 16pt`).
    pub floating_sidebar: Pixels,
    /// Sidebar selected row (`16 - 6 = 10pt`).
    pub sidebar_item: Pixels,
    /// Alert / Sheet modal outer corner (`26pt`, matching window; `26 - 12 = 14pt` for 28pt buttons).
    pub modal: Pixels,
    /// Anchored Popover outer corner (`16pt`; `16 - 6 = 10pt` inner).
    pub popover: Pixels,
    /// Context / PopUp Menu outer corner (`14pt`; `14 - 5 = 9pt` row).
    pub menu: Pixels,
    /// Floating Notification / Toast banner outer corner (`18pt` compact desktop, `24pt` iOS 27).
    pub toast: Pixels,
    /// Hover Tooltip outer corner (`6pt` macOS 27 G⁴).
    pub tooltip: Pixels,
    /// System Settings / L1 grouped card container (`10pt`).
    pub card: Pixels,
    /// 28pt form text input / combo box G⁴ squircle (`7pt`).
    pub control_md: Pixels,
    /// 24pt standard form text input / inset list row G⁴ squircle (`6.5pt`).
    pub control: Pixels,
    /// 20pt small compact control (`5pt`).
    pub control_xs: Pixels,
    /// 14×14pt checkbox squircle (`3.5pt`, exact 25% of side length).
    pub checkbox: Pixels,
    /// Compact badge / keyboard shortcut chip (`4.5pt`).
    pub badge: Pixels,
}

impl Default for RadiusScale {
    fn default() -> Self {
        Self::macos27()
    }
}

impl RadiusScale {
    /// Exact Apple macOS 27 concentric G⁴ radius hierarchy.
    pub fn macos27() -> Self {
        Self {
            window: px(26.0),
            floating_sidebar: px(16.0),
            sidebar_item: px(10.0),
            modal: px(26.0),
            popover: px(16.0),
            menu: px(14.0),
            toast: px(18.0),
            tooltip: px(6.0),
            card: px(10.0),
            control_md: px(7.0),
            control: px(6.5),
            control_xs: px(5.0),
            checkbox: px(3.5),
            badge: px(4.5),
        }
    }

    /// Computes an optically concentric inner radius for a child inset by `inset` inside `outer`.
    pub fn concentric(outer: Pixels, inset: Pixels) -> Pixels {
        let o: f32 = outer.into();
        let i: f32 = inset.into();
        px((o - i).max(0.0))
    }

    /// Full capsule radius (`height / 2`) for Push Buttons, SearchFields, Switch tracks, and pills.
    pub fn capsule(height: Pixels) -> Pixels {
        let h: f32 = height.into();
        px((h * 0.5).max(0.0))
    }

    /// Legacy Apple App Icon squircle radius (`0.2237 × side`).
    pub fn app_icon(side: Pixels) -> Pixels {
        let s: f32 = side.into();
        px((s * APPLE_APP_ICON_RADIUS_RATIO).max(0.0))
    }

    /// Official Apple 27 App Icon squircle radius (`0.26015625 × side`, `66.6 / 256`).
    pub fn app_icon_27(side: Pixels) -> Pixels {
        let s: f32 = side.into();
        px((s * APPLE_27_APP_ICON_RADIUS_RATIO).max(0.0))
    }

    /// Concentric row radius inside a `Menu` container with the given padding (`14 - 5 = 9pt`).
    pub fn menu_item(self, padding: Pixels) -> Pixels {
        Self::concentric(self.menu, padding)
    }

    /// Concentric inner highlight radius inside a `Popover` container (`16 - 6 = 10pt`).
    pub fn popover_item(self, padding: Pixels) -> Pixels {
        Self::concentric(self.popover, padding)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpacingScale {
    pub xxs: Pixels, // 2pt
    pub xs: Pixels,  // 4pt
    pub sm: Pixels,  // 6pt
    pub md: Pixels,  // 10pt
    pub lg: Pixels,  // 14pt
    pub xl: Pixels,  // 20pt
}

impl Default for SpacingScale {
    fn default() -> Self {
        Self {
            xxs: px(2.0),
            xs: px(4.0),
            sm: px(6.0),
            md: px(10.0),
            lg: px(14.0),
            xl: px(20.0),
        }
    }
}

/// Apple macOS Accessibility / Dynamic Type text scale presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextScale {
    /// 92% — High-density pro workbench mode.
    Compact,
    /// 100% — Official Apple macOS HIG default (`13pt` body).
    #[default]
    Standard,
    /// 108% — Comfortable reading density (`14pt` body).
    Comfortable,
    /// 116% — Large accessibility text size (`15pt` body).
    Large,
}

impl TextScale {
    pub fn factor(self) -> f32 {
        match self {
            Self::Compact => 0.92,
            Self::Standard => 1.00,
            Self::Comfortable => 1.08,
            Self::Large => 1.16,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "紧凑 92%",
            Self::Standard => "标准 100%",
            Self::Comfortable => "舒适 108%",
            Self::Large => "大号 116%",
        }
    }
}

/// Official Apple 27 Text Leading presets (`Tight`: `-2pt`, `Default`: `0pt`, `Loose`: `+2pt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextLeading {
    Tight,
    #[default]
    Default,
    Loose,
}

impl TextLeading {
    pub fn delta_pt(self) -> f32 {
        match self {
            Self::Tight => -2.0,
            Self::Default => 0.0,
            Self::Loose => 2.0,
        }
    }
}

/// Official Apple macOS HIG 11-level semantic text styles (`SF Pro Display ≥ 20pt`, `SF Pro Text < 20pt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    LargeTitle,
    Title1,
    Title2,
    Title3,
    Headline,
    Body,
    Callout,
    Subheadline,
    Footnote,
    Caption1,
    Caption2,
}

/// Resolved typographic metrics for a single [`TextStyle`] under a given [`TextScale`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyleSpec {
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: FontWeight,
    /// Apple optical letter-spacing in `em` (tighter on Display titles, slightly open on small captions).
    pub tracking_em: f32,
    /// `true` when `size >= 20pt` (Apple HIG threshold switching from SF Pro Text to SF Pro Display).
    pub is_display: bool,
}

/// Official Apple macOS HIG desktop typography scale with dynamic scaling & optical tracking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypographyScale {
    pub scale: TextScale,
    pub large_title: Pixels, // 26pt Bold (Display)
    pub title1: Pixels,      // 22pt Bold (Display)
    pub title2: Pixels,      // 17pt Semibold (Text)
    pub title3: Pixels,      // 15pt Semibold (Text)
    pub headline: Pixels,    // 13pt Bold (Text)
    pub body: Pixels,        // 13pt Regular — Apple HIG standard macOS body & controls
    pub callout: Pixels,     // 12pt Regular — secondary descriptions, tables, segmented
    pub subheadline: Pixels, // 11pt Semibold — sidebar groups, table column headers
    pub footnote: Pixels,    // 11pt Regular — Small 20pt controls, helper text
    pub caption1: Pixels,    // 10pt Regular — metadata, timestamps
    pub caption2: Pixels,    // 10pt Medium — keyboard shortcuts, micro badges
    // Backwards-compatible aliases used across ui-kit
    pub caption: Pixels,     // = footnote (11pt)
    pub body_sm: Pixels,     // = callout (12pt)
    pub subheading: Pixels,  // = headline/subheading (13.5pt -> 14pt)
    pub title: Pixels,       // = title2/title3 (16pt)
    pub line_height: f32,    // 1.30 — Apple crisp Latin + CJK desktop line ratio
}

impl TypographyScale {
    /// Builds a complete Apple HIG macOS typography scale under the requested [`TextScale`].
    pub fn for_scale(scale: TextScale) -> Self {
        let f = scale.factor();
        let s = |pt: f32| px((pt * f * 2.0).round() * 0.5);
        Self {
            scale,
            large_title: s(26.0),
            title1: s(22.0),
            title2: s(17.0),
            title3: s(15.0),
            headline: s(13.0),
            body: s(13.0),
            callout: s(12.0),
            subheadline: s(11.0),
            footnote: s(11.0),
            caption1: s(10.0),
            caption2: s(10.0),
            caption: s(11.0),
            body_sm: s(12.0),
            subheading: s(14.0),
            title: s(16.0),
            line_height: 1.30,
        }
    }

    /// Resolves exact Apple HIG size, line-height, weight, optical tracking, and Display/Text flag.
    pub fn spec(self, style: TextStyle) -> TextStyleSpec {
        self.spec_with_leading(style, TextLeading::Default)
    }

    /// Resolves Apple HIG text metrics with explicit Apple 27 [`TextLeading`] (`Tight`/`Default`/`Loose`).
    pub fn spec_with_leading(self, style: TextStyle, leading: TextLeading) -> TextStyleSpec {
        let f = self.scale.factor();
        let s = |pt: f32| (pt * f * 2.0).round() * 0.5;
        let (base_pt, lh_pt, weight, tracking_em) = match style {
            TextStyle::LargeTitle => (26.0, 32.0, FontWeight::BOLD, -0.022),
            TextStyle::Title1 => (22.0, 26.0, FontWeight::BOLD, -0.018),
            TextStyle::Title2 => (17.0, 22.0, FontWeight::SEMIBOLD, -0.012),
            TextStyle::Title3 => (15.0, 20.0, FontWeight::SEMIBOLD, -0.010),
            TextStyle::Headline => (13.0, 16.0, FontWeight::BOLD, -0.006),
            TextStyle::Body => (13.0, 16.0, FontWeight::NORMAL, -0.006),
            TextStyle::Callout => (12.0, 15.0, FontWeight::NORMAL, 0.000),
            TextStyle::Subheadline => (11.0, 14.0, FontWeight::SEMIBOLD, 0.006),
            TextStyle::Footnote => (11.0, 14.0, FontWeight::NORMAL, 0.006),
            TextStyle::Caption1 => (10.0, 13.0, FontWeight::NORMAL, 0.012),
            TextStyle::Caption2 => (10.0, 13.0, FontWeight::MEDIUM, 0.012),
        };
        let size_val = s(base_pt);
        let lh_val = (s(lh_pt) + leading.delta_pt()).max(size_val + 1.0);
        TextStyleSpec {
            size: px(size_val),
            line_height: px(lh_val),
            weight,
            tracking_em,
            is_display: size_val >= 20.0,
        }
    }

    /// Resolves Apple macOS 27 `Emphasized` text style weight (`Bold` for LargeTitle/Title1/Title2,
    /// `ExtraBold` for Headline, `Semibold` for Title3..Caption2) with optional [`TextLeading`].
    pub fn spec_emphasized(self, style: TextStyle, leading: TextLeading) -> TextStyleSpec {
        let mut spec = self.spec_with_leading(style, leading);
        spec.weight = match style {
            TextStyle::LargeTitle | TextStyle::Title1 | TextStyle::Title2 => FontWeight::BOLD,
            TextStyle::Headline => FontWeight::EXTRA_BOLD,
            _ => FontWeight::SEMIBOLD,
        };
        spec
    }
}

impl Default for TypographyScale {
    fn default() -> Self {
        Self::for_scale(TextScale::Standard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concentric_radius_subtracts_inset_and_clamps_to_zero() {
        let m27 = RadiusScale::macos27();
        assert_eq!(m27.menu_item(px(5.0)), px(9.0));
        assert_eq!(m27.popover_item(px(6.0)), px(10.0));
        assert_eq!(RadiusScale::concentric(m27.window, px(10.0)), m27.floating_sidebar);
        assert_eq!(RadiusScale::concentric(m27.floating_sidebar, px(6.0)), m27.sidebar_item);
        assert_eq!(RadiusScale::concentric(m27.modal, px(12.0)), RadiusScale::capsule(px(28.0)));
        assert_eq!(RadiusScale::concentric(px(4.0), px(10.0)), px(0.0));
    }

    #[test]
    fn capsule_and_apple_app_icon_ratios_match_hig() {
        assert_eq!(RadiusScale::capsule(px(24.0)), px(12.0));
        let icon_r: f32 = RadiusScale::app_icon(px(1024.0)).into();
        assert!((icon_r - 229.0688).abs() < 0.05);
        let icon27_r: f32 = RadiusScale::app_icon_27(px(256.0)).into();
        assert!((icon27_r - 66.6).abs() < 0.05);
    }

    #[test]
    fn caller_heights_are_validated_without_quantizing_or_defaults() {
        assert_eq!(ControlHeight::new(0),Err(InvalidControlHeight::Zero));
        assert_eq!(ControlHeight::new(24),Err(InvalidControlHeight::NotMultipleOfFive(24)));
        assert_eq!(ControlHeight::new(40).unwrap().font_size(),px(40.0 * CAPSULE_FONT_SIZE_RATIO));
        assert_eq!(ControlHeight::new(45).unwrap().height(),px(45.0));
        assert_eq!(ControlHeight::new(20).unwrap().radius(&RadiusScale::macos27()), px(5.0));
        assert_eq!(ControlHeight::new(40).unwrap().radius(&RadiusScale::macos27()), px(10.0));
    }

    #[test]
    fn arbitrary_capsule_heights_preserve_ratio_and_physical_alignment() {
        for dpi in [1.0,1.25,1.5,2.0] {
            let grid=PhysicalPixelGrid::new(dpi);
            for h in [5,10,15,20,25,35,40,45,50,75,105] {
                let size=ControlHeight::new(h).unwrap();
                let m=CapsuleMetrics::resolve(size,grid);
                let phys=|v:Pixels|(f32::from(v)*dpi).round() as i32;
                assert_eq!(m.nominal_height,px(h as f32));
                assert_eq!(m.text_size,px(h as f32 * CAPSULE_FONT_SIZE_RATIO));
                assert!(f32::from(m.text_size) <= f32::from(m.nominal_height) * CAPSULE_MAX_FONT_HEIGHT_RATIO);
                assert_eq!(phys(m.height),(h as f32*dpi).round() as i32);
                assert_eq!(phys(m.height)%2,phys(m.line_height)%2);
                // Font box height must strictly never exceed 2/3 of the capsule height.
                assert!(3 * phys(m.line_height) <= 2 * phys(m.height));
                assert!(m.line_height<m.height);
                let min_text=m.minimum_width(true,grid);
                assert!(2*phys(min_text)>=3*phys(m.height));
                assert!((phys(min_text) as f32) >= 1.64 * (phys(m.height) as f32));
                assert_eq!(phys(min_text)%2,0);
                assert_eq!(m.minimum_width(false,grid),m.height);
                assert!(m.label_width(px(21.3),grid)>=px(21.3)-grid.hairline()*0.01);
                let inset=grid.snap(px(2.0));
                assert_eq!(phys(m.enclosing_track_height(inset)),phys(m.height)+2*phys(inset));
            }
        }
    }

    #[test]
    fn apple_hig_typography_follows_display_threshold_and_optical_tracking() {
        let std = TypographyScale::for_scale(TextScale::Standard);
        let lt = std.spec(TextStyle::LargeTitle);
        let t1 = std.spec(TextStyle::Title1);
        let t2 = std.spec(TextStyle::Title2);
        let body = std.spec(TextStyle::Body);
        let cap = std.spec(TextStyle::Caption1);

        // Apple SF Pro optical threshold: >= 20pt uses Display, < 20pt uses Text
        assert!(lt.is_display && t1.is_display);
        assert!(!t2.is_display && !body.is_display && !cap.is_display);

        // Optical tracking opens monotonically as font size decreases
        assert!(lt.tracking_em < body.tracking_em && body.tracking_em < cap.tracking_em);
        assert_eq!(body.size, px(13.0));
        assert_eq!(body.line_height, px(16.0));

        // Dynamic TextScale scales sizes cleanly
        let large = TypographyScale::for_scale(TextScale::Large);
        assert!(large.spec(TextStyle::Body).size > body.size);
    }
}
