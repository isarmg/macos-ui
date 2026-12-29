//! Unified Apple SF-Symbols-inspired GPU vector `Icon` component (`ui-kit`).
//!
//! Renders crisp, resolution-independent vector iconography via GPUI `PathBuilder` with:
//! - 48 desktop UI, media, file, security, and status glyphs
//! - True 4-quadrant cubic Bézier circles (`KAPPA = 0.552_284_8`) for zero polygon facets
//! - Optical stroke scaling across sizes and `IconWeight` (`Regular`, `Medium`, `Semibold`)
//! - Four SF Symbols rendering modes (`Monochrome`, `Hierarchical`, `Multicolor`)
//! - **Variable Value rendering** (`.variable_value(0.0..=1.0)`) for progressive glyphs (`Wifi`,
//!   `SpeakerWave`, `SignalBars`, `Battery`).

use gpui::{
    App, Hsla, IntoElement, PathBuilder, Pixels, Point, RenderOnce, Styled, Window, canvas, point,
    px, rgba,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

/// Exact 4-quadrant cubic Bézier circular constant (`4/3 * (sqrt(2) - 1)`).
const KAPPA: f32 = 0.552_284_8;

/// Built-in SF-Symbols-inspired vector glyphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconName {
    Sun,
    Moon,
    Search,
    Inbox,
    Clock,
    CheckCircle,
    Sliders,
    Plus,
    Minus,
    Close,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    Check,
    Help,
    Folder,
    Document,
    Trash,
    Photo,
    Sparkles,
    Info,
    Warning,
    Ellipsis,
    SidebarLeft,
    ArrowUpRight,
    Star,
    Bell,
    Gear,
    Filter,
    // Extended macOS desktop & SF Symbols Variable Value icons
    Play,
    Pause,
    SpeakerWave,
    Wifi,
    SignalBars,
    Battery,
    Eye,
    EyeSlash,
    Lock,
    Copy,
    Share,
    Download,
    Upload,
    Refresh,
    Pencil,
    Link,
    User,
    Terminal,
}

/// Optical stroke weight matching Apple SF Symbols weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconWeight {
    #[default]
    Regular,
    Medium,
    Semibold,
}

impl IconWeight {
    fn base_stroke_at_16(self) -> f32 {
        match self {
            Self::Regular => 1.35,
            Self::Medium => 1.55,
            Self::Semibold => 1.80,
        }
    }
}

/// SF Symbols color rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconRenderingMode {
    /// Single uniform color (or explicit `secondary_color` when supplied).
    #[default]
    Monochrome,
    /// Two-level optical hierarchy: primary strokes at 100%, secondary structure at ~45% opacity.
    Hierarchical,
    /// Apple macOS 27 semantic multicolor fills & strokes (e.g. green CheckCircle, amber Warning,
    /// blue Folder/Info, gold Sun/Star, dynamic green/amber/red Battery).
    Multicolor,
}

/// Resolution-independent GPU vector icon supporting hierarchical, multicolor, and variable value.
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: Pixels,
    color: Option<Hsla>,
    secondary_color: Option<Hsla>,
    weight: IconWeight,
    rendering_mode: IconRenderingMode,
    variable_value: Option<f32>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: px(15.0),
            color: None,
            secondary_color: None,
            weight: IconWeight::Regular,
            rendering_mode: IconRenderingMode::Monochrome,
            variable_value: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Optional secondary layer color for SF Symbols hierarchical / palette rendering.
    pub fn secondary_color(mut self, color: Hsla) -> Self {
        self.secondary_color = Some(color);
        self
    }

    pub fn weight(mut self, weight: IconWeight) -> Self {
        self.weight = weight;
        self
    }

    pub fn rendering_mode(mut self, mode: IconRenderingMode) -> Self {
        self.rendering_mode = mode;
        self
    }

    /// Shorthand for `.rendering_mode(IconRenderingMode::Hierarchical)`.
    pub fn hierarchical(mut self) -> Self {
        self.rendering_mode = IconRenderingMode::Hierarchical;
        self
    }

    /// Shorthand for `.rendering_mode(IconRenderingMode::Multicolor)`.
    pub fn multicolor(mut self) -> Self {
        self.rendering_mode = IconRenderingMode::Multicolor;
        self
    }

    /// SF Symbols Variable Value (`0.0..=1.0`): progressively illuminates signal arcs, volume
    /// waves, reception bars, or battery fill level.
    pub fn variable_value(mut self, value: f32) -> Self {
        let v = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.variable_value = Some(v);
        self
    }
}

/// Computes the number of illuminated segments (`0..=steps`) for a SF Symbols Variable Value glyph.
pub(crate) fn active_variable_segments(value: f32, steps: usize) -> usize {
    if steps == 0 || !value.is_finite() || value <= 0.01 {
        return 0;
    }
    ((value.clamp(0.0, 1.0) * steps as f32).ceil() as usize).min(steps)
}

fn add_bezier_circle(pb: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    let k = r * KAPPA;
    pb.move_to(point(px(cx), px(cy - r)));
    pb.cubic_bezier_to(
        point(px(cx + r), px(cy)),
        point(px(cx + k), px(cy - r)),
        point(px(cx + r), px(cy - k)),
    );
    pb.cubic_bezier_to(
        point(px(cx), px(cy + r)),
        point(px(cx + r), px(cy + k)),
        point(px(cx + k), px(cy + r)),
    );
    pb.cubic_bezier_to(
        point(px(cx - r), px(cy)),
        point(px(cx - k), px(cy + r)),
        point(px(cx - r), px(cy + k)),
    );
    pb.cubic_bezier_to(
        point(px(cx), px(cy - r)),
        point(px(cx - r), px(cy - k)),
        point(px(cx - k), px(cy - r)),
    );
    pb.close();
}

fn paint_filled_circle(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut pb = PathBuilder::fill();
    add_bezier_circle(&mut pb, cx, cy, r);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn paint_stroked_circle(window: &mut Window, cx: f32, cy: f32, r: f32, sw: f32, color: Hsla) {
    let mut pb = PathBuilder::stroke(px(sw));
    add_bezier_circle(&mut pb, cx, cy, r);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn add_rounded_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * KAPPA;
    pb.move_to(point(px(x + r), px(y)));
    pb.line_to(point(px(x + w - r), px(y)));
    pb.cubic_bezier_to(
        point(px(x + w), px(y + r)),
        point(px(x + w - r + k), px(y)),
        point(px(x + w), px(y + r - k)),
    );
    pb.line_to(point(px(x + w), px(y + h - r)));
    pb.cubic_bezier_to(
        point(px(x + w - r), px(y + h)),
        point(px(x + w), px(y + h - r + k)),
        point(px(x + w - r + k), px(y + h)),
    );
    pb.line_to(point(px(x + r), px(y + h)));
    pb.cubic_bezier_to(
        point(px(x), px(y + h - r)),
        point(px(x + r - k), px(y + h)),
        point(px(x), px(y + h - r + k)),
    );
    pb.line_to(point(px(x), px(y + r)));
    pb.cubic_bezier_to(
        point(px(x + r), px(y)),
        point(px(x), px(y + r - k)),
        point(px(x + r - k), px(y)),
    );
    pb.close();
}

/// Builds a filled Apple SF-Symbols-style rounded checkmark path with exact semicircular end-caps
/// (`r = stroke_w / 2`), a generously rounded outer bottom elbow (`1.65 × r`), and a softly
/// filleted inner V-crotch (`0.55 × r`).
pub(crate) fn build_rounded_checkmark_path(
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    stroke_w: f32,
) -> Option<gpui::Path> {
    let r = (stroke_w * 0.5).max(0.4);
    let l1 = (b.0 - a.0).hypot(b.1 - a.1);
    let l2 = (c.0 - b.0).hypot(c.1 - b.1);
    if l1 < 1e-3 || l2 < 1e-3 {
        return None;
    }
    let u1 = ((b.0 - a.0) / l1, (b.1 - a.1) / l1);
    let u2 = ((c.0 - b.0) / l2, (c.1 - b.1) / l2);
    let det = u1.0 * u2.1 - u1.1 * u2.0;
    if det.abs() < 1e-3 {
        return None;
    }

    // In Y-down coordinates for a standard checkmark (down-right then up-right), `det < 0`:
    // outer/bottom normal is `(-uy, ux)`, inner/top normal is `(uy, -ux)`.
    let sign = if det < 0.0 { 1.0 } else { -1.0 };
    let o1 = (-u1.1 * sign, u1.0 * sign);
    let o2 = (-u2.1 * sign, u2.0 * sign);
    let i1 = (-o1.0, -o1.1);
    let i2 = (-o2.0, -o2.1);

    let add = |p: (f32, f32), v: (f32, f32), s: f32| (p.0 + v.0 * s, p.1 + v.1 * s);
    let pt = |p: (f32, f32)| point(px(p.0), px(p.1));
    let intersect = |p1: (f32, f32), p2: (f32, f32)| {
        let dx = p2.0 - p1.0;
        let dy = p2.1 - p1.1;
        let t = (dx * u2.1 - dy * u2.0) / det;
        (p1.0 + t * u1.0, p1.1 + t * u1.1)
    };

    let cos_th = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-0.999, 0.999);
    let theta = cos_th.acos();
    let tan_half = (theta * 0.5).tan().max(1e-4);
    let tan_quarter = (theta * 0.25).tan();

    let q_out = intersect(add(b, o1, r), add(b, o2, r));
    let q_in = intersect(add(b, i1, r), add(b, i2, r));

    let d_out = (r * 1.65 * tan_half).min(l1 * 0.48).min(l2 * 0.48);
    let h_out = (4.0 / 3.0) * tan_quarter * (d_out / tan_half);
    let e1 = add(q_out, u1, -d_out);
    let e2 = add(q_out, u2, d_out);

    let max_in_l1 = (l1 - r * 0.9).max(0.0) * 0.45;
    let max_in_l2 = (l2 - r * 0.9).max(0.0) * 0.45;
    let d_in = (r * 0.55 * tan_half).min(max_in_l1).min(max_in_l2);
    let h_in = (4.0 / 3.0) * tan_quarter * (d_in / tan_half);
    let f2 = add(q_in, u2, d_in);
    let f1 = add(q_in, u1, -d_in);

    let a_in = add(a, i1, r);
    let a_tip = add(a, u1, -r);
    let a_out = add(a, o1, r);
    let c_out = add(c, o2, r);
    let c_tip = add(c, u2, r);
    let c_in = add(c, i2, r);
    let k = r * KAPPA;

    let mut pb = PathBuilder::fill();
    pb.move_to(pt(a_in));
    // Start semicircular cap at A
    pb.cubic_bezier_to(pt(a_tip), pt(add(a_in, u1, -k)), pt(add(a_tip, i1, k)));
    pb.cubic_bezier_to(pt(a_out), pt(add(a_tip, o1, k)), pt(add(a_out, u1, -k)));
    // Outer leg 1 -> smoothly rounded outer elbow -> outer leg 2
    pb.line_to(pt(e1));
    pb.cubic_bezier_to(pt(e2), pt(add(e1, u1, h_out)), pt(add(e2, u2, -h_out)));
    pb.line_to(pt(c_out));
    // End semicircular cap at C
    pb.cubic_bezier_to(pt(c_tip), pt(add(c_out, u2, k)), pt(add(c_tip, o2, k)));
    pb.cubic_bezier_to(pt(c_in), pt(add(c_tip, i2, k)), pt(add(c_in, u2, k)));
    // Inner leg 2 -> softly filleted inner V-crotch -> inner leg 1
    pb.line_to(pt(f2));
    if d_in > 1e-3 {
        pb.cubic_bezier_to(pt(f1), pt(add(f2, u2, -h_in)), pt(add(f1, u1, h_in)));
    } else {
        pb.line_to(pt(q_in));
    }
    pb.line_to(pt(a_in));
    pb.close();
    pb.build().ok()
}

pub(crate) fn paint_rounded_checkmark(
    window: &mut Window,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    stroke_w: f32,
    color: Hsla,
) {
    if let Some(path) = build_rounded_checkmark_path(a, b, c, stroke_w) {
        window.paint_path(path, color);
    }
}

/// Paints a filled pill-capped line segment (`a -> b`, exact semicircular end caps `r = sw / 2`).
fn paint_capsule_segment(
    window: &mut Window,
    a: (f32, f32),
    b: (f32, f32),
    sw: f32,
    color: Hsla,
) {
    let r = (sw * 0.5).max(0.35);
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len < 1e-3 {
        paint_filled_circle(window, a.0, a.1, r, color);
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let k = r * KAPPA;
    let pt = |x: f32, y: f32| point(px(x), px(y));

    let a_l = (a.0 + nx * r, a.1 + ny * r);
    let a_r = (a.0 - nx * r, a.1 - ny * r);
    let a_tip = (a.0 - ux * r, a.1 - uy * r);
    let b_l = (b.0 + nx * r, b.1 + ny * r);
    let b_r = (b.0 - nx * r, b.1 - ny * r);
    let b_tip = (b.0 + ux * r, b.1 + uy * r);

    let mut pb = PathBuilder::fill();
    pb.move_to(pt(a_l.0, a_l.1));
    pb.line_to(pt(b_l.0, b_l.1));
    pb.cubic_bezier_to(
        pt(b_tip.0, b_tip.1),
        pt(b_l.0 + ux * k, b_l.1 + uy * k),
        pt(b_tip.0 + nx * k, b_tip.1 + ny * k),
    );
    pb.cubic_bezier_to(
        pt(b_r.0, b_r.1),
        pt(b_tip.0 - nx * k, b_tip.1 - ny * k),
        pt(b_r.0 + ux * k, b_r.1 + uy * k),
    );
    pb.line_to(pt(a_r.0, a_r.1));
    pb.cubic_bezier_to(
        pt(a_tip.0, a_tip.1),
        pt(a_r.0 - ux * k, a_r.1 - uy * k),
        pt(a_tip.0 - nx * k, a_tip.1 - ny * k),
    );
    pb.cubic_bezier_to(
        pt(a_l.0, a_l.1),
        pt(a_tip.0 + nx * k, a_tip.1 + ny * k),
        pt(a_l.0 - ux * k, a_l.1 - uy * k),
    );
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

/// Paints a smooth filled circular arc band with exact semicircular end-caps (Apple SF Symbols
/// Wi-Fi, Speaker Wave, Bell Clapper, and Refresh curves).
#[allow(clippy::too_many_arguments)]
fn paint_arc(
    window: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_rad: f32,
    end_rad: f32,
    sw: f32,
    color: Hsla,
) {
    let half = (sw * 0.5).max(0.35);
    let r_out = r + half;
    let r_in = (r - half).max(0.2);
    let steps = 20usize;
    let cap_steps = 8usize;
    let dir = if end_rad >= start_rad { 1.0_f32 } else { -1.0_f32 };
    let mut pb = PathBuilder::fill();

    // Outer edge: start -> end
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_rad + (end_rad - start_rad) * t;
        let pt = point(px(cx + r_out * a.cos()), px(cy + r_out * a.sin()));
        if i == 0 {
            pb.move_to(pt);
        } else {
            pb.line_to(pt);
        }
    }
    // Semicircular end cap centered at end_rad
    let ex = cx + r * end_rad.cos();
    let ey = cy + r * end_rad.sin();
    for i in 1..cap_steps {
        let t = i as f32 / cap_steps as f32;
        let a = end_rad + dir * std::f32::consts::PI * t;
        pb.line_to(point(px(ex + half * a.cos()), px(ey + half * a.sin())));
    }
    // Inner edge: end -> start
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = end_rad + (start_rad - end_rad) * t;
        pb.line_to(point(px(cx + r_in * a.cos()), px(cy + r_in * a.sin())));
    }
    // Semicircular start cap centered at start_rad
    let sx = cx + r * start_rad.cos();
    let sy = cy + r * start_rad.sin();
    for i in 1..cap_steps {
        let t = i as f32 / cap_steps as f32;
        let a = start_rad + std::f32::consts::PI + dir * std::f32::consts::PI * t;
        pb.line_to(point(px(sx + half * a.cos()), px(sy + half * a.sin())));
    }
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

/// Paints a closed polygon with smoothly filleted corners (`stroke_w: None` for filled, `Some(sw)` for stroked).
fn paint_rounded_polygon(
    window: &mut Window,
    pts: &[(f32, f32)],
    corner_r: f32,
    stroke_w: Option<f32>,
    color: Hsla,
) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let mut pb = match stroke_w {
        Some(sw) => PathBuilder::stroke(px(sw)),
        None => PathBuilder::fill(),
    };
    let pt = |x: f32, y: f32| point(px(x), px(y));
    let mut started = false;
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];
        let v1 = (prev.0 - curr.0, prev.1 - curr.1);
        let v2 = (next.0 - curr.0, next.1 - curr.1);
        let l1 = v1.0.hypot(v1.1);
        let l2 = v2.0.hypot(v2.1);
        if l1 < 1e-3 || l2 < 1e-3 {
            continue;
        }
        let d = corner_r.min(l1 * 0.42).min(l2 * 0.42);
        let p_in = (curr.0 + v1.0 / l1 * d, curr.1 + v1.1 / l1 * d);
        let p_out = (curr.0 + v2.0 / l2 * d, curr.1 + v2.1 / l2 * d);
        if !started {
            pb.move_to(pt(p_in.0, p_in.1));
            started = true;
        } else {
            pb.line_to(pt(p_in.0, p_in.1));
        }
        let c1 = (p_in.0 + (curr.0 - p_in.0) * 0.56, p_in.1 + (curr.1 - p_in.1) * 0.56);
        let c2 = (p_out.0 + (curr.0 - p_out.0) * 0.56, p_out.1 + (curr.1 - p_out.1) * 0.56);
        pb.cubic_bezier_to(pt(p_out.0, p_out.1), pt(c1.0, c1.1), pt(c2.0, c2.1));
    }
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

/// Paints an Apple SF Symbols style 8-tooth continuous rounded gear silhouette.
fn paint_apple_gear(window: &mut Window, cx: f32, cy: f32, side: f32, sw: f32, primary: Hsla, secondary: Hsla) {
    let r_body = side * 0.27;
    let r_tip = side * 0.39;
    let tooth_w = (sw * 1.18).max(side * 0.115);

    // 8 smooth rounded pill teeth anchored cleanly inside the body ring
    for i in 0..8 {
        let a = (i as f32) * std::f32::consts::FRAC_PI_4;
        paint_capsule_segment(
            window,
            (cx + r_body * 0.92 * a.cos(), cy + r_body * 0.92 * a.sin()),
            (cx + r_tip * a.cos(), cy + r_tip * a.sin()),
            tooth_w,
            secondary,
        );
    }
    // Thick smooth outer gear ring + crisp inner hub ring
    paint_stroked_circle(window, cx, cy, side * 0.255, (sw * 1.35).max(side * 0.11), primary);
}

#[allow(clippy::too_many_arguments)]
fn paint_icon(
    name: IconName,
    ox: f32,
    oy: f32,
    side: f32,
    sw: f32,
    primary: Hsla,
    secondary: Hsla,
    multicolor: bool,
    var_value: Option<f32>,
    is_dark: bool,
    window: &mut Window,
) {
    let p = |u: f32, v: f32| -> Point<Pixels> { point(px(ox + side * u), px(oy + side * v)) };
    let inactive_seg = primary.opacity(0.24);

    // Official Apple macOS 27 semantic multicolor hues
    let mc_blue = Hsla::from(rgba(if is_dark { 0x0A84FFFF } else { 0x007AFFFF }));
    let mc_green = Hsla::from(rgba(if is_dark { 0x30D158FF } else { 0x28B84EFF }));
    let mc_amber = Hsla::from(rgba(if is_dark { 0xFFD60AFF } else { 0xFF9F0AFF }));
    let mc_red = Hsla::from(rgba(if is_dark { 0xFF453AFF } else { 0xFF383CFF }));
    let mc_white = gpui::white();

    match name {
        IconName::Sun => {
            let col = if multicolor { mc_amber } else { primary };
            let ray_col = if multicolor { mc_amber } else { secondary };
            if multicolor {
                paint_filled_circle(window, ox + side * 0.5, oy + side * 0.5, side * 0.20, col);
            } else {
                paint_stroked_circle(window, ox + side * 0.5, oy + side * 0.5, side * 0.185, sw, col);
            }
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                paint_capsule_segment(
                    window,
                    (ox + side * (0.5 + 0.31 * a.cos()), oy + side * (0.5 + 0.31 * a.sin())),
                    (ox + side * (0.5 + 0.41 * a.cos()), oy + side * (0.5 + 0.41 * a.sin())),
                    sw * 0.92,
                    ray_col,
                );
            }
        }
        IconName::Moon => {
            let col = if multicolor {
                Hsla::from(rgba(if is_dark { 0x8E9EFFFF } else { 0x5856D6FF }))
            } else {
                primary
            };
            let cx_p = ox + side * 0.50;
            let cy_p = oy + side * 0.50;
            let r_out = side * 0.36;
            let cut_cx = cx_p + side * 0.17;
            let cut_cy = cy_p - side * 0.13;
            let r_in = side * 0.31;

            let dx = cut_cx - cx_p;
            let dy = cut_cy - cy_p;
            let d = (dx * dx + dy * dy).sqrt();
            let base_angle = dy.atan2(dx);
            let cos_alpha =
                ((r_out * r_out + d * d - r_in * r_in) / (2.0 * r_out * d)).clamp(-1.0, 1.0);
            let alpha = cos_alpha.acos();
            let out_start = base_angle + alpha;
            let out_end = base_angle - alpha + std::f32::consts::TAU;

            let mut pb = PathBuilder::fill();
            let steps = 28usize;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = out_start + (out_end - out_start) * t;
                let pt = point(px(cx_p + r_out * a.cos()), px(cy_p + r_out * a.sin()));
                if i == 0 {
                    pb.move_to(pt);
                } else {
                    pb.line_to(pt);
                }
            }
            let p1x = cx_p + r_out * out_end.cos();
            let p1y = cy_p + r_out * out_end.sin();
            let p2x = cx_p + r_out * out_start.cos();
            let p2y = cy_p + r_out * out_start.sin();
            let mut in_start = (p1y - cut_cy).atan2(p1x - cut_cx);
            let mut in_end = (p2y - cut_cy).atan2(p2x - cut_cx);
            while in_end > in_start {
                in_end -= std::f32::consts::TAU;
            }
            if in_start - in_end > std::f32::consts::PI {
                in_start -= std::f32::consts::TAU;
            }
            for i in 1..steps {
                let t = i as f32 / steps as f32;
                let a = in_start + (in_end - in_start) * t;
                pb.line_to(point(px(cut_cx + r_in * a.cos()), px(cut_cy + r_in * a.sin())));
            }
            pb.close();
            if let Ok(path) = pb.build() {
                window.paint_path(path, col);
            }
        }
        IconName::Search => {
            let cx_p = ox + side * 0.43;
            let cy_p = oy + side * 0.43;
            let r = side * 0.27;
            paint_stroked_circle(window, cx_p, cy_p, r, sw, primary);
            let d = r * 0.72;
            paint_capsule_segment(
                window,
                (cx_p + d, cy_p + d),
                (ox + side * 0.84, oy + side * 0.84),
                sw * 1.12,
                secondary,
            );
        }
        IconName::Inbox => {
            let col = if multicolor { mc_blue } else { primary };
            let pts = [
                (ox + side * 0.16, oy + side * 0.56),
                (ox + side * 0.25, oy + side * 0.20),
                (ox + side * 0.75, oy + side * 0.20),
                (ox + side * 0.84, oy + side * 0.56),
                (ox + side * 0.84, oy + side * 0.80),
                (ox + side * 0.16, oy + side * 0.80),
            ];
            paint_rounded_polygon(window, &pts, side * 0.08, Some(sw), col);
            let shelf_col = if multicolor { col.opacity(0.65) } else { secondary };
            paint_capsule_segment(window, (ox + side * 0.17, oy + side * 0.56), (ox + side * 0.36, oy + side * 0.56), sw * 0.92, shelf_col);
            paint_capsule_segment(window, (ox + side * 0.36, oy + side * 0.56), (ox + side * 0.42, oy + side * 0.65), sw * 0.92, shelf_col);
            paint_capsule_segment(window, (ox + side * 0.42, oy + side * 0.65), (ox + side * 0.58, oy + side * 0.65), sw * 0.92, shelf_col);
            paint_capsule_segment(window, (ox + side * 0.58, oy + side * 0.65), (ox + side * 0.64, oy + side * 0.56), sw * 0.92, shelf_col);
            paint_capsule_segment(window, (ox + side * 0.64, oy + side * 0.56), (ox + side * 0.83, oy + side * 0.56), sw * 0.92, shelf_col);
        }
        IconName::Clock => {
            paint_stroked_circle(window, ox + side * 0.5, oy + side * 0.5, side * 0.37, sw, secondary);
            let hand_col = if multicolor { mc_amber } else { primary };
            paint_capsule_segment(
                window,
                (ox + side * 0.50, oy + side * 0.28),
                (ox + side * 0.50, oy + side * 0.51),
                sw,
                hand_col,
            );
            paint_capsule_segment(
                window,
                (ox + side * 0.50, oy + side * 0.51),
                (ox + side * 0.67, oy + side * 0.60),
                sw,
                hand_col,
            );
        }
        IconName::CheckCircle => {
            if multicolor {
                paint_filled_circle(window, ox + side * 0.5, oy + side * 0.5, side * 0.43, mc_green);
            } else {
                paint_stroked_circle(
                    window,
                    ox + side * 0.5,
                    oy + side * 0.5,
                    side * 0.38,
                    sw,
                    secondary,
                );
            }
            paint_rounded_checkmark(
                window,
                (ox + side * 0.30, oy + side * 0.52),
                (ox + side * 0.44, oy + side * 0.66),
                (ox + side * 0.71, oy + side * 0.36),
                sw * 1.18,
                if multicolor { mc_white } else { primary },
            );
        }
        IconName::Sliders => {
            paint_capsule_segment(
                window,
                (ox + side * 0.16, oy + side * 0.31),
                (ox + side * 0.84, oy + side * 0.31),
                sw * 0.92,
                secondary,
            );
            paint_capsule_segment(
                window,
                (ox + side * 0.16, oy + side * 0.69),
                (ox + side * 0.84, oy + side * 0.69),
                sw * 0.92,
                secondary,
            );
            let knob_col = if multicolor { mc_blue } else { primary };
            paint_filled_circle(window, ox + side * 0.35, oy + side * 0.31, side * 0.105, knob_col);
            paint_filled_circle(window, ox + side * 0.65, oy + side * 0.69, side * 0.105, knob_col);
        }
        IconName::Plus => {
            paint_capsule_segment(window, (ox + side * 0.50, oy + side * 0.20), (ox + side * 0.50, oy + side * 0.80), sw * 1.08, primary);
            paint_capsule_segment(window, (ox + side * 0.20, oy + side * 0.50), (ox + side * 0.80, oy + side * 0.50), sw * 1.08, primary);
        }
        IconName::Minus => {
            paint_capsule_segment(window, (ox + side * 0.20, oy + side * 0.50), (ox + side * 0.80, oy + side * 0.50), sw * 1.08, primary);
        }
        IconName::Close => {
            paint_capsule_segment(window, (ox + side * 0.25, oy + side * 0.25), (ox + side * 0.75, oy + side * 0.75), sw * 1.02, primary);
            paint_capsule_segment(window, (ox + side * 0.75, oy + side * 0.25), (ox + side * 0.25, oy + side * 0.75), sw * 1.02, primary);
        }
        IconName::ChevronRight => {
            paint_rounded_checkmark(
                window,
                (ox + side * 0.36, oy + side * 0.22),
                (ox + side * 0.65, oy + side * 0.50),
                (ox + side * 0.36, oy + side * 0.78),
                sw * 1.08,
                primary,
            );
        }
        IconName::ChevronLeft => {
            paint_rounded_checkmark(
                window,
                (ox + side * 0.64, oy + side * 0.22),
                (ox + side * 0.35, oy + side * 0.50),
                (ox + side * 0.64, oy + side * 0.78),
                sw * 1.08,
                primary,
            );
        }
        IconName::ChevronDown => {
            paint_rounded_checkmark(
                window,
                (ox + side * 0.22, oy + side * 0.36),
                (ox + side * 0.50, oy + side * 0.65),
                (ox + side * 0.78, oy + side * 0.36),
                sw * 1.08,
                primary,
            );
        }
        IconName::ChevronUp => {
            paint_rounded_checkmark(
                window,
                (ox + side * 0.22, oy + side * 0.64),
                (ox + side * 0.50, oy + side * 0.35),
                (ox + side * 0.78, oy + side * 0.64),
                sw * 1.08,
                primary,
            );
        }
        IconName::Check => {
            paint_rounded_checkmark(
                window,
                (ox + side * 0.18, oy + side * 0.54),
                (ox + side * 0.42, oy + side * 0.78),
                (ox + side * 0.84, oy + side * 0.24),
                sw * 1.2,
                if multicolor { mc_green } else { primary },
            );
        }
        IconName::Help => {
            let mut pb = PathBuilder::stroke(px(sw * 1.02));
            pb.move_to(p(0.34, 0.33));
            pb.cubic_bezier_to(p(0.50, 0.18), p(0.34, 0.22), p(0.41, 0.18));
            pb.cubic_bezier_to(p(0.67, 0.32), p(0.60, 0.18), p(0.67, 0.24));
            pb.cubic_bezier_to(p(0.50, 0.52), p(0.67, 0.42), p(0.54, 0.46));
            pb.line_to(p(0.50, 0.61));
            if let Ok(path) = pb.build() {
                window.paint_path(path, primary);
            }
            paint_filled_circle(
                window,
                ox + side * 0.50,
                oy + side * 0.78,
                (sw * 0.56).max(0.95),
                primary,
            );
        }
        IconName::Folder => {
            if multicolor {
                // Modern macOS 27 two-layer Finder folder: soft sky-blue back tab + vibrant blue front pocket
                let back_col = Hsla::from(rgba(if is_dark { 0x64D2FFFF } else { 0x5AC8FAFF }));
                let back_pts = [
                    (ox + side * 0.10, oy + side * 0.21),
                    (ox + side * 0.40, oy + side * 0.21),
                    (ox + side * 0.50, oy + side * 0.31),
                    (ox + side * 0.90, oy + side * 0.31),
                    (ox + side * 0.90, oy + side * 0.78),
                    (ox + side * 0.10, oy + side * 0.78),
                ];
                paint_rounded_polygon(window, &back_pts, side * 0.10, None, back_col);

                let mut pocket = PathBuilder::fill();
                add_rounded_rect(
                    &mut pocket,
                    ox + side * 0.10,
                    oy + side * 0.35,
                    side * 0.80,
                    side * 0.47,
                    side * 0.11,
                );
                if let Ok(path) = pocket.build() {
                    window.paint_path(path, mc_blue);
                }
            } else {
                let pts = [
                    (ox + side * 0.13, oy + side * 0.24),
                    (ox + side * 0.40, oy + side * 0.24),
                    (ox + side * 0.49, oy + side * 0.34),
                    (ox + side * 0.87, oy + side * 0.34),
                    (ox + side * 0.87, oy + side * 0.79),
                    (ox + side * 0.13, oy + side * 0.79),
                ];
                paint_rounded_polygon(window, &pts, side * 0.095, Some(sw), primary);
            }
        }
        IconName::Document => {
            let mut doc = PathBuilder::stroke(px(sw));
            doc.move_to(p(0.24, 0.14));
            doc.line_to(p(0.58, 0.14));
            doc.line_to(p(0.76, 0.32));
            doc.line_to(p(0.76, 0.86));
            doc.line_to(p(0.24, 0.86));
            doc.close();
            if let Ok(path) = doc.build() {
                window.paint_path(path, primary);
            }
            let mut lines = PathBuilder::stroke(px(sw * 0.85));
            lines.move_to(p(0.58, 0.14));
            lines.line_to(p(0.58, 0.32));
            lines.line_to(p(0.76, 0.32));
            lines.move_to(p(0.36, 0.52));
            lines.line_to(p(0.64, 0.52));
            lines.move_to(p(0.36, 0.68));
            lines.line_to(p(0.58, 0.68));
            if let Ok(path) = lines.build() {
                window.paint_path(path, secondary);
            }
        }
        IconName::Trash => {
            let col = if multicolor { mc_red } else { primary };
            let mut pb = PathBuilder::stroke(px(sw));
            pb.move_to(p(0.18, 0.28));
            pb.line_to(p(0.82, 0.28));
            pb.move_to(p(0.38, 0.28));
            pb.line_to(p(0.40, 0.18));
            pb.line_to(p(0.60, 0.18));
            pb.line_to(p(0.62, 0.28));
            pb.move_to(p(0.26, 0.28));
            pb.line_to(p(0.30, 0.82));
            pb.line_to(p(0.70, 0.82));
            pb.line_to(p(0.74, 0.28));
            if let Ok(path) = pb.build() {
                window.paint_path(path, col);
            }
            let mut ribs = PathBuilder::stroke(px(sw * 0.85));
            ribs.move_to(p(0.43, 0.42));
            ribs.line_to(p(0.44, 0.70));
            ribs.move_to(p(0.57, 0.42));
            ribs.line_to(p(0.56, 0.70));
            if let Ok(path) = ribs.build() {
                window.paint_path(path, if multicolor { col.opacity(0.68) } else { secondary });
            }
        }
        IconName::Photo => {
            let mut frame = PathBuilder::stroke(px(sw));
            add_rounded_rect(
                &mut frame,
                ox + side * 0.14,
                oy + side * 0.18,
                side * 0.72,
                side * 0.64,
                side * 0.12,
            );
            if let Ok(path) = frame.build() {
                window.paint_path(path, secondary);
            }
            paint_filled_circle(
                window,
                ox + side * 0.34,
                oy + side * 0.36,
                side * 0.065,
                if multicolor { mc_amber } else { primary },
            );
            let mut mtn = PathBuilder::stroke(px(sw));
            mtn.move_to(p(0.18, 0.74));
            mtn.line_to(p(0.42, 0.50));
            mtn.line_to(p(0.56, 0.63));
            mtn.line_to(p(0.68, 0.52));
            mtn.line_to(p(0.84, 0.72));
            if let Ok(path) = mtn.build() {
                window.paint_path(path, if multicolor { mc_green } else { primary });
            }
        }
        IconName::Sparkles => {
            // Optically centered two-star composition: combined bounds x∈[0.11, 0.89], y∈[0.15, 0.85]
            // -> exact (0.50, 0.50) center with balanced visual mass inside square AppIcon tiles.
            let mut big = PathBuilder::fill();
            big.move_to(p(0.45, 0.17));
            big.cubic_bezier_to(p(0.79, 0.51), p(0.49, 0.41), p(0.55, 0.47));
            big.cubic_bezier_to(p(0.45, 0.85), p(0.55, 0.55), p(0.49, 0.61));
            big.cubic_bezier_to(p(0.11, 0.51), p(0.41, 0.61), p(0.35, 0.55));
            big.cubic_bezier_to(p(0.45, 0.17), p(0.35, 0.47), p(0.41, 0.41));
            big.close();
            if let Ok(path) = big.build() {
                window.paint_path(path, if multicolor { mc_blue } else { primary });
            }
            let mut small = PathBuilder::fill();
            small.move_to(p(0.75, 0.15));
            small.line_to(p(0.79, 0.25));
            small.line_to(p(0.89, 0.29));
            small.line_to(p(0.79, 0.33));
            small.line_to(p(0.75, 0.43));
            small.line_to(p(0.71, 0.33));
            small.line_to(p(0.61, 0.29));
            small.line_to(p(0.71, 0.25));
            small.close();
            if let Ok(path) = small.build() {
                window.paint_path(path, if multicolor { mc_amber } else { secondary });
            }
        }
        IconName::Info => {
            if multicolor {
                paint_filled_circle(window, ox + side * 0.5, oy + side * 0.5, side * 0.43, mc_blue);
            } else {
                paint_stroked_circle(
                    window,
                    ox + side * 0.5,
                    oy + side * 0.5,
                    side * 0.38,
                    sw,
                    secondary,
                );
            }
            let fg = if multicolor { mc_white } else { primary };
            paint_filled_circle(window, ox + side * 0.50, oy + side * 0.30, (sw * 0.56).max(1.0), fg);
            paint_capsule_segment(
                window,
                (ox + side * 0.50, oy + side * 0.46),
                (ox + side * 0.50, oy + side * 0.71),
                sw * 1.12,
                fg,
            );
        }
        IconName::Warning => {
            let tri_pts = if multicolor {
                [
                    (ox + side * 0.50, oy + side * 0.13),
                    (ox + side * 0.91, oy + side * 0.84),
                    (ox + side * 0.09, oy + side * 0.84),
                ]
            } else {
                [
                    (ox + side * 0.50, oy + side * 0.15),
                    (ox + side * 0.86, oy + side * 0.81),
                    (ox + side * 0.14, oy + side * 0.81),
                ]
            };
            paint_rounded_polygon(
                window,
                &tri_pts,
                side * 0.15,
                if multicolor { None } else { Some(sw) },
                if multicolor { mc_amber } else { secondary },
            );
            let fg = if multicolor {
                if is_dark {
                    Hsla::from(rgba(0x1C1C1EFF))
                } else {
                    mc_white
                }
            } else {
                primary
            };
            paint_capsule_segment(
                window,
                (ox + side * 0.50, oy + side * 0.39),
                (ox + side * 0.50, oy + side * 0.57),
                sw * 1.08,
                fg,
            );
            paint_filled_circle(window, ox + side * 0.50, oy + side * 0.71, (sw * 0.54).max(0.95), fg);
        }
        IconName::Ellipsis => {
            let r = (side * 0.085).max(1.1);
            paint_filled_circle(window, ox + side * 0.22, oy + side * 0.50, r, primary);
            paint_filled_circle(window, ox + side * 0.50, oy + side * 0.50, r, primary);
            paint_filled_circle(window, ox + side * 0.78, oy + side * 0.50, r, primary);
        }
        IconName::SidebarLeft => {
            let mut frame = PathBuilder::stroke(px(sw));
            add_rounded_rect(
                &mut frame,
                ox + side * 0.14,
                oy + side * 0.18,
                side * 0.72,
                side * 0.64,
                side * 0.12,
            );
            if let Ok(path) = frame.build() {
                window.paint_path(path, primary);
            }
            let mut div_line = PathBuilder::stroke(px(sw));
            div_line.move_to(p(0.40, 0.18));
            div_line.line_to(p(0.40, 0.82));
            if let Ok(path) = div_line.build() {
                window.paint_path(path, secondary);
            }
        }
        IconName::ArrowUpRight => {
            let mut pb = PathBuilder::stroke(px(sw * 1.05));
            pb.move_to(p(0.28, 0.72));
            pb.line_to(p(0.72, 0.28));
            pb.move_to(p(0.38, 0.28));
            pb.line_to(p(0.72, 0.28));
            pb.line_to(p(0.72, 0.62));
            if let Ok(path) = pb.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Star => {
            let cx_p = ox + side * 0.5;
            let cy_p = oy + side * 0.52;
            let outer_r = side * 0.39;
            let inner_r = side * 0.17;
            let mut pb = PathBuilder::fill();
            for i in 0..10 {
                let r = if i % 2 == 0 { outer_r } else { inner_r };
                let a = (i as f32) * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                let pt = point(px(cx_p + r * a.cos()), px(cy_p + r * a.sin()));
                if i == 0 {
                    pb.move_to(pt);
                } else {
                    pb.line_to(pt);
                }
            }
            pb.close();
            if let Ok(path) = pb.build() {
                window.paint_path(path, if multicolor { mc_amber } else { primary });
            }
        }
        IconName::Bell => {
            let col = if multicolor { mc_amber } else { primary };
            let mut dome = PathBuilder::stroke(px(sw));
            dome.move_to(p(0.24, 0.67));
            dome.cubic_bezier_to(p(0.28, 0.53), p(0.24, 0.62), p(0.28, 0.58));
            dome.line_to(p(0.28, 0.42));
            dome.cubic_bezier_to(p(0.50, 0.19), p(0.28, 0.27), p(0.37, 0.19));
            dome.cubic_bezier_to(p(0.72, 0.42), p(0.63, 0.19), p(0.72, 0.27));
            dome.line_to(p(0.72, 0.53));
            dome.cubic_bezier_to(p(0.76, 0.67), p(0.72, 0.58), p(0.76, 0.62));
            dome.cubic_bezier_to(p(0.72, 0.70), p(0.78, 0.69), p(0.76, 0.70));
            dome.line_to(p(0.28, 0.70));
            dome.cubic_bezier_to(p(0.24, 0.67), p(0.24, 0.70), p(0.22, 0.69));
            dome.close();
            if let Ok(path) = dome.build() {
                window.paint_path(path, col);
            }
            paint_arc(
                window,
                ox + side * 0.50,
                oy + side * 0.74,
                side * 0.095,
                0.22,
                std::f32::consts::PI - 0.22,
                sw * 0.95,
                if multicolor { col } else { secondary },
            );
        }
        IconName::Gear => {
            paint_apple_gear(window, ox + side * 0.5, oy + side * 0.5, side, sw, primary, secondary);
        }
        IconName::Filter => {
            paint_capsule_segment(window, (ox + side * 0.18, oy + side * 0.28), (ox + side * 0.82, oy + side * 0.28), sw, primary);
            paint_capsule_segment(window, (ox + side * 0.28, oy + side * 0.50), (ox + side * 0.72, oy + side * 0.50), sw, primary);
            paint_capsule_segment(window, (ox + side * 0.40, oy + side * 0.72), (ox + side * 0.60, oy + side * 0.72), sw, primary);
        }
        // --- Extended SF Symbols + Variable Value glyphs ---
        IconName::Play => {
            let pts = [
                (ox + side * 0.27, oy + side * 0.18),
                (ox + side * 0.82, oy + side * 0.50),
                (ox + side * 0.27, oy + side * 0.82),
            ];
            paint_rounded_polygon(window, &pts, side * 0.09, None, primary);
        }
        IconName::Pause => {
            let mut pb = PathBuilder::fill();
            add_rounded_rect(&mut pb, ox + side * 0.24, oy + side * 0.20, side * 0.18, side * 0.60, side * 0.07);
            add_rounded_rect(&mut pb, ox + side * 0.58, oy + side * 0.20, side * 0.18, side * 0.60, side * 0.07);
            if let Ok(path) = pb.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::SpeakerWave => {
            let active_waves = active_variable_segments(var_value.unwrap_or(1.0), 3);
            // Cohesive single-hue Apple SF Symbols palette (never clashing black cone + electric blue waves)
            let cone_col = if multicolor { mc_blue } else { primary };
            let cone_pts = [
                (ox + side * 0.11, oy + side * 0.38),
                (ox + side * 0.27, oy + side * 0.38),
                (ox + side * 0.46, oy + side * 0.21),
                (ox + side * 0.46, oy + side * 0.79),
                (ox + side * 0.27, oy + side * 0.62),
                (ox + side * 0.11, oy + side * 0.62),
            ];
            paint_rounded_polygon(window, &cone_pts, side * 0.065, None, cone_col);
            let wave_cx = ox + side * 0.46;
            let wave_cy = oy + side * 0.50;
            let wave_dim = if multicolor { mc_blue.opacity(0.22) } else { inactive_seg };
            for (idx, r_frac) in [0.16_f32, 0.29, 0.42].iter().enumerate() {
                let col = if idx < active_waves {
                    if multicolor { mc_blue.opacity(0.78) } else { secondary }
                } else {
                    wave_dim
                };
                paint_arc(window, wave_cx, wave_cy, side * r_frac, -0.66, 0.66, sw * 1.0, col);
            }
        }
        IconName::Wifi => {
            let active_arcs = active_variable_segments(var_value.unwrap_or(1.0), 3);
            let cx_p = ox + side * 0.50;
            let cy_p = oy + side * 0.78;
            let active_col = if multicolor { mc_blue } else { primary };
            let dim_col = if multicolor { mc_blue.opacity(0.22) } else { inactive_seg };
            paint_filled_circle(
                window,
                cx_p,
                cy_p,
                (side * 0.078).max(1.3),
                if active_arcs > 0 { active_col } else { dim_col },
            );
            for (idx, r_frac) in [0.23_f32, 0.40, 0.57].iter().enumerate() {
                let col = if idx < active_arcs { active_col } else { dim_col };
                paint_arc(
                    window,
                    cx_p,
                    cy_p,
                    side * r_frac,
                    -std::f32::consts::FRAC_PI_2 - 0.76,
                    -std::f32::consts::FRAC_PI_2 + 0.76,
                    sw * 1.10,
                    col,
                );
            }
        }
        IconName::SignalBars => {
            let active_bars = active_variable_segments(var_value.unwrap_or(1.0), 4);
            let active_col = if multicolor { mc_green } else { primary };
            let dim_col = if multicolor { mc_green.opacity(0.22) } else { inactive_seg };
            let bar_w = side * 0.145;
            for i in 0..4 {
                let bh = side * (0.22 + 0.175 * i as f32);
                let bx = ox + side * (0.12 + 0.205 * i as f32);
                let by = oy + side * 0.85 - bh;
                let mut pb = PathBuilder::fill();
                add_rounded_rect(&mut pb, bx, by, bar_w, bh, bar_w * 0.5);
                if let Ok(path) = pb.build() {
                    window.paint_path(path, if i < active_bars { active_col } else { dim_col });
                }
            }
        }
        IconName::Battery => {
            let level = var_value.unwrap_or(0.78).clamp(0.0, 1.0);
            // Modern macOS 27 translucent subtle gray battery shell (never heavy harsh black outline)
            let shell_col = if multicolor {
                Hsla::from(rgba(if is_dark { 0xFFFFFF5C } else { 0x00000044 }))
            } else {
                secondary
            };
            let mut body = PathBuilder::stroke(px(sw * 0.82));
            add_rounded_rect(&mut body, ox + side * 0.08, oy + side * 0.25, side * 0.75, side * 0.50, side * 0.15);
            if let Ok(path) = body.build() {
                window.paint_path(path, shell_col);
            }
            let mut tip = PathBuilder::fill();
            add_rounded_rect(&mut tip, ox + side * 0.86, oy + side * 0.40, side * 0.07, side * 0.20, side * 0.035);
            if let Ok(path) = tip.build() {
                window.paint_path(path, shell_col);
            }
            if level > 0.02 {
                let fill_col = if multicolor {
                    if level < 0.20 {
                        mc_red
                    } else if level < 0.40 {
                        mc_amber
                    } else {
                        mc_green
                    }
                } else {
                    primary
                };
                let max_w = side * 0.61;
                let mut charge = PathBuilder::fill();
                add_rounded_rect(
                    &mut charge,
                    ox + side * 0.15,
                    oy + side * 0.33,
                    (max_w * level).max(side * 0.09),
                    side * 0.34,
                    side * 0.085,
                );
                if let Ok(path) = charge.build() {
                    window.paint_path(path, fill_col);
                }
            }
        }
        IconName::Eye => {
            let mut lid = PathBuilder::stroke(px(sw));
            lid.move_to(p(0.12, 0.50));
            lid.cubic_bezier_to(p(0.88, 0.50), p(0.30, 0.22), p(0.70, 0.22));
            lid.cubic_bezier_to(p(0.12, 0.50), p(0.70, 0.78), p(0.30, 0.78));
            lid.close();
            if let Ok(path) = lid.build() {
                window.paint_path(path, secondary);
            }
            paint_filled_circle(window, ox + side * 0.50, oy + side * 0.50, side * 0.13, primary);
        }
        IconName::EyeSlash => {
            let mut lid = PathBuilder::stroke(px(sw));
            lid.move_to(p(0.12, 0.50));
            lid.cubic_bezier_to(p(0.88, 0.50), p(0.30, 0.22), p(0.70, 0.22));
            lid.cubic_bezier_to(p(0.12, 0.50), p(0.70, 0.78), p(0.30, 0.78));
            lid.close();
            if let Ok(path) = lid.build() {
                window.paint_path(path, secondary);
            }
            paint_filled_circle(window, ox + side * 0.50, oy + side * 0.50, side * 0.11, secondary);
            let mut slash = PathBuilder::stroke(px(sw * 1.1));
            slash.move_to(p(0.18, 0.18));
            slash.line_to(p(0.82, 0.82));
            if let Ok(path) = slash.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Lock => {
            let mut shackle = PathBuilder::stroke(px(sw));
            shackle.move_to(p(0.34, 0.44));
            shackle.line_to(p(0.34, 0.30));
            shackle.cubic_bezier_to(p(0.66, 0.30), p(0.34, 0.14), p(0.66, 0.14));
            shackle.line_to(p(0.66, 0.44));
            if let Ok(path) = shackle.build() {
                window.paint_path(path, secondary);
            }
            let mut body = PathBuilder::stroke(px(sw));
            add_rounded_rect(&mut body, ox + side * 0.22, oy + side * 0.44, side * 0.56, side * 0.40, side * 0.10);
            if let Ok(path) = body.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Copy => {
            let mut back = PathBuilder::stroke(px(sw * 0.92));
            add_rounded_rect(&mut back, ox + side * 0.34, oy + side * 0.16, side * 0.48, side * 0.54, side * 0.08);
            if let Ok(path) = back.build() {
                window.paint_path(path, secondary);
            }
            let mut front = PathBuilder::stroke(px(sw));
            add_rounded_rect(&mut front, ox + side * 0.18, oy + side * 0.30, side * 0.48, side * 0.54, side * 0.08);
            if let Ok(path) = front.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Share => {
            let mut box_p = PathBuilder::stroke(px(sw));
            box_p.move_to(p(0.24, 0.44));
            box_p.line_to(p(0.24, 0.82));
            box_p.line_to(p(0.76, 0.82));
            box_p.line_to(p(0.76, 0.44));
            if let Ok(path) = box_p.build() {
                window.paint_path(path, secondary);
            }
            let mut arrow = PathBuilder::stroke(px(sw * 1.05));
            arrow.move_to(p(0.50, 0.62));
            arrow.line_to(p(0.50, 0.18));
            arrow.move_to(p(0.34, 0.34));
            arrow.line_to(p(0.50, 0.18));
            arrow.line_to(p(0.66, 0.34));
            if let Ok(path) = arrow.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Download => {
            let mut tray = PathBuilder::stroke(px(sw));
            tray.move_to(p(0.20, 0.68));
            tray.line_to(p(0.20, 0.82));
            tray.line_to(p(0.80, 0.82));
            tray.line_to(p(0.80, 0.68));
            if let Ok(path) = tray.build() {
                window.paint_path(path, secondary);
            }
            let mut arrow = PathBuilder::stroke(px(sw * 1.05));
            arrow.move_to(p(0.50, 0.18));
            arrow.line_to(p(0.50, 0.64));
            arrow.move_to(p(0.32, 0.48));
            arrow.line_to(p(0.50, 0.66));
            arrow.line_to(p(0.68, 0.48));
            if let Ok(path) = arrow.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Upload => {
            let mut tray = PathBuilder::stroke(px(sw));
            tray.move_to(p(0.20, 0.68));
            tray.line_to(p(0.20, 0.82));
            tray.line_to(p(0.80, 0.82));
            tray.line_to(p(0.80, 0.68));
            if let Ok(path) = tray.build() {
                window.paint_path(path, secondary);
            }
            let mut arrow = PathBuilder::stroke(px(sw * 1.05));
            arrow.move_to(p(0.50, 0.64));
            arrow.line_to(p(0.50, 0.18));
            arrow.move_to(p(0.32, 0.34));
            arrow.line_to(p(0.50, 0.18));
            arrow.line_to(p(0.68, 0.34));
            if let Ok(path) = arrow.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Refresh => {
            paint_arc(
                window,
                ox + side * 0.50,
                oy + side * 0.50,
                side * 0.32,
                -0.4,
                std::f32::consts::TAU - 1.2,
                sw,
                primary,
            );
            let mut head = PathBuilder::stroke(px(sw));
            head.move_to(p(0.74, 0.20));
            head.line_to(p(0.80, 0.38));
            head.line_to(p(0.62, 0.36));
            if let Ok(path) = head.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Pencil => {
            let mut pb = PathBuilder::stroke(px(sw));
            pb.move_to(p(0.20, 0.80));
            pb.line_to(p(0.26, 0.60));
            pb.line_to(p(0.66, 0.20));
            pb.line_to(p(0.80, 0.34));
            pb.line_to(p(0.40, 0.74));
            pb.close();
            if let Ok(path) = pb.build() {
                window.paint_path(path, primary);
            }
        }
        IconName::Link => {
            let mut pb = PathBuilder::stroke(px(sw));
            pb.move_to(p(0.42, 0.58));
            pb.line_to(p(0.58, 0.42));
            if let Ok(path) = pb.build() {
                window.paint_path(path, primary);
            }
            paint_arc(window, ox + side * 0.34, oy + side * 0.66, side * 0.16, 0.5, 4.1, sw, secondary);
            paint_arc(window, ox + side * 0.66, oy + side * 0.34, side * 0.16, -2.6, 1.0, sw, secondary);
        }
        IconName::User => {
            paint_stroked_circle(window, ox + side * 0.50, oy + side * 0.33, side * 0.16, sw, primary);
            let mut shoulders = PathBuilder::stroke(px(sw));
            shoulders.move_to(p(0.20, 0.82));
            shoulders.cubic_bezier_to(p(0.80, 0.82), p(0.24, 0.56), p(0.76, 0.56));
            if let Ok(path) = shoulders.build() {
                window.paint_path(path, secondary);
            }
        }
        IconName::Terminal => {
            let mut frame = PathBuilder::stroke(px(sw));
            add_rounded_rect(&mut frame, ox + side * 0.12, oy + side * 0.18, side * 0.76, side * 0.64, side * 0.12);
            if let Ok(path) = frame.build() {
                window.paint_path(path, secondary);
            }
            let mut prompt = PathBuilder::stroke(px(sw * 1.05));
            prompt.move_to(p(0.26, 0.38));
            prompt.line_to(p(0.42, 0.50));
            prompt.line_to(p(0.26, 0.62));
            prompt.move_to(p(0.48, 0.62));
            prompt.line_to(p(0.70, 0.62));
            if let Ok(path) = prompt.build() {
                window.paint_path(path, primary);
            }
        }
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let size = grid.snap_even(self.size);
        let primary = self.color.unwrap_or(tokens.text.primary);
        let secondary = match self.secondary_color {
            Some(c) => c,
            None => match self.rendering_mode {
                IconRenderingMode::Hierarchical => primary.opacity(0.45),
                IconRenderingMode::Monochrome | IconRenderingMode::Multicolor => primary,
            },
        };
        let multicolor = self.rendering_mode == IconRenderingMode::Multicolor;
        let var_value = self.variable_value;
        let is_dark = tokens.mode.is_dark();
        let weight = self.weight;
        let name = self.name;

        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let side = w.min(h);
                if side <= 1.0 {
                    return;
                }
                let ox = f32::from(bounds.origin.x) + (w - side) * 0.5;
                let oy = f32::from(bounds.origin.y) + (h - side) * 0.5;
                let sw = (weight.base_stroke_at_16() * (side / 16.0)).clamp(1.0, 3.2);
                paint_icon(
                    name,
                    ox,
                    oy,
                    side,
                    sw,
                    primary,
                    secondary,
                    multicolor,
                    var_value,
                    is_dark,
                    window,
                );
            },
        )
        .relative()
        .w(size)
        .h(size)
        .flex_shrink_0()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_weight_strokes_increase_monotonically() {
        assert!(IconWeight::Regular.base_stroke_at_16() < IconWeight::Medium.base_stroke_at_16());
        assert!(IconWeight::Medium.base_stroke_at_16() < IconWeight::Semibold.base_stroke_at_16());
    }

    #[test]
    fn variable_value_quantizes_cleanly_across_segment_counts() {
        assert_eq!(active_variable_segments(0.0, 3), 0);
        assert_eq!(active_variable_segments(0.30, 3), 1);
        assert_eq!(active_variable_segments(0.65, 3), 2);
        assert_eq!(active_variable_segments(1.0, 3), 3);
        assert_eq!(active_variable_segments(f32::NAN, 4), 0);
    }

    #[test]
    fn rounded_checkmark_builds_valid_path_across_all_checkbox_sizes() {
        for side in [12.0_f32, 14.0, 16.0, 18.0, 20.0] {
            let path = build_rounded_checkmark_path(
                (side * 0.24, side * 0.53),
                (side * 0.43, side * 0.72),
                (side * 0.77, side * 0.30),
                (side * 0.135).clamp(1.65, 2.5),
            );
            assert!(path.is_some(), "rounded checkmark failed at side={side}");
        }
    }
}
