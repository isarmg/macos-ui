//! macOS 27 `Switch` built atop `gpui_base::Switch`.
//!
//! Signature macOS 27 geometry:
//! - Regular (`40×20pt`) or Compact (`36×18pt`) DPI-snapped even-pixel 40° G⁴ capsule track with
//!   Apple green ON tint (desaturates to neutral gray when window is Inactive)
//! - True circular white knob (`16×16pt` / `14×14pt`, uniform `2pt` snapped inset)
//!   with smooth `160ms` horizontal glide on user toggle (zero mount-time jump/slide).

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, RenderOnce, SharedString, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px, rgba,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, MotionCurve, PhysicalPixelGrid, RadiusScale};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_glass_layer};

type ChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    control_size: super::ControlSize,
    disabled: bool,
    accessibility_labels: Option<bool>,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            control_size: super::ControlSize::Regular,
            disabled: false,
            accessibility_labels: None,
            label: None,
            on_change: None,
        }
    }

    /// Uses macOS 27 compact inspector scale (`36×18pt`) instead of regular (`40×20pt`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.control_size = if compact {
            super::ControlSize::Small
        } else {
            super::ControlSize::Regular
        };
        self
    }

    /// Applies one of Apple macOS 27's 5 standard [`super::ControlSize`] tiers.
    pub fn control_size(mut self, size: super::ControlSize) -> Self {
        self.control_size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows Apple 27 Accessibility On/Off track labels (`I` / `○`).
    /// Defaults to following `ThemeTokens::increased_contrast`.
    pub fn accessibility_labels(mut self, show: bool) -> Self {
        self.accessibility_labels = Some(show);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let inset = grid.snap(px(2.0));
        // Wide enough for full unclamped 40° G⁴ capsule shoulders (`min W ≈ 1.635 * H`), paired with a true circular white knob.
        let (raw_w, raw_h) = self.control_size.switch_px();
        let track_h = grid.snap_even(raw_h);
        let track_w = grid.snap(raw_w);
        let thumb_d = px((f32::from(track_h) - 2.0 * f32::from(inset)).max(6.0));

        let track_radius = RadiusScale::capsule(track_h);
        let thumb_w = thumb_d;
        let thumb_h = thumb_d;
        let thumb_radius = px(f32::from(thumb_d) * 0.5);
        // Unified unclamped 40° G⁴ continuous capsule track + true circular white knob.
        let track_spec = tokens.capsule_corner(track_h);
        let thumb_spec = ContinuousCornerSpec::circle(thumb_d);

        let track_bg = if self.checked {
            tokens.glass.switch_on_bg
        } else {
            tokens.glass.switch_off_bg
        };

        let travel = (f32::from(track_w) - 2.0 * f32::from(inset) - f32::from(thumb_w)).max(0.0);
        let checked = self.checked;
        // Track state transitions across renders so initial mount lands directly at its resting
        // position without sliding backward/forward from the opposite side.
        let transition_state = window.use_keyed_state(
            ElementId::Name(format!("{}-checked-state", self.id).into()),
            cx,
            |_, _| (checked, 0u64),
        );
        let transition_gen = transition_state.update(cx, |slot, _| {
            if slot.0 != checked {
                slot.0 = checked;
                slot.1 = slot.1.wrapping_add(1);
            }
            slot.1
        });
        let anim_id = ElementId::Name(
            format!("{}-glide-{}", self.id, transition_gen).into(),
        );
        let knob = div()
            .relative()
            .w(thumb_w)
            .h(thumb_h)
            .flex_shrink_0()
            .rounded(thumb_radius)
            .shadow(tokens.glass.thumb_shadow.clone())
            .when(!self.disabled, |el| el.hover(|s| s))
            .child(interactive_glass_layer(
                thumb_spec,
                tokens.glass.thumb_bg,
                tokens.glass.thumb_bg,
                tokens.glass.thumb_bg,
                tokens.glass.thumb_bg,
                tokens.glass.platter_bottom_shade,
                tokens.glass.thumb_outer_rim,
                tokens.glass.thumb_specular_rim,
                tokens.glass.platter_specular_fade,
                hairline,
                self.disabled,
            ));

        let sliding_knob = if tokens.motion.reduced || transition_gen == 0 {
            knob.ml(px(if checked { travel } else { 0.0 }))
                .into_any_element()
        } else {
            knob.with_animation(
                anim_id,
                Animation::new(tokens.motion.standard).with_easing(MotionCurve::eval_ease_out),
                move |el, delta| {
                    let x = if checked {
                        travel * delta
                    } else {
                        travel * (1.0 - delta)
                    };
                    el.ml(px(x))
                },
            )
            .into_any_element()
        };

        let show_ax_labels = self
            .accessibility_labels
            .unwrap_or(tokens.increased_contrast);
        let ax_on_color = if tokens.mode.is_dark() && tokens.activity.is_active() {
            gpui::Hsla::from(rgba(0x52E073FF))
        } else {
            tokens.text.on_accent
        };
        // Apple 27 `Miscellaneous/Toggle/AX Label - Off`: dark graphite on Light OFF track,
        // soft light gray on Dark OFF track so the `○` glyph maintains crisp legibility.
        let ax_off_color = if tokens.mode.is_dark() {
            gpui::Hsla::from(rgba(0xE0E0E5CC))
        } else {
            gpui::Hsla::from(rgba(0x3C3C43A8))
        };

        let focus_tokens = tokens.clone();
        let mut sw = gpui_base::Switch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .rounded(track_radius)
            .when_some(self.label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(
                div()
                    .relative()
                    .w(track_w)
                    .h(track_h)
                    .p(inset)
                    .rounded(track_radius)
                    .when(self.disabled, |s| s.opacity(0.45))
                    .flex()
                    .items_center()
                    .justify_start()
                    .child(continuous_layer(
                        track_spec,
                        Some(track_bg),
                        Some((
                            if checked && tokens.mode.is_dark() && tokens.activity.is_active() {
                                gpui::Hsla::from(rgba(0x30D158FF)).opacity(0.36)
                            } else {
                                tokens.border.subtle
                            },
                            hairline,
                        )),
                        None,
                    ))
                    .when(show_ax_labels, |track| {
                        track.child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), window, _| {
                                    let ox = f32::from(bounds.origin.x);
                                    let oy = f32::from(bounds.origin.y);
                                    let w = f32::from(bounds.size.width);
                                    let h = f32::from(bounds.size.height);
                                    let cy = oy + h * 0.5;
                                    if checked {
                                        // Leading `I` bar on left half of ON track
                                        let cx_i = ox + w * 0.27;
                                        let half_h = h * 0.22;
                                        let mut pb = PathBuilder::stroke(px(1.2));
                                        pb.move_to(point(px(cx_i), px(cy - half_h)));
                                        pb.line_to(point(px(cx_i), px(cy + half_h)));
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, ax_on_color);
                                        }
                                    } else {
                                        // Trailing `○` ring on right half of OFF track
                                        let cx_o = ox + w * 0.73;
                                        let r = h * 0.20;
                                        let mut pb = PathBuilder::stroke(px(1.1));
                                        let steps = 16;
                                        for i in 0..=steps {
                                            let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                                            let pt = point(px(cx_o + r * a.cos()), px(cy + r * a.sin()));
                                            if i == 0 {
                                                pb.move_to(pt);
                                            } else {
                                                pb.line_to(pt);
                                            }
                                        }
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, ax_off_color);
                                        }
                                    }
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                    })
                    .child(sliding_knob),
            )
            .when_some(self.label, |this, label| {
                this.child(
                    div()
                        .text_size(tokens.typography.body)
                        .text_color(if self.disabled {
                            tokens.text.disabled
                        } else {
                            tokens.text.primary
                        })
                        .child(label),
                )
            });

        if let Some(handler) = self.on_change {
            sw = sw.on_change(move |checked, event, window, cx| {
                handler(checked, event, window, cx);
            });
        }

        sw
    }
}
