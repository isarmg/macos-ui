//! Apple macOS 27 `Radio` button built atop `gpui_base::Radio`.
//!
//! Renders the `14×14px` dimensional Liquid Glass Accent orb with a subtly lifted `5px` white
//! inner dot (automatically desaturating to neutral gray when the window is Inactive).

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid, RadiusScale};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, liquid_glass_layer};

type ChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Radio {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            disabled: false,
            on_change: None,
        }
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
        let circle_spec = tokens.corner(RadiusScale::capsule(px(14.0)));
        let is_active = tokens.activity.is_active();
        let dot_color = if is_active {
            tokens.text.on_accent
        } else {
            tokens.text.secondary
        };

        let circle = div()
            .relative()
            .w(px(14.0))
            .h(px(14.0))
            .flex_shrink_0()
            .rounded(px(999.0))
            .flex()
            .items_center()
            .justify_center()
            .child(if self.checked {
                liquid_glass_layer(
                    circle_spec,
                    tokens.control.accent,
                    tokens.text.on_accent.opacity(0.28),
                    tokens.glass.platter_outer_rim,
                    tokens.text.on_accent.opacity(0.50),
                    tokens.text.on_accent.opacity(0.10),
                    hairline,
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
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded(px(999.0))
                        .bg(dot_color),
                )
            });

        let mut radio = gpui_base::Radio::new(self.id)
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
