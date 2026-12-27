//! Apple macOS 27 `Checkbox` built atop `gpui_base::Checkbox`.
//!
//! Supports `Unchecked`, `Checked` (crisp GPU vector `✓`), and `Indeterminate` (crisp `−`),
//! rendered as a `14×14pt` `3.5pt` G⁴ squircle with clean active/inactive contrast.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, liquid_glass_layer};

pub use gpui_base::CheckboxState;

type ChangeHandler = Rc<dyn Fn(CheckboxState, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    state: CheckboxState,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, state: CheckboxState) -> Self {
        Self {
            id: id.into(),
            state,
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
        let spec = tokens.corner(tokens.radius.checkbox);
        let is_filled = !matches!(self.state, CheckboxState::Unchecked);
        let is_active = tokens.activity.is_active();
        let glyph_color = if is_active {
            tokens.text.on_accent
        } else {
            tokens.text.secondary
        };
        let state = self.state;
        let focus_tokens = tokens.clone();

        let box_el = div()
            .relative()
            .w(px(14.0))
            .h(px(14.0))
            .flex_shrink_0()
            .rounded(tokens.radius.checkbox)
            .child(if is_filled {
                liquid_glass_layer(
                    spec,
                    tokens.control.accent,
                    tokens.text.on_accent.opacity(0.24),
                    tokens.glass.platter_outer_rim,
                    tokens.text.on_accent.opacity(0.45),
                    tokens.text.on_accent.opacity(0.08),
                    hairline,
                )
            } else {
                continuous_layer(
                    spec,
                    Some(tokens.control.input_bg),
                    Some((tokens.control.input_border, hairline)),
                    None,
                )
            })
            .when(is_filled, |this| {
                this.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let x = f32::from(bounds.left());
                            let y = f32::from(bounds.top());
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);

                            let mut p = PathBuilder::stroke(px(1.75));
                            match state {
                                CheckboxState::Checked => {
                                    p.move_to(point(px(x + w * 0.22), px(y + h * 0.53)));
                                    p.line_to(point(px(x + w * 0.42), px(y + h * 0.73)));
                                    p.line_to(point(px(x + w * 0.78), px(y + h * 0.28)));
                                }
                                CheckboxState::Indeterminate => {
                                    p.move_to(point(px(x + w * 0.24), px(y + h * 0.50)));
                                    p.line_to(point(px(x + w * 0.76), px(y + h * 0.50)));
                                }
                                CheckboxState::Unchecked => {}
                            }
                            if let Ok(path) = p.build() {
                                window.paint_path(path, glyph_color);
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            });

        let mut cb = gpui_base::Checkbox::new(self.id)
            .state(self.state)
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
