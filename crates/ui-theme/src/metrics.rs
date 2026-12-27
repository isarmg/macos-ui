//! Apple macOS 27 desktop compact metrics, typography, and strictly concentric G⁴ radii.
//!
//! macOS-inspired continuous corner hierarchy with project-specific integer control sizes:
//! - Nominal control heights: `Xs 20px`, `Sm 25px`, `Md 30px`, `Xl 35px`.
//! - Nominal control font sizes: `12px`, `15px`, `18px`, `21px` (exactly 3/5 of height).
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

/// Apple App Icon squircle ratio (`R ≈ 0.2237 × S`, e.g. ~229px on a 1024px icon).
pub const APPLE_APP_ICON_RADIUS_RATIO: f32 = 0.2237;

/// Project-specific integer control scale (20/25/30/35 logical px).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlSize {
    /// 20pt — Small inspector / compact toolbar action.
    Xs,
    /// 25px — Regular default macOS desktop control height (buttons, segmented, popup, inputs).
    #[default]
    Sm,
    /// 30px — Large dialog / alert confirmation buttons & prominent inputs.
    Md,
    /// 35px — Extra-Large hero capsule CTA (onboarding / primary callout).
    Xl,
}

impl ControlSize {
    pub fn height(self) -> Pixels {
        match self {
            Self::Xs => px(20.0),
            Self::Sm => px(25.0),
            Self::Md => px(30.0),
            Self::Xl => px(35.0),
        }
    }

    pub fn horizontal_padding(self) -> Pixels {
        match self {
            Self::Xs => px(9.0),
            Self::Sm => px(12.0),
            Self::Md => px(15.0),
            Self::Xl => px(20.0),
        }
    }

    pub fn font_size(self) -> Pixels {
        px(f32::from(self.height()) * 3.0 / 5.0)
    }

    /// Paired Apple HIG semantic text style for this control size.
    pub fn text_style(self) -> TextStyle {
        match self {
            Self::Xs => TextStyle::Footnote,
            Self::Sm => TextStyle::Body,
            Self::Md => TextStyle::Body,
            Self::Xl => TextStyle::Title3,
        }
    }

    /// Control height scaled harmoniously with user [`TextScale`] (macOS Dynamic Type pairing).
    pub fn scaled_height(self, scale: TextScale) -> Pixels {
        let base: f32 = self.height().into();
        // Integer 3:5 pairs require heights in steps of five. Quantize
        // the requested nominal density to the nearest such step rather
        // than silently giving a fractional font to a fixed-height pill.
        px((base * scale.factor() / 5.0).round() * 5.0)
    }

    /// Control font size scaled with user [`TextScale`].
    pub fn scaled_font_size(self, scale: TextScale) -> Pixels {
        px(f32::from(self.scaled_height(scale)) * 3.0 / 5.0)
    }

    /// Horizontal capsule padding scaled with [`TextScale`] so text keeps safe clearance from G⁴ arcs.
    pub fn scaled_horizontal_padding(self, scale: TextScale) -> Pixels {
        let base: f32 = self.horizontal_padding().into();
        px((base * scale.factor()).round())
    }

    pub fn radius(self, scale: &RadiusScale) -> Pixels {
        match self {
            Self::Xs => scale.control_xs,
            Self::Sm => scale.control,
            Self::Md | Self::Xl => scale.control_md,
        }
    }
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
    pub fn resolve(size: ControlSize, text_scale: TextScale, grid: PhysicalPixelGrid) -> Self {
        let text_size = size.scaled_font_size(text_scale);
        let nominal_height = size.scaled_height(text_scale);
        let height = grid.snap(nominal_height);
        // Keep line box and visible control in the same physical-pixel
        // parity. Odd 25/35px controls stay odd at 100%, not rounded to 26/36.
        let h_phys = (f32::from(height)*grid.scale_factor()).round() as u32;
        let target = f32::from(nominal_height)*grid.scale_factor()*0.82;
        let parity = h_phys%2;
        let line_phys = (((target-parity as f32)*0.5).round() as u32*2+parity).min(h_phys.saturating_sub(2));
        let line_height = grid.physical_px(line_phys);
        let icon_size = grid.snap_even(px(if size == ControlSize::Xs { 12.0 } else { 14.0 }));
        // Treat the glyph em and an icon box conservatively as centered
        // content, not as a rectangle that must avoid the entire end cap.
        let half_content = text_size.max(icon_size) * 0.5;
        let padding = Self::safe_end_padding(height, half_content, grid);
        Self {
            nominal_height,
            height,
            padding,
            gap: grid.snap(px(5.0)),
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
        let clearance = px(2.0) + grid.hairline() * 0.5;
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

    /// Text-bearing capsules remain visibly oblong even for a single short
    /// glyph. This is a horizontal-only visual floor; the height, type and
    /// true-curve safety envelope are unchanged. Icon-only buttons retain
    /// their square/circular minimum.
    pub fn minimum_width(self, has_text: bool, grid: PhysicalPixelGrid) -> Pixels {
        if has_text {
            let h=(f32::from(self.height)*grid.scale_factor()).round() as u32;
            grid.physical_px(((3*h+3)/4)*2)
        } else { self.height }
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

    /// Apple App Icon squircle radius (`0.2237 × side`).
    pub fn app_icon(side: Pixels) -> Pixels {
        let s: f32 = side.into();
        px((s * APPLE_APP_ICON_RADIUS_RATIO).max(0.0))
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
        TextStyleSpec {
            size: px(size_val),
            line_height: px(s(lh_pt)),
            weight,
            tracking_em,
            is_display: size_val >= 20.0,
        }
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
    }

    #[test]
    fn control_sizes_stay_within_macos27_scale() {
        assert_eq!(ControlSize::Xs.height(), px(20.0));
        assert_eq!(ControlSize::Sm.height(), px(25.0));
        assert_eq!(ControlSize::Md.height(), px(30.0));
        assert_eq!(ControlSize::Xl.height(), px(35.0));
        assert_eq!(ControlSize::Sm.text_style(), TextStyle::Body);
        assert_eq!(ControlSize::Xs.text_style(), TextStyle::Footnote);
        assert!(ControlSize::Sm.scaled_height(TextScale::Large) > ControlSize::Sm.height());
    }

    #[test]
    fn capsule_contract_preserves_integer_nominal_ratio_and_physical_alignment() {
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            let grid = PhysicalPixelGrid::new(dpi);
            for density in [TextScale::Compact, TextScale::Standard, TextScale::Comfortable, TextScale::Large] {
                for size in [ControlSize::Xs, ControlSize::Sm, ControlSize::Md, ControlSize::Xl] {
                    let m = CapsuleMetrics::resolve(size, density, grid);
                    let phys = |v: Pixels| (f32::from(v) * dpi).round() as i32;
                    assert_eq!(phys(m.height) % 2, phys(m.line_height) % 2);
                    assert_eq!(f32::from(m.nominal_height)%5.0,0.0);
                    assert_eq!(f32::from(m.text_size)%1.0,0.0);
                    assert_eq!(m.text_size*5.0,m.nominal_height*3.0);
                    assert_eq!(phys(m.height),(f32::from(m.nominal_height)*dpi).round() as i32);
                    assert!(m.line_height < m.height);
                    let min_text=m.minimum_width(true,grid);
                    assert!(2*phys(min_text)>=3*phys(m.height));
                    assert_eq!(phys(min_text)%2,0);
                    assert_eq!(m.minimum_width(false,grid),m.height);
                    assert!(m.label_width(px(21.3),grid) >= px(21.3));
                    let inset = grid.snap(px(2.0));
                    assert_eq!(phys(m.enclosing_track_height(inset)), phys(m.height) + 2 * phys(inset));
                }
            }
        }
    }

    #[test]
    fn compact_capsules_use_the_nose_for_text_with_safe_nonzero_padding() {
        for dpi in [1.0,1.25,1.5,2.0] {
            let grid = PhysicalPixelGrid::new(dpi);
            for sz in [ControlSize::Xs, ControlSize::Sm, ControlSize::Md, ControlSize::Xl] {
                let m = CapsuleMetrics::resolve(sz,TextScale::Standard,grid);
                assert!(m.padding < sz.horizontal_padding(), "{sz:?} at {dpi}: {:?}",m.padding);
                assert!(m.padding >= px(2.0));
                assert_eq!(m.padding_for_ink(px(0.0),px(0.0),grid),m.padding);
                assert!(m.padding_for_ink(m.height*0.5,px(0.0),grid)>=m.padding);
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
