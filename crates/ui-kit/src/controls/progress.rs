//! Apple macOS 27 indicators: determinate & indeterminate `ProgressBar`, determinate
//! `CircularProgress` donut ring, auto-spinning 8-petal `Spinner`, `StorageBar`, and `CapacityBar`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
    relative, rgba,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::surface::continuous_layer;

/// Capsule determinate or indeterminate progress bar (`NSProgressIndicator` bar style).
///
/// Aligned to Apple 27 (`Progress Indicators`, Change log 27.0.0): `4.0pt` default capsule track
/// with optional inline status label & readout.
#[derive(IntoElement)]
pub struct ProgressBar {
    progress: f32, // 0.0..=1.0
    height: Pixels,
    label: Option<SharedString>,
    readout: Option<SharedString>,
    indeterminate_id: Option<ElementId>,
}

#[inline]
fn sanitize_unit(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

impl ProgressBar {
    pub fn new(progress: f32) -> Self {
        Self {
            progress: sanitize_unit(progress),
            height: px(4.0),
            label: None,
            readout: None,
            indeterminate_id: None,
        }
    }

    /// Switches into a smoothly sliding indeterminate progress bar (respects `reduced_motion`).
    pub fn indeterminate(id: impl Into<ElementId>) -> Self {
        Self {
            progress: 0.32,
            height: px(4.0),
            label: None,
            readout: None,
            indeterminate_id: Some(id.into()),
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn readout(mut self, readout: impl Into<SharedString>) -> Self {
        self.readout = Some(readout.into());
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let height = grid.snap_even(self.height);
        let radius = px(f32::from(height) * 0.5);
        let cap_spec = tokens.capsule_corner(height);
        let fill_color = tokens.control.accent;

        let track = div()
            .relative()
            .w_full()
            .h(height)
            .rounded(radius)
            .overflow_hidden()
            .child(continuous_layer(
                cap_spec,
                Some(tokens.control.track_well),
                None,
                None,
            ));

        let bar_el = if let Some(anim_id) = self.indeterminate_id {
            if tokens.motion.reduced {
                track
                    .child(
                        div()
                            .relative()
                            .h_full()
                            .w(relative(0.35))
                            .ml(relative(0.32))
                            .rounded(radius)
                            .child(continuous_layer(cap_spec, Some(fill_color), None, None)),
                    )
                    .into_any_element()
            } else {
                let bar = div()
                    .relative()
                    .h_full()
                    .w(relative(0.34))
                    .rounded(radius)
                    .child(continuous_layer(cap_spec, Some(fill_color), None, None))
                    .with_animation(
                        anim_id,
                        Animation::new(Duration::from_millis(1250)).repeat(),
                        |el, delta| {
                            // Smooth ease-in-out sweep across the track (-34% -> +100%)
                            let eased = if delta < 0.5 {
                                2.0 * delta * delta
                            } else {
                                1.0 - (-2.0 * delta + 2.0).powi(2) * 0.5
                            };
                            el.ml(relative(-0.34 + 1.34 * eased))
                        },
                    );
                track.child(bar).into_any_element()
            }
        } else {
            track
                .child(
                    div()
                        .relative()
                        .h_full()
                        .w(relative(self.progress))
                        .rounded(radius)
                        .child(continuous_layer(cap_spec, Some(fill_color), None, None)),
                )
                .into_any_element()
        };

        if self.label.is_some() || self.readout.is_some() {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .when_some(self.label, |row, label| {
                            row.child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.primary)
                                    .child(label),
                            )
                        })
                        .when_some(self.readout, |row, readout| {
                            row.child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child(readout),
                            )
                        }),
                )
                .child(bar_el)
                .into_any_element()
        } else {
            bar_el
        }
    }
}

/// Official Apple macOS 27 determinate circular progress ring (`Progress Indicators` → Circular).
///
/// Aligns with Apple macOS 27's official Small (`16×16pt`) and Regular (`32×32pt`) circular
/// rings with rounded stroke caps and Accent active arc starting at 12 o'clock (`-π/2`).
#[derive(IntoElement)]
pub struct CircularProgress {
    progress: f32,
    size: Pixels,
    label: Option<SharedString>,
}

impl CircularProgress {
    /// Regular (`32×32pt`) macOS 27 determinate circular progress indicator.
    pub fn new(progress: f32) -> Self {
        Self {
            progress: sanitize_unit(progress),
            size: px(32.0),
            label: None,
        }
    }

    /// Small (`16×16pt`) macOS 27 determinate circular progress indicator.
    pub fn small(progress: f32) -> Self {
        Self::new(progress).size(px(16.0))
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Applies one of Apple macOS 27's 5 standard [`super::ControlSize`] tiers.
    pub fn control_size(mut self, size: super::ControlSize) -> Self {
        self.size = size.spinner_px();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

fn paint_round_cap(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    let mut pb = PathBuilder::fill();
    let segs = 12usize;
    for i in 0..segs {
        let a = (i as f32) * std::f32::consts::TAU / (segs as f32);
        let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
        if i == 0 {
            pb.move_to(pt);
        } else {
            pb.line_to(pt);
        }
    }
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

impl RenderOnce for CircularProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let size = grid.snap_even(self.size);
        let track_color = tokens.control.track_well;
        let fill_color = tokens.control.accent;
        let progress = self.progress;

        let ring = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let side = w.min(h);
                let cx_pt = f32::from(bounds.origin.x) + w * 0.5;
                let cy_pt = f32::from(bounds.origin.y) + h * 0.5;
                let stroke_w = (side * 0.125).clamp(2.0, 4.5);
                let r = (side - stroke_w) * 0.5;
                if r <= 0.5 {
                    return;
                }

                // Full circular track well (0..track_segs before close() avoids zero-length closing segment)
                let mut track = PathBuilder::stroke(px(stroke_w));
                let track_segs = 48usize;
                for i in 0..track_segs {
                    let a = (i as f32) * std::f32::consts::TAU / (track_segs as f32);
                    let pt = point(px(cx_pt + r * a.cos()), px(cy_pt + r * a.sin()));
                    if i == 0 {
                        track.move_to(pt);
                    } else {
                        track.line_to(pt);
                    }
                }
                track.close();
                if let Ok(path) = track.build() {
                    window.paint_path(path, track_color);
                }

                if progress <= 0.001 {
                    return;
                }

                let start_a = -std::f32::consts::FRAC_PI_2;
                let sweep = progress * std::f32::consts::TAU;
                let segs = ((progress * 56.0).ceil() as usize).max(8);
                let mut arc = PathBuilder::stroke(px(stroke_w));
                let full_circle = progress >= 0.999;
                let end_i = if full_circle { segs } else { segs + 1 };
                for i in 0..end_i {
                    let a = start_a + sweep * (i as f32) / (segs as f32);
                    let pt = point(px(cx_pt + r * a.cos()), px(cy_pt + r * a.sin()));
                    if i == 0 {
                        arc.move_to(pt);
                    } else {
                        arc.line_to(pt);
                    }
                }
                if full_circle {
                    arc.close();
                }
                if let Ok(path) = arc.build() {
                    window.paint_path(path, fill_color);
                }

                if progress < 0.999 {
                    let cap_r = stroke_w * 0.5;
                    let end_a = start_a + sweep;
                    paint_round_cap(
                        window,
                        cx_pt + r * start_a.cos(),
                        cy_pt + r * start_a.sin(),
                        cap_r,
                        fill_color,
                    );
                    paint_round_cap(
                        window,
                        cx_pt + r * end_a.cos(),
                        cy_pt + r * end_a.sin(),
                        cap_r,
                        fill_color,
                    );
                }
            },
        )
        .w(size)
        .h(size)
        .flex_shrink_0();

        if let Some(label) = self.label {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(ring)
                .child(
                    div()
                        .text_size(tokens.typography.body_sm)
                        .text_color(tokens.text.secondary)
                        .child(label),
                )
                .into_any_element()
        } else {
            ring.into_any_element()
        }
    }
}

/// Official Apple 27 8-petal radial activity indicator (`Progress Indicators` → Spinner).
///
/// Aligns with Apple 27's official Small (`14pt`), Regular (`20pt`), and Large (`35pt`) sizes,
/// 8 crisp 45°-spaced petals, optional inline status label, and automatic rotation via `.animated(id)`.
#[derive(IntoElement)]
pub struct Spinner {
    size: Pixels,
    phase: usize,
    label: Option<SharedString>,
    anim_id: Option<ElementId>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: px(20.0),
            phase: 0,
            label: None,
            anim_id: None,
        }
    }

    /// Apple 27 Small spinner (`14×14pt`).
    pub fn small() -> Self {
        Self::new().size(px(14.0))
    }

    /// Apple 27 Regular spinner (`20×20pt`).
    pub fn regular() -> Self {
        Self::new().size(px(20.0))
    }

    /// Apple 27 Large spinner (`35×35pt`).
    pub fn large() -> Self {
        Self::new().size(px(35.0))
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Applies one of Apple macOS 27's 5 standard [`super::ControlSize`] tiers.
    pub fn control_size(mut self, size: super::ControlSize) -> Self {
        self.size = size.spinner_px();
        self
    }

    /// Advances the leading bright petal index (`0..8`) manually.
    pub fn phase(mut self, phase: usize) -> Self {
        self.phase = phase % 8;
        self
    }

    /// Optional trailing status label (`Status...`) matching Apple 27 Progress Indicators.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Enables smooth built-in 8-step Apple rotation without external timers.
    pub fn animated(mut self, id: impl Into<ElementId>) -> Self {
        self.anim_id = Some(id.into());
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

fn paint_spinner_canvas(size: Pixels, phase: usize, base_color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            let side = w.min(h);
            let cx_pt = f32::from(bounds.origin.x) + w * 0.5;
            let cy_pt = f32::from(bounds.origin.y) + h * 0.5;
            let outer_r = side * 0.44;
            let inner_r = side * 0.21;
            let stroke_w = (side * 0.135).clamp(1.5, 4.6);

            // Apple 27 official 8-petal geometry (every 45°: 0°, 45°, ..., 315°)
            for i in 0..8 {
                let angle =
                    (i as f32) * std::f32::consts::TAU / 8.0 - std::f32::consts::FRAC_PI_2;
                let dist = (i + 8 - (phase % 8)) % 8;
                let alpha = 0.18 + 0.80 * (1.0 - (dist as f32) / 7.0);
                let mut pb = PathBuilder::stroke(px(stroke_w));
                pb.move_to(point(
                    px(cx_pt + inner_r * angle.cos()),
                    px(cy_pt + inner_r * angle.sin()),
                ));
                pb.line_to(point(
                    px(cx_pt + outer_r * angle.cos()),
                    px(cy_pt + outer_r * angle.sin()),
                ));
                if let Ok(path) = pb.build() {
                    window.paint_path(path, base_color.opacity(alpha));
                }
            }
        },
    )
    .w(size)
    .h(size)
    .flex_shrink_0()
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let base_color = tokens.text.secondary;
        let size = grid.snap_even(self.size);

        let wheel = if let Some(anim_id) = self.anim_id
            && !tokens.motion.reduced
        {
            div()
                .w(size)
                .h(size)
                .flex_shrink_0()
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(840)).repeat(),
                    move |el, delta| {
                        let step = ((delta * 8.0).floor() as usize) % 8;
                        el.child(paint_spinner_canvas(size, step, base_color))
                    },
                )
                .into_any_element()
        } else {
            paint_spinner_canvas(size, self.phase, base_color).into_any_element()
        };

        if let Some(label) = self.label {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(wheel)
                .child(
                    div()
                        .text_size(tokens.typography.body_sm)
                        .text_color(tokens.text.secondary)
                        .child(label),
                )
                .into_any_element()
        } else {
            wheel
        }
    }
}

/// Segment descriptor for [`StorageBar`] (e.g. macOS "About This Mac" Macintosh HD bar).
#[derive(Debug, Clone)]
pub struct StorageSegment {
    pub label: SharedString,
    pub fraction: f32,
    pub color: Hsla,
}

impl StorageSegment {
    pub fn new(label: impl Into<SharedString>, fraction: f32, color: Hsla) -> Self {
        Self {
            label: label.into(),
            fraction: sanitize_unit(fraction),
            color,
        }
    }
}

#[derive(IntoElement)]
pub struct StorageBar {
    segments: Vec<StorageSegment>,
    height: Pixels,
    show_legend: bool,
}

impl StorageBar {
    pub fn new(segments: impl IntoIterator<Item = StorageSegment>) -> Self {
        Self {
            segments: segments.into_iter().collect(),
            height: px(10.0),
            show_legend: true,
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }
}

impl RenderOnce for StorageBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let grid = PhysicalPixelGrid::from_window(window);
        let height = grid.snap_even(self.height);
        let pad = grid.snap(px(1.5));
        let radius = px(f32::from(height) * 0.5);
        let inner_r = px((f32::from(height) * 0.5 - f32::from(pad)).max(1.0));
        let track_spec = tokens.capsule_corner(height);

        let mut bar = div()
            .relative()
            .w_full()
            .h(height)
            .p(pad)
            .rounded(radius)
            .flex()
            .flex_row()
            .gap(px(2.0))
            .overflow_hidden()
            .child(continuous_layer(
                track_spec,
                Some(tokens.control.track_well),
                None,
                None,
            ));

        let total_fraction: f32 = self.segments.iter().map(|s| s.fraction).sum();
        let scale = if total_fraction > 1.0 {
            1.0 / total_fraction
        } else {
            1.0
        };
        let visible_segments: Vec<&StorageSegment> =
            self.segments.iter().filter(|s| s.fraction > 0.0).collect();
        let total = visible_segments.len();
        for (idx, seg) in visible_segments.iter().enumerate() {
            let mut seg_el = div()
                .relative()
                .h_full()
                .flex_shrink_1()
                .w(relative(seg.fraction * scale))
                .bg(seg.color);
            if idx == 0 {
                seg_el = seg_el.rounded_l(inner_r);
            }
            if idx + 1 == total && total_fraction >= 0.95 {
                seg_el = seg_el.rounded_r(inner_r);
            }
            bar = bar.child(seg_el);
        }

        let mut wrapper = div().w_full().flex().flex_col().gap(px(6.0)).child(bar);
        if self.show_legend {
            let mut legend = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(12.0));
            for seg in self.segments {
                legend = legend.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.secondary)
                        .child(
                            div()
                                .relative()
                                .w(px(8.0))
                                .h(px(8.0))
                                .child(continuous_layer(
                                    ContinuousCornerSpec::circle(px(8.0)),
                                    Some(seg.color),
                                    None,
                                    None,
                                )),
                        )
                        .child(seg.label),
                );
            }
            wrapper = wrapper.child(legend);
        }
        wrapper
    }
}

/// Classic macOS discrete level/capacity indicator (Green → Yellow → Red segments).
#[derive(IntoElement)]
pub struct CapacityBar {
    filled: usize,
    total: usize,
    warning_at: usize,
    critical_at: usize,
}

impl CapacityBar {
    pub fn new(filled: usize, total: usize) -> Self {
        let total = total.max(1);
        let (warning_at, critical_at) = if total < 3 {
            (total, total)
        } else {
            let w = ((total * 6) / 10).max(1);
            let c = ((total * 8) / 10).max(w);
            (w, c)
        };
        Self {
            filled: filled.min(total),
            total,
            warning_at,
            critical_at,
        }
    }
}

impl RenderOnce for CapacityBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let track = tokens.control.track_well;
        let seg_spec = tokens.corner(px(2.5));
        let (green, yellow, red) = if tokens.mode.is_dark() {
            (
                Hsla::from(rgba(0x30D158FF)),
                Hsla::from(rgba(0xFFD600FF)),
                Hsla::from(rgba(0xFF4245FF)),
            )
        } else {
            (
                Hsla::from(rgba(0x34C759FF)),
                Hsla::from(rgba(0xFFCC00FF)),
                Hsla::from(rgba(0xFF383CFF)),
            )
        };

        let mut row = div().flex().flex_row().items_center().gap(px(2.0));
        for i in 0..self.total {
            let color = if i >= self.filled {
                track
            } else if i >= self.critical_at {
                red
            } else if i >= self.warning_at {
                yellow
            } else {
                green
            };
            row = row.child(
                div()
                    .relative()
                    .w(px(10.0))
                    .h(px(10.0))
                    .child(continuous_layer(seg_spec, Some(color), None, None)),
            );
        }
        row
    }
}
