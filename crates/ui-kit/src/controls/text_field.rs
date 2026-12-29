//! Apple HIG macOS 27 `TextField` & `SearchField` wrapping `gpui_base::Input` + `InputBase`
//! with true Apple G⁴ continuous corners, GPU vector magnifying glass & clear cross,
//! physical-pixel hairline border, and Accent keyboard focus ring.

use gpui::{
    App, ElementId, Entity, Focusable, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_base::{Input, InputBase, Textarea, input::InputState};
pub use gpui_base::input::TextareaState;
use ui_theme::{
    ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid,
    RadiusScale,
};

use crate::controls::{Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer};

#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    state: Entity<InputState>,
    height: ControlHeight,
    leading_icon: Option<SharedString>,
    search_icon: bool,
    capsule: bool,
    clearable: bool,
    disabled: bool,
    error: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    clear_accessibility_label: Option<SharedString>,
}

impl TextField {
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            height,
            leading_icon: None,
            search_icon: false,
            capsule: false,
            clearable: false,
            disabled: false,
            error: None,
            accessibility_label: None,
            clear_accessibility_label: None,
        }
    }

    /// Configures macOS 27 `NSSearchField` styling: full capsule + crisp GPU vector magnifying glass + clear button.
    pub fn search(mut self) -> Self {
        self.search_icon = true;
        self.capsule = true;
        self.clearable = true;
        self
    }

    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
        self
    }

    pub fn leading_icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.leading_icon = Some(glyph.into());
        self
    }

    /// Renders as a full macOS capsule (`radius = height / 2`) or rounded rectangular field (`8px` G⁴).
    pub fn capsule(mut self, capsule: bool) -> Self {
        self.capsule = capsule;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Localized label for the clear affordance (its icon has no visible text).
    pub fn clear_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_accessibility_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Displays an Apple macOS destructive validation border & inline error caption underneath.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn maybe_error(mut self, message: Option<SharedString>) -> Self {
        self.error = message;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let (radius, corner_spec) = if self.capsule {
            (RadiusScale::capsule(height), tokens.capsule_corner(height))
        } else {
            let r = self.height.radius(&tokens.radius);
            (r, tokens.corner(r))
        };
        let (pad_left, pad_right) = if self.capsule {
            let pl = if self.search_icon || self.leading_icon.is_some() {
                grid.snap(height * 0.30)
            } else {
                metrics.padding
            };
            let pr = if self.clearable {
                grid.snap(height * 0.22)
            } else {
                metrics.padding
            };
            (pl, pr)
        } else {
            let p = grid.snap(px(8.0));
            (p, p)
        };

        let is_focused = super::sync_input_focus(&self.state, self.disabled, window, cx);
        let has_value = !self.state.read(cx).value().is_empty();
        let clear_state = self.state.clone();
        let clear_focus = self.state.read(cx).focus_handle(cx);
        let clear_slot = metrics.icon_size;

        let has_error = self.error.is_some();
        let border_color = if has_error {
            tokens.control.destructive
        } else if is_focused {
            tokens.control.input_border_focus
        } else {
            tokens.control.input_border
        };

        let fill_color = if self.disabled {
            tokens.control.input_bg_disabled
        } else if tokens.mode.is_dark() && is_focused {
            gpui::Hsla::from(gpui::rgba(0xFFFFFF18))
        } else {
            tokens.control.input_bg
        };

        let icon_color = if self.disabled {
            tokens.text.disabled
        } else {
            tokens.text.secondary
        };

        let mut frame = InputBase::new(self.id.clone())
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .h(height)
            .pl(pad_left)
            .pr(pad_right)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .gap(metrics.gap)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(if self.disabled {
                tokens.text.disabled
            } else {
                tokens.text.primary
            });

        if let Some(label) = self.accessibility_label {
            frame = frame.accessibility_label(label);
        }

        let effective_fill =
            if self.capsule && !self.disabled && !is_focused && !tokens.mode.is_dark() {
                gpui::Hsla {
                    a: if tokens.reduce_transparency { 1.0 } else { 0.88 },
                    ..fill_color
                }
            } else {
                fill_color
            };

        let field = frame
            .child(continuous_layer(
                corner_spec,
                Some(effective_fill),
                Some((border_color, hairline)),
                None,
            ))
            // Crisp GPU vector magnifying glass (macOS NSSearchField)
            .when(self.search_icon, |this| {
                this.child(Icon::new(IconName::Search).size(metrics.icon_size).color(icon_color))
            })
            .when_some(self.leading_icon, |this, glyph| {
                this.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .text_size(metrics.text_size)
                        .text_color(icon_color)
                        .child(glyph),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.state))
                    .when(self.disabled, |el| el.child(div().absolute().inset_0().occlude())),
            )
            // Reserve the clear affordance at a constant width, preventing
            // caret/selection reflow when the first character appears.
            .when(self.clearable, |this| {
                let clear_bg = tokens.control.track_well;
                let hover_bg = tokens.control.fill_ghost_active;
                let clear_id = ElementId::Name(format!("{}-clear", self.id).into());
                let x_color = tokens.text.secondary;
                this.child(div().relative().w(clear_slot).h(clear_slot).flex_shrink_0()
                    .flex().items_center().justify_center()
                    .when(has_value && !self.disabled, |slot| slot.child(
                    gpui_base::Button::new(clear_id)
                        .focusable(false)
                        .accessibility_label(
                            self.clear_accessibility_label
                                .unwrap_or_else(|| SharedString::from(tokens.locale.clear_text)),
                        )
                        .relative()
                        .w(clear_slot)
                        .h(clear_slot)
                        .rounded(clear_slot * 0.5)
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s)
                        .child(interactive_continuous_layer(
                            ContinuousCornerSpec::circle(clear_slot),
                            clear_bg,
                            hover_bg,
                            false,
                            None,
                            None,
                        ))
                        .on_click(move |_, window, cx| {
                            clear_state.update(cx, |state, cx| {
                                state.set_value("", window, cx);
                            });
                            window.focus(&clear_focus, cx);
                        })
                        .child(
                            div().relative().child(
                                Icon::new(IconName::Close)
                                    .size(metrics.icon_size * 0.65)
                                    .color(x_color),
                            ),
                        ),
                    )),
                )
            });

        if let Some(err_msg) = self.error {
            let err_color = tokens.destructive_ink();
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(field)
                .child(
                    div()
                        .px(px(4.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(Icon::new(IconName::Warning).size(px(12.0)).color(err_color))
                        .child(
                            div()
                                .text_size(tokens.typography.caption)
                                .text_color(err_color)
                                .child(err_msg),
                        ),
                )
                .into_any_element()
        } else {
            field.into_any_element()
        }
    }
}

/// Apple macOS 27 `SecureField` (`NSSecureTextField`) with built-in reveal toggle (`Eye`/`EyeSlash`),
/// optional leading lock glyph, Hardware G⁴ corners, and inline validation error support.
#[derive(IntoElement)]
pub struct SecureField {
    id: ElementId,
    state: Entity<InputState>,
    height: ControlHeight,
    show_lock: bool,
    disabled: bool,
    error: Option<SharedString>,
    accessibility_label: Option<SharedString>,
}

impl SecureField {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            height,
            show_lock: true,
            disabled: false,
            error: None,
            accessibility_label: None,
        }
    }

    pub fn show_lock(mut self, show: bool) -> Self {
        self.show_lock = show;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn maybe_error(mut self, message: Option<SharedString>) -> Self {
        self.error = message;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl RenderOnce for SecureField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let corner_spec = tokens.corner(radius);
        let pad = grid.snap(px(8.0));

        let revealed_state = window.use_keyed_state(
            ElementId::Name(format!("{}-revealed", self.id).into()),
            cx,
            |_, _| false,
        );
        let revealed = *revealed_state.read(cx);
        let should_mask = !revealed;
        // Synchronize gpui-base InputState masking deterministically every frame.
        self.state.update(cx, |input, cx| {
            input.set_masked(should_mask, window, cx);
        });

        let is_focused = super::sync_input_focus(&self.state, self.disabled, window, cx);
        let has_error = self.error.is_some();
        let border_color = if has_error {
            tokens.control.destructive
        } else if is_focused {
            tokens.control.input_border_focus
        } else {
            tokens.control.input_border
        };
        let fill_color = if self.disabled {
            tokens.control.input_bg_disabled
        } else if tokens.mode.is_dark() && is_focused {
            gpui::Hsla::from(gpui::rgba(0xFFFFFF18))
        } else {
            tokens.control.input_bg
        };
        let icon_color = if self.disabled {
            tokens.text.disabled
        } else {
            tokens.text.secondary
        };
        let hover_bg = tokens.control.fill_ghost_hover;
        let toggle_id = ElementId::Name(format!("{}-toggle-reveal", self.id).into());
        let state_for_toggle = self.state.clone();
        let rev_for_toggle = revealed_state.clone();

        let mut frame = InputBase::new(self.id.clone())
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .h(height)
            .px(pad)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .gap(metrics.gap)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(if self.disabled {
                tokens.text.disabled
            } else {
                tokens.text.primary
            });

        if let Some(label) = self.accessibility_label {
            frame = frame.accessibility_label(label);
        }

        let field = frame
            .child(continuous_layer(
                corner_spec,
                Some(fill_color),
                Some((border_color, hairline)),
                None,
            ))
            .when(self.show_lock, |this| {
                this.child(Icon::new(IconName::Lock).size(metrics.icon_size).color(icon_color))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.state))
                    .when(self.disabled, |el| el.child(div().absolute().inset_0().occlude())),
            )
            .child({
                let eye_d = grid.snap_even(metrics.icon_size + px(4.0));
                gpui_base::Button::new(toggle_id)
                    .focusable(false)
                    .disabled(self.disabled)
                    .accessibility_label(if revealed { "Hide password" } else { "Show password" })
                    .relative()
                    .w(eye_d)
                    .h(eye_d)
                    .flex_shrink_0()
                    .rounded(eye_d * 0.5)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s)
                    .child(interactive_continuous_layer(
                        ContinuousCornerSpec::circle(eye_d),
                        gpui::transparent_black(),
                        hover_bg,
                        self.disabled,
                        None,
                        None,
                    ))
                    .on_click(move |_, window, cx| {
                        let next_revealed = rev_for_toggle.update(cx, |r, cx| {
                            *r = !*r;
                            cx.notify();
                            *r
                        });
                        state_for_toggle.update(cx, |s, cx| {
                            s.set_masked(!next_revealed, window, cx);
                        });
                        window.refresh();
                    })
                    .child(
                        div().relative().child(
                            Icon::new(if revealed {
                                IconName::EyeSlash
                            } else {
                                IconName::Eye
                            })
                            .size(metrics.icon_size)
                            .color(tokens.text.secondary),
                        ),
                    )
            });

        if let Some(err_msg) = self.error {
            let err_color = tokens.destructive_ink();
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(field)
                .child(
                    div()
                        .px(px(4.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(Icon::new(IconName::Warning).size(px(12.0)).color(err_color))
                        .child(
                            div()
                                .text_size(tokens.typography.caption)
                                .text_color(err_color)
                                .child(err_msg),
                        ),
                )
                .into_any_element()
        } else {
            field.into_any_element()
        }
    }
}

/// Apple macOS 27 multi-line `TextArea` (`NSTextView`) wrapping `gpui_base::Textarea` + `TextareaState`
/// (construct `TextareaState` with `.rows(n)` or `.auto_grow(min, max)`).
#[derive(IntoElement)]
pub struct TextArea {
    id: ElementId,
    state: Entity<TextareaState>,
    min_height: gpui::Pixels,
    disabled: bool,
    error: Option<SharedString>,
    accessibility_label: Option<SharedString>,
}

impl TextArea {
    pub fn new(id: impl Into<ElementId>, state: &Entity<TextareaState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            min_height: px(84.0),
            disabled: false,
            error: None,
            accessibility_label: None,
        }
    }

    pub fn min_height(mut self, height: gpui::Pixels) -> Self {
        self.min_height = height;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn maybe_error(mut self, message: Option<SharedString>) -> Self {
        self.error = message;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.card;
        let corner_spec = tokens.corner(radius);
        let is_focused = super::sync_input_focus(&self.state, self.disabled, window, cx);
        let has_error = self.error.is_some();
        let border_color = if has_error {
            tokens.control.destructive
        } else if is_focused {
            tokens.control.input_border_focus
        } else {
            tokens.control.input_border
        };
        let fill_color = if self.disabled {
            tokens.control.input_bg_disabled
        } else if tokens.mode.is_dark() && is_focused {
            gpui::Hsla::from(gpui::rgba(0xFFFFFF18))
        } else {
            tokens.control.input_bg
        };

        let mut frame = InputBase::new(self.id)
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .min_h(grid.snap(self.min_height))
            .p(px(10.0))
            .rounded(radius)
            .text_size(tokens.typography.body)
            .line_height(px(19.0))
            .text_color(if self.disabled {
                tokens.text.disabled
            } else {
                tokens.text.primary
            });

        if let Some(label) = self.accessibility_label {
            frame = frame.accessibility_label(label);
        }

        let area = frame
            .child(continuous_layer(
                corner_spec,
                Some(fill_color),
                Some((border_color, hairline)),
                None,
            ))
            .child(
                div()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .child(Textarea::new(&self.state))
                    .when(self.disabled, |el| el.child(div().absolute().inset_0().occlude())),
            );

        if let Some(err_msg) = self.error {
            let err_color = tokens.destructive_ink();
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(area)
                .child(
                    div()
                        .px(px(4.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(Icon::new(IconName::Warning).size(px(12.0)).color(err_color))
                        .child(
                            div()
                                .text_size(tokens.typography.caption)
                                .text_color(err_color)
                                .child(err_msg),
                        ),
                )
                .into_any_element()
        } else {
            area.into_any_element()
        }
    }
}
