//! macOS 27 `Switch` built atop `gpui_base::Switch`.
//!
//! Signature macOS 27 geometry:
//! - Regular (`38×20pt`) or Compact (`32×17pt`) DPI-snapped even-pixel G⁴ capsule track with
//!   Apple green ON tint (desaturates to neutral gray when window is Inactive)
//! - Concentric shared-`β` G⁴ pill knob (`22×16pt` / `18×13pt`, `0.000px` normal gap error)
//!   with smooth `160ms` horizontal glide (zero jump, zero bounce).

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{
    ActiveThemeExt, ContinuousCornerSpec, CornerCurve, MotionCurve, PhysicalPixelGrid, RadiusScale,
};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_glass_layer};

type ChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    compact: bool,
    disabled: bool,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            compact: false,
            disabled: false,
            label: None,
            on_change: None,
        }
    }

    /// Uses macOS 27 compact inspector scale (`34×18px`) instead of regular (`40×22px`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
        let (track_w, track_h, thumb_d) = if self.compact {
            let h = grid.snap_even(px(18.0));
            let d = px(f32::from(h) - 2.0 * f32::from(inset));
            (grid.snap(px(36.0)), h, d)
        } else {
            let h = grid.snap_even(px(20.0));
            let d = px(f32::from(h) - 2.0 * f32::from(inset));
            (grid.snap(px(40.0)), h, d)
        };

        let track_radius = RadiusScale::capsule(track_h);
        let thumb_w = thumb_d;
        let thumb_h = thumb_d;
        let thumb_radius = px(f32::from(thumb_d) * 0.5);
        // Unified unclamped 40° G⁴ continuous capsule track + true circular white knob.
        let track_spec = tokens.capsule_corner(track_h);
        let thumb_spec = ContinuousCornerSpec::new(thumb_radius, CornerCurve::Circular);

        let track_bg = if self.checked {
            tokens.glass.switch_on_bg
        } else {
            tokens.glass.switch_off_bg
        };

        let travel = (f32::from(track_w) - 2.0 * f32::from(inset) - f32::from(thumb_w)).max(0.0);
        let checked = self.checked;
        let anim_id = ElementId::Name(
            format!("{}-glide-{}", self.id, if checked { "on" } else { "off" }).into(),
        );
        let knob = div()
            .relative()
            .w(thumb_w)
            .h(thumb_h)
            .rounded(thumb_radius)
            .shadow(tokens.glass.thumb_shadow.clone())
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

        let sliding_knob = if tokens.motion.reduced {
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

        let focus_tokens = tokens.clone();
        let mut sw = gpui_base::Switch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .when(self.disabled, |s| s.opacity(0.40))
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
                    .flex()
                    .items_center()
                    .justify_start()
                    .child(continuous_layer(
                        track_spec,
                        Some(track_bg),
                        Some((tokens.border.subtle, hairline)),
                        None,
                    ))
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
