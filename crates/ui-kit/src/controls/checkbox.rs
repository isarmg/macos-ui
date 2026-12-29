//! Apple macOS 27 `Checkbox` built atop `gpui_base::Checkbox`.
//!
//! Supports `Unchecked`, `Checked` (crisp GPU vector `✓`), and `Indeterminate` (rounded-capsule
//! `−`), rendered as a G⁴ squircle (`14×14pt` default, `16×16pt` `.regular()` macOS 27 desktop).

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::controls::icon::paint_rounded_checkmark;
use crate::focus::apply_focus_ring;
use crate::surface::continuous_layer;

pub use gpui_base::CheckboxState;

type ChangeHandler = Rc<dyn Fn(CheckboxState, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    state: CheckboxState,
    size: Pixels,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, state: CheckboxState) -> Self {
        Self {
            id: id.into(),
            state,
            size: px(14.0),
            label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Official macOS 27 Regular desktop checkbox size (`16×16pt`).
    pub fn regular(mut self) -> Self {
        self.size = px(16.0);
        self
    }

    /// Custom checkbox side length (`12`, `14`, `16`, `18`, or `20pt` in Apple macOS 27).
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Applies one of Apple macOS 27's 5 standard [`super::ControlSize`] tiers.
    pub fn control_size(mut self, size: super::ControlSize) -> Self {
        self.size = size.checkbox_px();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(CheckboxState, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_filled = !matches!(self.state, CheckboxState::Unchecked);
        let is_dark = tokens.mode.is_dark();
        let glyph_color = if is_dark {
            tokens.control.accent_tinted_text
        } else {
            tokens.text.on_accent
        };
        let state = self.state;
        let focus_tokens = tokens.clone();

        let box_size = grid.snap_even(self.size);
        // Official Apple macOS 27 `Toggles - Checkboxes` corner radii (`Apple macOS 27 UI Kit.sketch`):
        // 12pt -> 3.5pt, 14pt -> 4.5pt, 16pt -> 5.5pt, 18pt -> 6.5pt, 20pt -> 7.5pt (`(S - 5) / 2`).
        let box_radius = px(((f32::from(box_size) - 5.0) * 0.5).max(2.5));
        let spec = tokens.corner(box_radius);
        let box_el = div()
            .relative()
            .w(box_size)
            .h(box_size)
            .flex_shrink_0()
            .rounded(box_radius)
            .when(self.disabled, |s| s.opacity(0.45))
            .child(if is_filled {
                let (fill, rim) = if is_dark {
                    (tokens.control.accent_tinted_bg, tokens.control.accent_tinted_rim)
                } else {
                    (tokens.control.accent, tokens.control.accent_active.opacity(0.20))
                };
                continuous_layer(
                    spec,
                    Some(fill),
                    Some((rim, hairline)),
                    None,
                )
            } else {
                continuous_layer(
                    spec,
                    Some(tokens.control.input_bg),
                    Some((tokens.control.input_border, hairline)),
                    None,
                )
            })
            .when(matches!(state, CheckboxState::Checked), |this| {
                this.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let x = f32::from(bounds.left());
                            let y = f32::from(bounds.top());
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);

                            paint_rounded_checkmark(
                                window,
                                (x + w * 0.25, y + h * 0.53),
                                (x + w * 0.43, y + h * 0.71),
                                (x + w * 0.76, y + h * 0.30),
                                (w * 0.135).clamp(1.65, 2.5),
                                glyph_color,
                            );
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .when(matches!(state, CheckboxState::Indeterminate), |this| {
                // Official macOS 27 rounded-capsule Indeterminate dash (`R = 5`)
                let dash_w = grid.snap(px(f32::from(box_size) * 0.54));
                let dash_h = grid.snap(px((f32::from(box_size) * 0.135).clamp(1.75, 2.4)));
                this.flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .relative()
                            .w(dash_w)
                            .h(dash_h)
                            .rounded(dash_h * 0.5)
                            .bg(glyph_color),
                    )
            });

        let mut cb = gpui_base::Checkbox::new(self.id)
            .state(self.state)
            .disabled(self.disabled)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .rounded(box_radius)
            .when_some(self.label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(box_el)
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
            cb = cb.on_change(move |next, event, window, cx| handler(next, event, window, cx));
        }

        cb
    }
}
