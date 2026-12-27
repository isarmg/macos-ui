//! Apple macOS 27 indicators: determinate & indeterminate `ProgressBar`, auto-spinning 12-petal
//! `Spinner`, `StorageBar`, and `CapacityBar`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, px, relative, rgba,
};
use ui_theme::ActiveThemeExt;

use crate::surface::continuous_layer;

/// Capsule determinate or indeterminate progress bar (`NSProgressIndicator` bar style).
#[derive(IntoElement)]
pub struct ProgressBar {
    progress: f32, // 0.0..=1.0
    height: Pixels,
    indeterminate_id: Option<ElementId>,
}

impl ProgressBar {
    pub fn new(progress: f32) -> Self {
        Self {
            progress: progress.clamp(0.0, 1.0),
            height: px(5.0),
            indeterminate_id: None,
        }
    }

    /// Switches into a smoothly sliding indeterminate progress bar (respects `reduced_motion`).
    pub fn indeterminate(id: impl Into<ElementId>) -> Self {
        Self {
            progress: 0.32,
            height: px(5.0),
            indeterminate_id: Some(id.into()),
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let radius = px(f32::from(self.height) * 0.5);
        let cap_spec = tokens.capsule_corner(self.height);
        let fill_color = tokens.control.accent;

        let track = div()
            .relative()
            .w_full()
            .h(self.height)
            .rounded(radius)
            .overflow_hidden()
            .child(continuous_layer(
                cap_spec,
                Some(tokens.control.track_well),
                None,
                None,
            ));

        if let Some(anim_id) = self.indeterminate_id {
            if tokens.motion.reduced {
                return track
                    .child(
                        div()
                            .relative()
                            .h_full()
                            .w(relative(0.35))
                            .ml(relative(0.32))
                            .rounded(radius)
                            .child(continuous_layer(cap_spec, Some(fill_color), None, None)),
                    )
                    .into_any_element();
            }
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
        }
    }
}

/// Classic Apple macOS 12-petal radial activity indicator (`NSProgressIndicator` spinning style).
///
/// Supports both static `.phase(n)` and automatic smooth rotation via `.animated(id)` (960ms loop,
/// automatically freezes gracefully when `reduced_motion` is active).
#[derive(IntoElement)]
pub struct Spinner {
    size: Pixels,
    phase: usize,
    anim_id: Option<ElementId>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: px(16.0),
            phase: 0,
            anim_id: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Advances the leading bright petal index (`0..12`) manually.
    pub fn phase(mut self, phase: usize) -> Self {
        self.phase = phase % 12;
        self
    }

    /// Enables smooth built-in 12-step Apple rotation without external timers.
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
            let cx_pt = f32::from(bounds.origin.x) + w * 0.5;
            let cy_pt = f32::from(bounds.origin.y) + h * 0.5;
            let outer_r = w.min(h) * 0.45;
            let inner_r = outer_r * 0.46;
            let stroke_w = (w * 0.095).clamp(1.25, 2.4);

            for i in 0..12 {
                let angle =
                    (i as f32) * std::f32::consts::TAU / 12.0 - std::f32::consts::FRAC_PI_2;
                let dist = (i + 12 - (phase % 12)) % 12;
                let alpha = 0.16 + 0.78 * (1.0 - (dist as f32) / 11.0);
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let base_color = tokens.text.secondary;
        let size = self.size;

        if let Some(anim_id) = self.anim_id
            && !tokens.motion.reduced
        {
            return div()
                .w(size)
                .h(size)
                .flex_shrink_0()
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(960)).repeat(),
                    move |el, delta| {
                        let step = ((delta * 12.0).floor() as usize) % 12;
                        el.child(paint_spinner_canvas(size, step, base_color))
                    },
                )
                .into_any_element();
        }

        paint_spinner_canvas(size, self.phase, base_color).into_any_element()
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
            fraction: fraction.clamp(0.0, 1.0),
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let radius = px(f32::from(self.height) * 0.5);
        let track_spec = tokens.capsule_corner(self.height);

        let mut bar = div()
            .relative()
            .w_full()
            .h(self.height)
            .p(px(1.5))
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

        let total = self.segments.len();
        for (idx, seg) in self.segments.iter().enumerate() {
            let mut seg_el = div().relative().h_full().w(relative(seg.fraction)).bg(seg.color);
            if idx == 0 {
                seg_el = seg_el.rounded_l(radius);
            }
            if idx + 1 == total && seg.fraction > 0.95 {
                seg_el = seg_el.rounded_r(radius);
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
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded(px(999.0))
                                .bg(seg.color),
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
        Self {
            filled: filled.min(total),
            total,
            warning_at: (total * 6) / 10,
            critical_at: (total * 8) / 10,
        }
    }
}

impl RenderOnce for CapacityBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let track = tokens.control.track_well;
        let seg_spec = tokens.corner(px(2.5));
        let green = Hsla::from(rgba(0x34C759FF));
        let yellow = Hsla::from(rgba(0xFFCC00FF));
        let red = Hsla::from(rgba(0xFF3B30FF));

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
