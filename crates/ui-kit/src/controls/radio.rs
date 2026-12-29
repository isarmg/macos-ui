//! Apple macOS 27 `Radio` button built atop `gpui_base::Radio`.
//!
//! Renders the `14×14px` dimensional Liquid Glass Accent orb with a subtly lifted `5px` white
//! inner dot (automatically desaturating to neutral gray when the window is Inactive).

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::continuous_layer;

type ChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    checked: bool,
    size: gpui::Pixels,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Radio {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            size: px(14.0),
            label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Applies one of Apple macOS 27's 5 standard [`super::ControlSize`] tiers.
    pub fn control_size(mut self, size: super::ControlSize) -> Self {
        self.size = size.radio_px();
        self
    }

    pub fn size(mut self, size: gpui::Pixels) -> Self {
        self.size = size;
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
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let focus_tokens = tokens.clone();
        let orb_size = grid.snap_even(self.size);
        let dot_size = grid.snap_even(px((f32::from(orb_size) * 0.42).max(4.0)));
        let circle_spec = ui_theme::ContinuousCornerSpec::circle(orb_size);
        let is_dark = tokens.mode.is_dark();
        let dot_color = if is_dark {
            tokens.control.accent_tinted_text
        } else {
            tokens.text.on_accent
        };

        let circle = div()
            .relative()
            .w(orb_size)
            .h(orb_size)
            .flex_shrink_0()
            .rounded(orb_size * 0.5)
            .when(self.disabled, |s| s.opacity(0.45))
            .flex()
            .items_center()
            .justify_center()
            .child(if self.checked {
                let (fill, rim) = if is_dark {
                    (tokens.control.accent_tinted_bg, tokens.control.accent_tinted_rim)
                } else {
                    (tokens.control.accent, tokens.control.accent_active.opacity(0.20))
                };
                continuous_layer(
                    circle_spec,
                    Some(fill),
                    Some((rim, hairline)),
                    None,
                )
            } else {
                continuous_layer(
                    circle_spec,
                    Some(tokens.control.input_bg),
                    Some((tokens.control.input_border, hairline)),
                    None,
                )
            })
            .when(self.checked, |s| {
                s.child(
                    div()
                        .relative()
                        .w(dot_size)
                        .h(dot_size)
                        .child(continuous_layer(
                            ui_theme::ContinuousCornerSpec::circle(dot_size),
                            Some(dot_color),
                            None,
                            None,
                        )),
                )
            });

        let mut radio = gpui_base::Radio::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .rounded(orb_size * 0.5)
            .when_some(self.label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(circle)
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
            radio = radio.on_change(move |checked, event, window, cx| {
                handler(checked, event, window, cx);
            });
        }

        radio
    }
}
