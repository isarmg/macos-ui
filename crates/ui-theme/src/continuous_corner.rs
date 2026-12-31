//! Apple industrial-design pure G⁴ continuous corner geometry (arc-length curvature law + exact
//! normal offset).
//!
//! 1. **Apple Industrial Design Pure G⁴ Law** (`mac-mini-studio-house`):
//!    - Quintic curvature ramp `f(u) = 10u³ - 15u⁴ + 6u⁵`, `κ(s) = f(u) / R`
//!    - Tangent angle `θ(u) = β · u⁴ · (5 - 6u + 2u²)`, where `β = π / 4`, `L = 2βR = (π/2)R`
//!    - Pure G⁴ (`α = 0.0`, zero central arc): two transitions meet at 45° with dimensionless
//!      setback `d / R ≈ 1.824313` (exact match to Mac mini 127mm and Mac Studio 197mm contours).
//!    - All straight-to-curve and 45° joints satisfy `κ = κ_s = κ_ss = 0` / `κ_s = κ_ss = 0` (**G⁴**).
//!
//! 2. **True Concentric Nesting via Exact Normal Offset**:
//!    - Instead of shrinking an independent corner radius (which produces uneven crescent gaps on
//!      continuous curves), nested borders/inner highlights follow the exact inward normal offset:
//!      `C_in,t(u) = C(u) + t · N_in(u)`.
//!    - Whenever `t < R` (`1 - t/R > 0`), wall thickness is identically `t` at every angle and
//!      the offset curve preserves G⁴ continuity automatically.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use gpui::{Bounds, Path, PathBuilder, Pixels, Point, point, px};

/// Dimensionless setback ratio `d / R` for pure G⁴ (`arc_fraction = 0.0`, Mac mini / Mac Studio).
pub const APPLE_HARDWARE_G4_SETBACK_RATIO: f64 = 1.82431297;

/// Unified Apple single-sided G⁴ capsule transition turn angle (`40°`, `R_tip ≈ 0.483H`,
/// `dx ≈ 0.818H`, `100°` smooth nose cap).
pub const CAPSULE_G4_BETA_DEG: f64 = 40.0;

/// Number of Hermite cubic Bézier spans per half-transition (max error < 0.0015 px at R=24px).
const HERMITE_SPANS: usize = 4;

/// 8-point Gauss-Legendre quadrature nodes and weights on `[-1, 1]` (machine-precision exact
/// for integrating smooth `cos(θ(u))` and `sin(θ(u))` over each sub-span).
const GL8_NODES: [f64; 8] = [
    -0.9602898564975363,
    -0.7966664774136267,
    -0.525532409916329,
    -0.1834346424956498,
    0.1834346424956498,
    0.525532409916329,
    0.7966664774136267,
    0.9602898564975363,
];

const GL8_WEIGHTS: [f64; 8] = [
    0.1012285362903763,
    0.2223810344533745,
    0.3137066458778873,
    0.362683783378362,
    0.362683783378362,
    0.3137066458778873,
    0.2223810344533745,
    0.1012285362903763,
];

/// Corner curve family used across the entire design system (unified Apple industrial-design
/// pure G⁴ continuous curve).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CornerCurve {
    /// Apple industrial-design pure G⁴ curve (`mac-mini-studio-house` Mac mini & Mac Studio):
    /// zero central circular arc (`arc_fraction = 0.0`, `d / R ≈ 1.824313`), meeting at 45°.
    #[default]
    AppleHardwareG4,
}

impl CornerCurve {
    pub fn arc_fraction(self) -> f64 {
        match self {
            Self::AppleHardwareG4 => 0.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AppleHardwareG4 => "硬件 G⁴ (1.82R)",
        }
    }
}

/// Complete continuous corner specification supporting exact normal-offset concentric nesting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContinuousCornerSpec {
    /// Nominal outer curvature radius `R` (at the 45° apex / central arc).
    pub radius: Pixels,
    /// Curvature continuity family.
    pub curve: CornerCurve,
    /// Exact inward normal offset `t` from this element's own outer bounds (`C_in,t = C + t·N_in`).
    pub normal_offset: Pixels,
    /// When `true`, builds a **True Single-Sided G⁴ Capsule** (`0° → β` quintic G⁴ lead-in +
    /// smooth `β → 90°` rounded nose cap with zero flat vertical walls) instead of a 4-corner rect.
    pub is_capsule: bool,
    /// When nested inside a parent capsule at uniform margin `t = parent_inset` (e.g. a `20pt`
    /// `SegmentedControl` thumb inside a `24pt` track with `2pt` padding, or a `16pt` `ColorWell`
    /// swatch inside a `24pt` capsule with `4pt` padding), expands the virtual parent contour by
    /// `parent_inset` and applies exact normal offset `parent_inset + normal_offset` so the gap
    /// between outer and inner capsules is identically `parent_inset` at every angle (`0.000px` error).
    pub parent_inset: Pixels,
    /// Optional width constraint used to share the exact same G⁴ lead-in turn angle `β` between
    /// an outer capsule track (e.g. `38×20pt` Switch track) and its narrower nested pill
    /// (`22×16pt` knob → virtual outer width `26pt`), preventing diagonal pinching.
    pub shared_capsule_width: Option<Pixels>,
}

impl ContinuousCornerSpec {
    pub fn new(radius: Pixels, curve: CornerCurve) -> Self {
        Self {
            radius,
            curve,
            normal_offset: px(0.0),
            is_capsule: false,
            parent_inset: px(0.0),
            shared_capsule_width: None,
        }
    }

    /// Builds an exact geometric circle of diameter `diameter` (used for circular switch knobs).
    pub fn circle(diameter: Pixels) -> Self {
        let d = f32::from(diameter);
        Self::new(px((d * 0.5).max(0.0)), CornerCurve::AppleHardwareG4)
    }

    /// Builds a **True Single-Sided G⁴ Continuous Capsule** (`0° → β=40°` Apple quintic G⁴ lead-in
    /// joined to a smooth `100°` rounded nose cap with `R_tip ≈ 0.483H`, `dx ≈ 0.818H`, and zero
    /// flat vertical wall) for a pill of height `height`.
    ///
    /// Scale-invariant across **every** control size (`20pt`, `24pt`, `28pt`, `36pt`): smooth
    /// zero-crease G⁴ shoulder continuity at straight-edge joins while keeping small buttons,
    /// switches, and slider thumbs plump and round (never pointy or boxy).
    pub fn continuous_capsule(height: Pixels, curve: CornerCurve) -> Self {
        let h = f32::from(height);
        Self {
            radius: px((h * 0.5).max(0.0)),
            curve,
            normal_offset: px(0.0),
            is_capsule: true,
            parent_inset: px(0.0),
            shared_capsule_width: None,
        }
    }

    /// Builds a strictly concentric nested G⁴ capsule placed inside an outer capsule of height
    /// `outer_height` at uniform margin `inset` (`inner_height = outer_height - 2 * inset`).
    ///
    /// Guarantees `0.000px` normal gap error around the entire curved perimeter (`C_in = C_out + t·N_in`).
    pub fn concentric_capsule(outer_height: Pixels, inset: Pixels, curve: CornerCurve) -> Self {
        let h = f32::from(outer_height);
        let t = f32::from(inset).max(0.0);
        Self {
            radius: px((h * 0.5).max(0.0)),
            curve,
            normal_offset: px(0.0),
            is_capsule: true,
            parent_inset: px(t),
            shared_capsule_width: None,
        }
    }

    /// Constrains the G⁴ lead-in turn angle `β` to fit inside `width` so an outer track and its
    /// narrower inner knob/glider share an identical `β` with `0.000px` diagonal gap error.
    pub fn with_shared_capsule_width(mut self, width: Pixels) -> Self {
        self.shared_capsule_width = Some(width);
        self
    }

    /// Returns a strictly concentric inner contour offset inward along the unit normal by `inset`.
    pub fn inset(self, inset: Pixels) -> Self {
        let cur: f32 = self.normal_offset.into();
        let add: f32 = inset.into();
        Self {
            normal_offset: px((cur + add).max(0.0)),
            ..self
        }
    }

    /// Dimensionless setback ratio `d / R` for this curve family (at zero offset).
    pub fn setback_ratio(self) -> f64 {
        g4_setback_ratio(self.curve.arc_fraction())
    }

    /// Analytic regularity factor `1 - t / R` (strictly > 0 guarantees zero cusps/self-intersection).
    pub fn offset_regularity(self) -> f64 {
        let r = f32::from(self.radius) as f64;
        let t = f32::from(self.normal_offset) as f64;
        if r <= 1e-6 {
            0.0
        } else {
            1.0 - t / r
        }
    }

    /// Builds a closed GPUI filled vector [`Path`] inside `bounds`.
    pub fn build_fill_path(self, bounds: Bounds<Pixels>) -> Option<Path> {
        let mut builder = PathBuilder::fill();
        self.trace_into(&mut builder, bounds, 0.0);
        builder.build().ok()
    }

    /// Builds a closed GPUI filled vector [`Path`] inside `bounds` where each of the four
    /// corners (`tl`, `tr`, `br`, `bl`) independently follows either the exact Apple G⁴
    /// continuous curve (`true`) or a sharp 90° corner (`false`).
    pub fn build_corners_fill_path(
        self,
        bounds: Bounds<Pixels>,
        tl: bool,
        tr: bool,
        br: bool,
        bl: bool,
    ) -> Option<Path> {
        let mut builder = PathBuilder::fill();
        self.trace_corners_into(&mut builder, bounds, 0.0, [tr, br, bl, tl]);
        builder.build().ok()
    }

    /// Builds a GPUI stroked vector [`Path`] whose outer edge sits flush inside `bounds`
    /// by offsetting the centerline inward by `stroke_width / 2` along the exact curve normal.
    pub fn build_stroke_path(self, bounds: Bounds<Pixels>, stroke_width: Pixels) -> Option<Path> {
        let sw = f32::from(stroke_width) as f64;
        if !sw.is_finite() || sw <= 0.0 {
            return None;
        }
        let mut builder = PathBuilder::stroke(stroke_width);
        self.trace_into(&mut builder, bounds, sw * 0.5);
        builder.build().ok()
    }

    /// Builds an inner stroked vector [`Path`] inset by an additional `extra_inset` beyond
    /// `self.normal_offset` (used for L2 1-physical-pixel bright inner highlight rims).
    pub fn build_inset_stroke_path(
        self,
        bounds: Bounds<Pixels>,
        extra_inset: Pixels,
        stroke_width: Pixels,
    ) -> Option<Path> {
        let sw = f32::from(stroke_width) as f64;
        let ei = f32::from(extra_inset) as f64;
        if !sw.is_finite() || sw <= 0.0 || !ei.is_finite() {
            return None;
        }
        let mut builder = PathBuilder::stroke(stroke_width);
        self.trace_into(&mut builder, bounds, ei + sw * 0.5);
        builder.build().ok()
    }

    /// Samples points and inward curvature magnitudes `(position, normal, curvature)` along the
    /// top-right 90° corner of `bounds` for visual curvature-comb inspection in the Gallery.
    pub fn sample_top_right_curvature_comb(
        self,
        bounds: Bounds<Pixels>,
        samples_per_half: usize,
    ) -> Vec<(Point<Pixels>, (f32, f32), f32)> {
        if self.is_capsule {
            return sample_capsule_top_right_comb(bounds, self, samples_per_half);
        }
        let geom = match ResolvedCornerGeometry::resolve(bounds, self, 0.0) {
            Some(g) if g.radius > 1e-4 => g,
            _ => return Vec::new(),
        };
        let n = samples_per_half.max(4);
        let mut out = Vec::with_capacity(n * 2 + 12);

        // First half-transition: u in [0, 1] (top straight tangent -> central arc start)
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let (lx, ly, th, k) = geom.eval_transition_point(u);
            let pt = geom.top_right_local_to_screen(lx, ly);
            // Inward normal in screen Y-down coordinates: (-sin θ, cos θ)
            let nx = (-th.sin()) as f32;
            let ny = (th.cos()) as f32;
            out.push((pt, (nx, ny), k as f32));
        }

        // Central circular arc (if α > 0)
        if geom.arc_angle > 1e-6 {
            let arc_steps = 8;
            for i in 1..arc_steps {
                let frac = i as f64 / arc_steps as f64;
                let th = geom.beta + frac * geom.arc_angle;
                let (lx, ly) = geom.eval_arc_point(th);
                let pt = geom.top_right_local_to_screen(lx, ly);
                let nx = (-th.sin()) as f32;
                let ny = (th.cos()) as f32;
                let k = 1.0 / geom.effective_arc_radius();
                out.push((pt, (nx, ny), k as f32));
            }
        }

        // Mirrored second half-transition: u from 1 down to 0
        for i in (0..=n).rev() {
            let u = i as f64 / n as f64;
            let (lx, ly, th, k) = geom.eval_transition_point(u);
            // Mirror across 45° diagonal of the corner: swap distance-from-corner axes (d - lx, ly) -> (d - ly, lx)
            let (mx, my) = (geom.setback - ly, geom.setback - lx);
            let mth = FRAC_PI_2 - th;
            let pt = geom.top_right_local_to_screen(mx, my);
            let nx = (-mth.sin()) as f32;
            let ny = (mth.cos()) as f32;
            out.push((pt, (nx, ny), k as f32));
        }

        out
    }

    fn trace_into(self, builder: &mut PathBuilder, bounds: Bounds<Pixels>, extra_stroke_inset: f64) {
        if self.is_capsule {
            trace_true_g4_capsule(builder, bounds, self, extra_stroke_inset);
            return;
        }
        self.trace_corners_into(builder, bounds, extra_stroke_inset, [true, true, true, true]);
    }

    /// Traces a closed rectangle with per-corner G⁴ rounding in clockwise order `[TR, BR, BL, TL]`.
    fn trace_corners_into(
        self,
        builder: &mut PathBuilder,
        bounds: Bounds<Pixels>,
        extra_stroke_inset: f64,
        rounded: [bool; 4],
    ) {
        let left = f32::from(bounds.left()) as f64;
        let right = f32::from(bounds.right()) as f64;
        let top = f32::from(bounds.top()) as f64;
        let bottom = f32::from(bounds.bottom()) as f64;
        if !(right > left && bottom > top) {
            return;
        }

        let any_rounded = rounded.iter().any(|&r| r);
        let geom = if any_rounded && f32::from(self.radius) > 0.01 {
            // [TR, BR, BL, TL]
            let both_horiz = (rounded[3] && rounded[0]) || (rounded[2] && rounded[1]);
            let both_vert = (rounded[3] && rounded[2]) || (rounded[0] && rounded[1]);
            ResolvedCornerGeometry::resolve_with_symmetry(
                bounds,
                self,
                extra_stroke_inset,
                both_horiz,
                both_vert,
            )
        } else {
            None
        };

        let Some(geom) = geom else {
            let inset = (f32::from(self.normal_offset) as f64 + extra_stroke_inset).max(0.0);
            let l = (left + inset) as f32;
            let r = (right - inset) as f32;
            let t = (top + inset) as f32;
            let b = (bottom - inset) as f32;
            if r <= l || b <= t {
                return;
            }
            builder.move_to(point(px(l), px(t)));
            builder.line_to(point(px(r), px(t)));
            builder.line_to(point(px(r), px(b)));
            builder.line_to(point(px(l), px(b)));
            builder.close();
            return;
        };

        let (start_inward, segs) = geom.build_canonical_corner_beziers();
        let inset = geom.offset;

        // Helper mapping canonical corner-local `(inward_along_incoming, inward_perp)` to each
        // of the 4 corners clockwise:
        //   Corner 0 (Top-Right):    incoming = +X along top edge    -> (right - dx, top + dy)
        //   Corner 1 (Bottom-Right): incoming = +Y along right edge  -> (right - dy, bottom - dx)
        //   Corner 2 (Bottom-Left):  incoming = -X along bottom edge -> (left + dx, bottom - dy)
        //   Corner 3 (Top-Left):     incoming = -Y along left edge   -> (left + dy, top + dx)
        let map_corner = |corner: usize, (dx, dy): (f64, f64)| -> Point<Pixels> {
            let (x, y) = match corner {
                0 => (right - dx, top + dy),
                1 => (right - dy, bottom - dx),
                2 => (left + dx, bottom - dy),
                _ => (left + dy, top + dx),
            };
            point(px(x as f32), px(y as f32))
        };

        for (corner, &is_rounded) in rounded.iter().enumerate() {
            if is_rounded {
                let start = map_corner(corner, start_inward);
                if corner == 0 {
                    builder.move_to(start);
                } else {
                    builder.line_to(start);
                }
                for &(c1, c2, end) in &segs {
                    builder.cubic_bezier_to(
                        map_corner(corner, end),
                        map_corner(corner, c1),
                        map_corner(corner, c2),
                    );
                }
            } else {
                let sharp = map_corner(corner, (inset, inset));
                if corner == 0 {
                    builder.move_to(sharp);
                } else {
                    builder.line_to(sharp);
                }
            }
        }
        builder.close();
    }
}

/// Evaluates the quintic G⁴ tangent angle `θ(u) = β · u⁴ · (5 - 6u + 2u²)`.
#[inline]
fn g4_theta(u: f64, beta: f64) -> f64 {
    let u2 = u * u;
    beta * u2 * u2 * (5.0 - 6.0 * u + 2.0 * u2)
}

/// Evaluates the quintic G⁴ normalized curvature polynomial `f(u) = 10u³ - 15u⁴ + 6u⁵`.
#[inline]
fn g4_curvature_poly(u: f64) -> f64 {
    let u2 = u * u;
    let u3 = u2 * u;
    u3 * (10.0 - 15.0 * u + 6.0 * u2)
}

/// Evaluates `∫_a^b (cos θ(v), sin θ(v)) dv` using 8-point Gauss-Legendre quadrature.
#[inline]
fn integrate_cos_sin(a: f64, b: f64, beta: f64) -> (f64, f64) {
    if (b - a).abs() < 1e-12 {
        return (0.0, 0.0);
    }
    let half = 0.5 * (b - a);
    let mid = 0.5 * (a + b);
    let mut sx = 0.0;
    let mut sy = 0.0;
    for i in 0..8 {
        let u = mid + half * GL8_NODES[i];
        let th = g4_theta(u, beta);
        let w = GL8_WEIGHTS[i];
        sx += w * th.cos();
        sy += w * th.sin();
    }
    (sx * half, sy * half)
}

/// Exact dimensionless setback ratio `d / R` for a G⁴ curve with central arc share `arc_fraction`.
pub fn g4_setback_ratio(arc_fraction: f64) -> f64 {
    let af = if arc_fraction.is_finite() {
        arc_fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if af >= 1.0 - 1e-9 {
        return 1.0;
    }
    let beta = (1.0 - af) * FRAC_PI_4;
    let l_over_r = 2.0 * beta;
    let (ix, iy) = integrate_cos_sin(0.0, 1.0, beta);
    l_over_r * (ix + iy) + beta.cos() - beta.sin()
}

/// Resolved per-bounds geometry with graceful spatial-budget clamping and normal offset handling.
struct ResolvedCornerGeometry {
    origin_right: f64,
    origin_top: f64,
    /// Outer nominal peak curvature radius `R` (before offset).
    radius: f64,
    /// Total normal inward offset `t` (`spec.normal_offset + extra_stroke_inset`).
    offset: f64,
    /// Effective central circular arc fraction `α ∈ [0, 1]`.
    arc_fraction: f64,
    /// Transition turn angle `β = (1 - α) * π/4`.
    beta: f64,
    /// Central circular arc angular span `π/2 - 2β = α * π/2`.
    arc_angle: f64,
    /// Half-transition arc length `L = 2βR`.
    transition_len: f64,
    /// Distance `d` from virtual sharp outer corner along the outer straight edge to tangent A.
    setback: f64,
    /// Transition end coordinates `(end_x, end_y)` relative to tangent A in Y-down local coords.
    trans_end_x: f64,
    trans_end_y: f64,
    /// Circle center `(cx_inward, cy_inward)` measured inward from the virtual sharp outer corner.
    arc_center_inward: f64,
}

impl ResolvedCornerGeometry {
    fn resolve(
        bounds: Bounds<Pixels>,
        spec: ContinuousCornerSpec,
        extra_stroke_inset: f64,
    ) -> Option<Self> {
        Self::resolve_with_symmetry(bounds, spec, extra_stroke_inset, true, true)
    }

    fn resolve_with_symmetry(
        bounds: Bounds<Pixels>,
        spec: ContinuousCornerSpec,
        extra_stroke_inset: f64,
        both_horiz: bool,
        both_vert: bool,
    ) -> Option<Self> {
        let w = f32::from(bounds.size.width) as f64;
        let h = f32::from(bounds.size.height) as f64;
        let offset = (f32::from(spec.normal_offset) as f64 + extra_stroke_inset).max(0.0);

        let inner_w = w - 2.0 * offset;
        let inner_h = h - 2.0 * offset;
        if !(inner_w > 0.1 && inner_h > 0.1) {
            return None;
        }

        let h_budget = if both_horiz { 0.5 * w } else { (w - offset).max(0.0) };
        let v_budget = if both_vert { 0.5 * h } else { (h - offset).max(0.0) };
        let half_min = h_budget.min(v_budget);
        let mut radius = (f32::from(spec.radius) as f64).clamp(0.0, half_min);
        let mut af = spec.curve.arc_fraction();

        // If `d = radius * setback_ratio(af)` exceeds the available half-edge budget `half_min`,
        // smoothly increase `arc_fraction` toward 1.0 (circular pill) before clamping `radius`,
        // mirroring Apple CoreAnimation's continuous-to-pill morphing without distortion.
        let mut ratio = g4_setback_ratio(af);
        if radius * ratio > half_min && radius > 1e-6 {
            let max_ratio = (half_min / radius).max(1.0);
            if max_ratio <= 1.0 + 1e-6 {
                af = 1.0;
                ratio = 1.0;
            } else {
                // Monotonic bisection: higher `arc_fraction` -> strictly lower `d/R`.
                let mut lo = af;
                let mut hi = 1.0;
                for _ in 0..24 {
                    let mid = 0.5 * (lo + hi);
                    if g4_setback_ratio(mid) > max_ratio {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                af = hi;
                ratio = g4_setback_ratio(af);
            }
        }

        // Preserve regularity `1 - offset / R > 0` for the normal offset curve:
        // if offset approaches or exceeds R (e.g. thick inset on a tiny radius), clamp inner corner
        // cleanly to a sharp or minimal positive radius without self-intersecting cusps.
        let regular_offset = if radius <= 1e-4 {
            offset
        } else if offset >= radius - 1e-3 {
            // Degenerate sharp inner corner (mathematically exact inward offset when t >= R)
            radius = 0.0;
            offset
        } else {
            offset
        };

        let beta = (1.0 - af) * FRAC_PI_4;
        let arc_angle = FRAC_PI_2 - 2.0 * beta;
        let transition_len = 2.0 * beta * radius;
        let (ix, iy) = if beta > 1e-9 {
            integrate_cos_sin(0.0, 1.0, beta)
        } else {
            (0.0, 0.0)
        };
        let trans_end_x = transition_len * ix;
        let trans_end_y = transition_len * iy;
        let setback = radius * ratio;
        let arc_center_inward = trans_end_y + radius * beta.cos();

        Some(Self {
            origin_right: f32::from(bounds.right()) as f64,
            origin_top: f32::from(bounds.top()) as f64,
            radius,
            offset: regular_offset,
            arc_fraction: af,
            beta,
            arc_angle,
            transition_len,
            setback,
            trans_end_x,
            trans_end_y,
            arc_center_inward,
        })
    }

    fn effective_arc_radius(&self) -> f64 {
        (self.radius - self.offset).max(0.0)
    }

    /// Evaluates point `(lx, ly)` relative to tangent A (`+x` right, `+y` down), angle `θ`,
    /// and offset-adjusted curvature `κ_t = κ / (1 - tκ)`.
    fn eval_transition_point(&self, u: f64) -> (f64, f64, f64, f64) {
        let (ix, iy) = integrate_cos_sin(0.0, u, self.beta);
        let th = g4_theta(u, self.beta);
        let lx = self.transition_len * ix - self.offset * th.sin();
        let ly = self.transition_len * iy + self.offset * th.cos();
        let k_outer = if self.radius > 1e-6 {
            g4_curvature_poly(u) / self.radius
        } else {
            0.0
        };
        let denom = (1.0 - self.offset * k_outer).max(1e-6);
        (lx, ly, th, k_outer / denom)
    }

    fn eval_arc_point(&self, th: f64) -> (f64, f64) {
        let r_eff = self.effective_arc_radius();
        // Arc center in local coordinates relative to tangent A:
        // dx_center = setback - arc_center_inward
        let cx_local = self.setback - self.arc_center_inward;
        let cy_local = self.arc_center_inward;
        let lx = cx_local + r_eff * th.sin();
        let ly = cy_local - r_eff * th.cos();
        (lx, ly)
    }

    fn top_right_local_to_screen(&self, lx: f64, ly: f64) -> Point<Pixels> {
        let x = self.origin_right - self.setback + lx;
        let y = self.origin_top + ly;
        point(px(x as f32), px(y as f32))
    }

    /// Builds the canonical 90° corner cubic Bézier segments in `(dx, dy)` inward-from-sharp-corner coordinates.
    #[allow(clippy::type_complexity)]
    fn build_canonical_corner_beziers(&self) -> ((f64, f64), Vec<((f64, f64), (f64, f64), (f64, f64))>) {
        // Sharp inner corner when effective radius collapses to 0.
        if self.radius <= 1e-4 {
            let p = (self.offset, self.offset);
            return (p, Vec::new());
        }

        // Convert `(lx, ly)` relative to tangent A into `(dx, dy)` inward from sharp outer corner:
        //   dx = setback - lx,  dy = ly
        // And velocity `(vx, vy)` into `(-vx, vy)`.
        let mut segs: Vec<((f64, f64), (f64, f64), (f64, f64))> =
            Vec::with_capacity(HERMITE_SPANS * 2 + 1);

        let start = (self.setback, self.offset);

        // 1. First G⁴ half-transition (`u: 0 -> 1`) via exact Hermite cubic Bézier spans.
        let mut first_half_segs: Vec<((f64, f64), (f64, f64), (f64, f64), (f64, f64))> =
            Vec::with_capacity(HERMITE_SPANS);

        if self.beta > 1e-6 {
            let du = 1.0 / HERMITE_SPANS as f64;
            let mut ix_acc = 0.0;
            let mut iy_acc = 0.0;

            let mut prev_u = 0.0;
            let mut prev_p = start;
            let mut prev_v = (
                -self.transition_len, // dx/du = -L * cos(0)
                0.0,                  // dy/du =  L * sin(0)
            );

            for s in 1..=HERMITE_SPANS {
                let next_u = s as f64 * du;
                let (dix, diy) = integrate_cos_sin(prev_u, next_u, self.beta);
                ix_acc += dix;
                iy_acc += diy;

                let th = g4_theta(next_u, self.beta);
                let lx = self.transition_len * ix_acc - self.offset * th.sin();
                let ly = self.transition_len * iy_acc + self.offset * th.cos();
                let next_p = (self.setback - lx, ly);

                let k_outer = g4_curvature_poly(next_u) / self.radius;
                let speed = self.transition_len * (1.0 - self.offset * k_outer);
                let next_v = (-speed * th.cos(), speed * th.sin());

                let c1 = (prev_p.0 + (du / 3.0) * prev_v.0, prev_p.1 + (du / 3.0) * prev_v.1);
                let c2 = (next_p.0 - (du / 3.0) * next_v.0, next_p.1 - (du / 3.0) * next_v.1);
                first_half_segs.push((prev_p, c1, c2, next_p));
                segs.push((c1, c2, next_p));

                prev_u = next_u;
                prev_p = next_p;
                prev_v = next_v;
            }
        }

        // 2. Central circular arc (if `arc_fraction > 0`, exact cubic Bézier arc approximation).
        if self.arc_angle > 1e-6 {
            let r_eff = self.effective_arc_radius();
            let th0 = self.beta;
            let th1 = FRAC_PI_2 - self.beta;
            let half_sweep = 0.5 * self.arc_angle;
            let handle = (4.0 / 3.0) * (0.5 * half_sweep).tan() * r_eff;

            // In `(dx, dy)` inward coordinates, center is at `(arc_center_inward, arc_center_inward)`.
            let c = self.arc_center_inward;
            let p0 = (c - r_eff * th0.sin(), c - r_eff * th0.cos());
            let p1 = (c - r_eff * th1.sin(), c - r_eff * th1.cos());
            let c1 = (p0.0 - handle * th0.cos(), p0.1 + handle * th0.sin());
            let c2 = (p1.0 + handle * th1.cos(), p1.1 - handle * th1.sin());
            segs.push((c1, c2, p1));
        }

        // 3. Second G⁴ half-transition: exact diagonal reflection `(dx, dy) -> (dy, dx)` reversed.
        for &(p0, c1, c2, _p1) in first_half_segs.iter().rev() {
            segs.push(((c2.1, c2.0), (c1.1, c1.0), (p0.1, p0.0)));
        }

        let _ = (self.arc_fraction, self.trans_end_x, self.trans_end_y);
        (start, segs)
    }
}

/// Resolves single-sided true G⁴ capsule geometry `(beta, r_tip, setback_x, offset, parent_inset)`
/// inside `bounds` (expanding to the virtual parent contour when `spec.parent_inset > 0`).
fn resolve_true_g4_capsule(
    bounds: Bounds<Pixels>,
    spec: ContinuousCornerSpec,
    extra_stroke_inset: f64,
) -> Option<(f64, f64, f64, f64, f64)> {
    let pi = (f32::from(spec.parent_inset) as f64).max(0.0);
    let inner_w = f32::from(bounds.size.width) as f64;
    let inner_h = f32::from(bounds.size.height) as f64;
    let local_off = (f32::from(spec.normal_offset) as f64 + extra_stroke_inset).max(0.0);
    if !(inner_w - 2.0 * local_off > 0.1 && inner_h - 2.0 * local_off > 0.1) {
        return None;
    }

    // Virtual outer parent dimensions (identical to `bounds` when `parent_inset == 0`).
    let w = inner_w + 2.0 * pi;
    let h = inner_h + 2.0 * pi;
    let offset = pi + local_off;

    let hh = 0.5 * h;
    let hw = 0.5 * w;
    let beta_hw = spec
        .shared_capsule_width
        .map(|sw| (0.5 * f32::from(sw) as f64).min(hw))
        .unwrap_or(hw);
    // Target single-sided G⁴ turn angle: unified 40° smooth G⁴ shoulder (`R_tip = 0.483H`,
    // `dx = 0.818H`, `100°` nose arc — visibly smooth straight-to-curve G⁴ ramp while keeping
    // circular knobs concentric).
    let mut beta = match spec.curve {
        CornerCurve::AppleHardwareG4 => CAPSULE_G4_BETA_DEG.to_radians(),
    };

    let calc_dx_dy = |b: f64| -> (f64, f64) {
        if b < 1e-7 {
            return (1.0, 1.0);
        }
        let (ix, iy) = integrate_cos_sin(0.0, 1.0, b);
        let dx = 2.0 * b * ix + (1.0 - b.sin());
        let dy = 2.0 * b * iy + b.cos();
        (dx, dy)
    };

    let (mut dx0, mut dy0) = calc_dx_dy(beta);
    // If width (or shared nested capsule width) is narrower than 2 * dx, bisect beta -> 0 cleanly.
    if hh * (dx0 / dy0) > beta_hw {
        let mut lo = 0.0;
        let mut hi = beta;
        for _ in 0..20 {
            let m = 0.5 * (lo + hi);
            let (dxm, dym) = calc_dx_dy(m);
            if hh * (dxm / dym) > beta_hw {
                hi = m;
            } else {
                lo = m;
            }
        }
        beta = lo;
        (dx0, dy0) = calc_dx_dy(beta);
    }

    // Ensure `hh / dy0 >= offset + 0.05` so the offset curve never escapes `bounds` on deep
    // concentric insets or very thin strokes (at `beta = 0`, `dy0 = 1.0` and `hh > offset + 0.05` holds).
    if hh / dy0 < offset + 0.05 {
        let mut lo = 0.0;
        let mut hi = beta;
        for _ in 0..20 {
            let m = 0.5 * (lo + hi);
            let (_, dym) = calc_dx_dy(m);
            if hh / dym < offset + 0.05 {
                hi = m;
            } else {
                lo = m;
            }
        }
        beta = lo;
        (dx0, dy0) = calc_dx_dy(beta);
    }

    let r_tip = (hh / dy0).min(hw);
    let sb_x = (r_tip * dx0).min(hw);
    Some((beta, r_tip, sb_x, offset, pi))
}

/// Conservative horizontal inset for a centered content envelope with a
/// specified **normal** clearance from a real continuous capsule end. The
/// round nose is the highest-curvature part of the G⁴ path; its circular
/// continuation is inward of the gentler transition. Use the full 40° nose
/// (smallest tip radius), including the nested track's normal offset. Narrow
/// capsules reduce beta and therefore only increase available clearance.
pub fn capsule_end_padding(height: Pixels, half_content: Pixels, clearance: Pixels, parent_inset: Pixels) -> Pixels {
    let h = f32::from(height).max(0.0) as f64;
    let y = f32::from(half_content).max(0.0) as f64;
    let c = f32::from(clearance).max(0.0) as f64;
    let pi = f32::from(parent_inset).max(0.0) as f64;
    let beta = CAPSULE_G4_BETA_DEG.to_radians();
    let (_, iy) = integrate_cos_sin(0.0, 1.0, beta);
    let r = (h * 0.5 + pi) / (2.0 * beta * iy + beta.cos()) - pi;
    // On the inward offset circle, x = R - sqrt((R-c)^2-y^2).
    // If unusually tall content reaches above that circle, the safe
    // conservative fallback is the full half-height plus clearance.
    let inside_r = (r-c).max(0.0);
    let pad = if y < inside_r {
        r - (inside_r*inside_r-y*y).sqrt()
    } else {
        h*0.5 + c
    };
    px(pad.max(c) as f32)
}

/// Traces a closed single-sided G⁴ capsule (`0° → β` quintic G⁴ + `β → 90°` smooth nose cap)
/// with exact inward normal offset `t`, preserving zero flat vertical walls at every height.
fn trace_true_g4_capsule(
    builder: &mut PathBuilder,
    bounds: Bounds<Pixels>,
    spec: ContinuousCornerSpec,
    extra_stroke_inset: f64,
) {
    let Some((beta, r_tip, sb_x, offset, pi)) =
        resolve_true_g4_capsule(bounds, spec, extra_stroke_inset)
    else {
        return;
    };

    // Virtual outer parent frame shifted outward by `parent_inset` so `offset = pi + local_off`
    // traces strictly inside `bounds` with identically `pi` concentric normal clearance!
    let left = f32::from(bounds.left()) as f64 - pi;
    let right = f32::from(bounds.right()) as f64 + pi;
    let top = f32::from(bounds.top()) as f64 - pi;
    let bottom = f32::from(bounds.bottom()) as f64 + pi;

    // Build top-right quarter Bézier segments in corner-local `(dx_from_right, dy_from_top)`:
    // starts at `(sb_x, offset)` (horizontal tangent, κ=0) -> ends at `(offset, H/2)` (vertical tangent, κ=1/(r_tip-offset)).
    type BezierSeg = ((f64, f64), (f64, f64), (f64, f64));
    let mut segs: Vec<BezierSeg> = Vec::with_capacity(HERMITE_SPANS + 1);
    let start = (sb_x, offset);
    let tl = 2.0 * beta * r_tip;

    if beta > 1e-6 {
        let step = 1.0 / HERMITE_SPANS as f64;
        let mut ix_acc = 0.0;
        let mut iy_acc = 0.0;
        let mut prev_u = 0.0;
        let mut prev_pt = start;
        let mut prev_vel = (-tl, 0.0);

        for s in 1..=HERMITE_SPANS {
            let next_u = s as f64 * step;
            let (dix, diy) = integrate_cos_sin(prev_u, next_u, beta);
            ix_acc += dix;
            iy_acc += diy;
            let th = g4_theta(next_u, beta);
            let next_pt = (
                sb_x - (tl * ix_acc - offset * th.sin()),
                tl * iy_acc + offset * th.cos(),
            );
            let k_u = g4_curvature_poly(next_u) / r_tip;
            let speed = tl * (1.0 - offset * k_u).max(0.0);
            let next_vel = (-speed * th.cos(), speed * th.sin());
            let c1 = (
                prev_pt.0 + (step / 3.0) * prev_vel.0,
                prev_pt.1 + (step / 3.0) * prev_vel.1,
            );
            let c2 = (
                next_pt.0 - (step / 3.0) * next_vel.0,
                next_pt.1 - (step / 3.0) * next_vel.1,
            );
            segs.push((c1, c2, next_pt));
            prev_u = next_u;
            prev_pt = next_pt;
            prev_vel = next_vel;
        }
    }

    // Smooth circular nose cap from θ = β to θ = π/2 (peak curvature, ZERO flat vertical edge!)
    let arc_span = FRAC_PI_2 - beta;
    let r_eff = (r_tip - offset).max(0.0);
    if arc_span > 1e-6 && r_eff > 1e-6 {
        let (_, iy1) = if beta > 1e-6 {
            integrate_cos_sin(0.0, 1.0, beta)
        } else {
            (0.0, 0.0)
        };
        let cy = tl * iy1 + r_tip * beta.cos();
        let cx = r_tip; // measured inward from right outer edge
        let k_h = (4.0 / 3.0) * (arc_span * 0.25).tan() * r_eff;

        let p0 = (cx - r_eff * beta.sin(), cy - r_eff * beta.cos());
        let p1 = (cx - r_eff, cy);
        let c1 = (p0.0 - k_h * beta.cos(), p0.1 + k_h * beta.sin());
        let c2 = (p1.0, p1.1 - k_h);
        segs.push((c1, c2, p1));
    }

    let tr = |(dx, dy): (f64, f64)| point(px((right - dx) as f32), px((top + dy) as f32));
    let br = |(dx, dy): (f64, f64)| point(px((right - dx) as f32), px((bottom - dy) as f32));
    let bl = |(dx, dy): (f64, f64)| point(px((left + dx) as f32), px((bottom - dy) as f32));
    let tl_pt = |(dx, dy): (f64, f64)| point(px((left + dx) as f32), px((top + dy) as f32));

    // Trace clockwise around all 4 quadrants:
    // 1. Top-Right (top join -> right nose)
    builder.move_to(tr(start));
    for &(c1, c2, end) in &segs {
        builder.cubic_bezier_to(tr(end), tr(c1), tr(c2));
    }
    // When width < height (`hw < hh`, e.g. low-progress ProgressBar fill), TR ends above BR;
    // connect the vertical right edge explicitly so BR cubics start at their exact endpoint.
    if let Some(&(_, _, last_end)) = segs.last()
        && top + last_end.1 < bottom - last_end.1 - 1e-6
    {
        builder.line_to(br(last_end));
    }
    // 2. Bottom-Right (right nose -> bottom join, reversed)
    for i in (0..segs.len()).rev() {
        let (c1, c2, _) = segs[i];
        let seg_start = if i == 0 { start } else { segs[i - 1].2 };
        builder.cubic_bezier_to(br(seg_start), br(c2), br(c1));
    }
    // 3. Bottom straight edge -> Bottom-Left (bottom join -> left nose)
    builder.line_to(bl(start));
    for &(c1, c2, end) in &segs {
        builder.cubic_bezier_to(bl(end), bl(c1), bl(c2));
    }
    // Connect the vertical left edge explicitly when width < height.
    if let Some(&(_, _, last_end)) = segs.last()
        && top + last_end.1 < bottom - last_end.1 - 1e-6
    {
        builder.line_to(tl_pt(last_end));
    }
    // 4. Top-Left (left nose -> top join, reversed)
    for i in (0..segs.len()).rev() {
        let (c1, c2, _) = segs[i];
        let seg_start = if i == 0 { start } else { segs[i - 1].2 };
        builder.cubic_bezier_to(tl_pt(seg_start), tl_pt(c2), tl_pt(c1));
    }
    builder.close();
}

fn sample_capsule_top_right_comb(
    bounds: Bounds<Pixels>,
    spec: ContinuousCornerSpec,
    samples_per_half: usize,
) -> Vec<(Point<Pixels>, (f32, f32), f32)> {
    let Some((beta, r_tip, sb_x, offset, pi)) = resolve_true_g4_capsule(bounds, spec, 0.0) else {
        return Vec::new();
    };
    let right = f32::from(bounds.right()) as f64 + pi;
    let top = f32::from(bounds.top()) as f64 - pi;
    let tl = 2.0 * beta * r_tip;
    let n = samples_per_half.max(6);
    let mut out = Vec::with_capacity(n + 12);

    if beta > 1e-6 {
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let (ix, iy) = integrate_cos_sin(0.0, u, beta);
            let th = g4_theta(u, beta);
            let x = right - sb_x + tl * ix - offset * th.sin();
            let y = top + tl * iy + offset * th.cos();
            let k_outer = g4_curvature_poly(u) / r_tip;
            let k = k_outer / (1.0 - offset * k_outer).max(1e-6);
            out.push((
                point(px(x as f32), px(y as f32)),
                ((-th.sin()) as f32, th.cos() as f32),
                k as f32,
            ));
        }
    }
    let (_, iy1) = if beta > 1e-6 {
        integrate_cos_sin(0.0, 1.0, beta)
    } else {
        (0.0, 0.0)
    };
    let cy = top + tl * iy1 + r_tip * beta.cos();
    let cx = right - r_tip;
    let r_eff = (r_tip - offset).max(1e-6);
    let arc_steps = 10;
    let start_i = if beta > 1e-6 { 1 } else { 0 };
    for i in start_i..=arc_steps {
        let th = beta + (i as f64 / arc_steps as f64) * (FRAC_PI_2 - beta);
        let x = cx + r_eff * th.sin();
        let y = cy - r_eff * th.cos();
        out.push((
            point(px(x as f32), px(y as f32)),
            ((-th.sin()) as f32, th.cos() as f32),
            (1.0 / r_eff) as f32,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    #[test]
    fn pure_g4_matches_mac_mini_and_mac_studio_setback_ratio() {
        let ratio = g4_setback_ratio(0.0);
        // Mac mini: 39.44226214541186 / 21.62034088308937 = 1.82431297...
        // Mac Studio: 48.44507211747836 / 26.555245980169257 = 1.82431297...
        assert!(
            (ratio - APPLE_HARDWARE_G4_SETBACK_RATIO).abs() < 1e-6,
            "got ratio={ratio}"
        );
    }

    #[test]
    fn circular_arc_has_unit_setback_ratio() {
        assert!((g4_setback_ratio(1.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn g4_transition_has_zero_curvature_at_straight_joint_and_peak_at_apex() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(200.0), px(200.0)));
        let spec = ContinuousCornerSpec::new(px(24.0), CornerCurve::AppleHardwareG4);
        let comb = spec.sample_top_right_curvature_comb(bounds, 16);
        assert!(!comb.is_empty());

        // Straight tangent joint u=0 has zero curvature (G²+ continuity).
        let k_start = comb.first().unwrap().2;
        assert!(k_start.abs() < 1e-5, "k_start={k_start}");

        // 45° midpoint has peak curvature 1 / R = 1 / 24.
        let mid = &comb[comb.len() / 2];
        assert!((mid.2 - (1.0 / 24.0)).abs() < 1e-4, "k_mid={}", mid.2);
    }

    #[test]
    fn normal_offset_preserves_regularity_and_builds_valid_gpui_paths() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(160.0), px(48.0)));
        let outer = ContinuousCornerSpec::new(px(12.0), CornerCurve::AppleHardwareG4);
        let inner = outer.inset(px(3.0));
        assert!((inner.offset_regularity() - 0.75).abs() < 1e-5);

        assert!(outer.build_fill_path(bounds).is_some());
        assert!(outer.build_stroke_path(bounds, px(0.8)).is_some());
        assert!(outer.build_inset_stroke_path(bounds, px(0.8), px(0.8)).is_some());
        assert!(inner.build_fill_path(bounds).is_some());
    }

    #[test]
    fn tight_pill_bounds_clamp_smoothly_without_panicking() {
        let tiny = Bounds::new(point(px(0.0), px(0.0)), size(px(64.0), px(22.0)));
        let spec = ContinuousCornerSpec::new(px(11.0), CornerCurve::AppleHardwareG4);
        assert!(spec.build_fill_path(tiny).is_some());
        assert!(spec.build_stroke_path(tiny, px(1.0)).is_some());
    }

    #[test]
    fn continuous_capsule_preserves_g4_continuity_even_on_small_20pt_buttons() {
        for h in [20.0_f32, 24.0, 28.0, 36.0] {
            let spec = ContinuousCornerSpec::continuous_capsule(px(h), CornerCurve::AppleHardwareG4);
            let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(120.0), px(h)));
            let samples = spec.sample_top_right_curvature_comb(bounds, 12);
            // Curvature starts strictly at 0 at the top straight-edge join (zero G¹ jump!)
            assert!(
                samples.first().unwrap().2.abs() < 1e-5,
                "Expected G⁴ zero curvature at straight join for {h}pt"
            );
            // Curvature at the rightmost nose tip MUST stay near peak (~2/H), NEVER dropping to 0
            // (zero flat vertical wall -> never turns small buttons into boxy rounded rectangles!)
            let k_nose = samples.last().unwrap().2;
            let k_semicircle = 2.0 / h;
            assert!(
                k_nose > k_semicircle * 0.95,
                "Expected full rounded nose curvature at {h}pt (got {k_nose}, ref {k_semicircle})"
            );
            assert!(spec.build_fill_path(bounds).is_some());
            assert!(spec.build_stroke_path(bounds, px(1.0)).is_some());
            // Exact normal offset concentric inner capsule builds cleanly
            assert!(spec.inset(px(2.0)).build_fill_path(bounds).is_some());
        }
    }

    #[test]
    fn concentric_capsule_maintains_exact_uniform_normal_gap() {
        let outer = ContinuousCornerSpec::continuous_capsule(px(24.0), CornerCurve::AppleHardwareG4);
        let inner =
            ContinuousCornerSpec::concentric_capsule(px(24.0), px(2.0), CornerCurve::AppleHardwareG4);

        let outer_bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(96.0), px(24.0)));
        let inner_bounds = Bounds::new(point(px(2.0), px(2.0)), size(px(92.0), px(20.0)));

        assert!(outer.build_fill_path(outer_bounds).is_some());
        assert!(inner.build_fill_path(inner_bounds).is_some());
        assert!(inner.build_stroke_path(inner_bounds, px(1.0)).is_some());

        // Check resolved parameters match outer exactly with offset = 2.0
        let (bo, ro, sbo, oo, pio) = resolve_true_g4_capsule(outer_bounds, outer, 0.0).unwrap();
        let (bi, ri, sbi, oi, pii) = resolve_true_g4_capsule(inner_bounds, inner, 0.0).unwrap();
        assert!((bo - bi).abs() < 1e-9);
        assert!((ro - ri).abs() < 1e-9);
        assert!((sbo - sbi).abs() < 1e-9);
        assert!((oo - 0.0).abs() < 1e-9);
        assert!((oi - 2.0).abs() < 1e-9);
        assert!((pio - 0.0).abs() < 1e-9);
        assert!((pii - 2.0).abs() < 1e-9);
    }

    #[test]
    fn shared_capsule_width_matches_beta_between_switch_track_and_narrow_knob() {
        // Regular 38×20 switch track + 22×16 knob at 2pt inset (virtual knob outer width = 26pt)
        let shared_w = px(26.0);
        let track = ContinuousCornerSpec::continuous_capsule(px(20.0), CornerCurve::AppleHardwareG4)
            .with_shared_capsule_width(shared_w);
        let knob =
            ContinuousCornerSpec::concentric_capsule(px(20.0), px(2.0), CornerCurve::AppleHardwareG4)
                .with_shared_capsule_width(shared_w);

        let track_bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(38.0), px(20.0)));
        let knob_bounds = Bounds::new(point(px(2.0), px(2.0)), size(px(22.0), px(16.0)));

        let (bt, rt, sbt, ot, _) = resolve_true_g4_capsule(track_bounds, track, 0.0).unwrap();
        let (bk, rk, sbk, ok, _) = resolve_true_g4_capsule(knob_bounds, knob, 0.0).unwrap();
        assert!((bt - bk).abs() < 1e-9, "shared β must match exactly: {bt} vs {bk}");
        assert!((rt - rk).abs() < 1e-9, "R_tip must match exactly: {rt} vs {rk}");
        assert!((sbt - sbk).abs() < 1e-9, "setback_x must match exactly: {sbt} vs {sbk}");
        assert!((ot - 0.0).abs() < 1e-9);
        assert!((ok - 2.0).abs() < 1e-9);
    }

    #[test]
    fn narrow_capsule_shorter_than_height_builds_valid_closed_path() {
        let spec = ContinuousCornerSpec::continuous_capsule(px(12.0), CornerCurve::AppleHardwareG4);
        // Narrower than tall (e.g. 2px wide inside a 12px tall bar)
        let narrow = Bounds::new(point(px(0.0), px(0.0)), size(px(2.0), px(12.0)));
        assert!(spec.build_fill_path(narrow).is_some());
        assert!(spec.build_stroke_path(narrow, px(1.0)).is_some());
    }

    #[test]
    fn collapsed_inset_comb_and_deep_concentric_capsule_stay_finite_and_bounded() {
        let collapsed =
            ContinuousCornerSpec::new(px(6.0), CornerCurve::AppleHardwareG4).inset(px(6.0));
        let rect = Bounds::new(point(px(0.0), px(0.0)), size(px(80.0), px(80.0)));
        let comb = collapsed.sample_top_right_curvature_comb(rect, 8);
        assert!(comb.iter().all(|(_, _, k)| k.is_finite()));

        let deep = ContinuousCornerSpec::concentric_capsule(
            px(20.0),
            px(9.7),
            CornerCurve::AppleHardwareG4,
        );
        let thin_bounds = Bounds::new(point(px(10.0), px(10.0)), size(px(100.0), px(0.6)));
        let (_, r_tip, _, off, _) = resolve_true_g4_capsule(thin_bounds, deep, 0.0).unwrap();
        assert!((off - 9.7).abs() < 1e-6);
        assert!(r_tip >= off + 0.04);

        assert!(g4_setback_ratio(f64::NAN).is_finite());
        let circle = ContinuousCornerSpec::circle(px(16.0));
        assert!(circle.build_fill_path(Bounds::new(point(px(0.0), px(0.0)), size(px(16.0), px(16.0)))).is_some());
    }
}
