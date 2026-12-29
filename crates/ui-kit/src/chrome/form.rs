//! Apple macOS 27 System Settings grouped `FormSection`, `FormRow` (with inline disclosure
//! expansion), and `FormAvatar` (`Forms` page).
//!
//! Renders grouped preference rows inside an `l1_card` Hardware G⁴ surface with automatic
//! 1 physical-pixel hairline dividers between rows, optional section header and explanatory
//! footer text, leading circular avatar / service icon badges, and responsive trailing controls.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::controls::{DisclosureTriangle, Icon, IconName, IconWeight, Separator};
use crate::surface::{continuous_layer, l1_card};

type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Leading badge for macOS System Settings [`FormRow`] (`Forms/Rows - Leading/...`):
/// either a circular user avatar (`circle`) or rounded Hardware G⁴ service icon (`service`).
#[derive(IntoElement)]
pub struct FormAvatar {
    size: Pixels,
    circular: bool,
    tint: Option<Hsla>,
    icon: Option<IconName>,
    initials: Option<SharedString>,
}

impl FormAvatar {
    /// Circular user / account avatar (`32pt` default).
    pub fn circle(initials: impl Into<SharedString>) -> Self {
        Self {
            size: px(32.0),
            circular: true,
            tint: None,
            icon: None,
            initials: Some(initials.into()),
        }
    }

    /// Rounded Hardware G⁴ service icon badge (`24pt` default, e.g. System Settings rows).
    pub fn service(icon: IconName) -> Self {
        Self {
            size: px(24.0),
            circular: false,
            tint: None,
            icon: Some(icon),
            initials: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn tint(mut self, color: Hsla) -> Self {
        self.tint = Some(color);
        self
    }
}

impl RenderOnce for FormAvatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let side = grid.snap_even(self.size);
        let (bg, rim, fg) = if tokens.mode.is_dark() {
            match self.tint {
                Some(tint) => (
                    tint.opacity(0.22),
                    tint.opacity(0.30),
                    Hsla {
                        l: (tint.l + 0.16).min(0.76),
                        s: tint.s.min(0.95),
                        a: 1.0,
                        ..tint
                    },
                ),
                None => (
                    tokens.control.accent_tinted_bg,
                    tokens.control.accent_tinted_rim,
                    tokens.control.accent_tinted_text,
                ),
            }
        } else {
            (
                self.tint.unwrap_or(tokens.control.accent),
                tokens.border.subtle,
                tokens.text.on_accent,
            )
        };
        let spec = if self.circular {
            ContinuousCornerSpec::circle(side)
        } else {
            tokens.corner(px(f32::from(side) * 0.24))
        };

        div()
            .relative()
            .w(side)
            .h(side)
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(continuous_layer(
                spec,
                Some(bg),
                Some((rim, grid.hairline())),
                None,
            ))
            .when_some(self.icon, |el, name| {
                el.child(
                    Icon::new(name)
                        .size(px((f32::from(side) * 0.54).max(11.0)))
                        .weight(IconWeight::Medium)
                        .color(fg),
                )
            })
            .when_some(self.initials, |el, text| {
                el.child(
                    div()
                        .relative()
                        .text_size(px((f32::from(side) * 0.40).max(10.0)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(text),
                )
            })
    }
}

/// A single macOS System Settings form row (`title` + optional `subtitle`, leading badge or
/// disclosure toggle, trailing control, and optional stacked/collapsible body).
#[derive(IntoElement)]
pub struct FormRow {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    stacked_body: Option<AnyElement>,
    disclosure: Option<(ElementId, bool, ToggleHandler)>,
}

impl FormRow {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            stacked_body: None,
            disclosure: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn trailing(mut self, control: impl IntoElement) -> Self {
        self.trailing = Some(control.into_any_element());
        self
    }

    /// Optional full-width body underneath the header row (e.g. a slider, thumbnail strip, or
    /// collapsible sub-form when paired with [`Self::expandable`]).
    pub fn body(mut self, content: impl IntoElement) -> Self {
        self.stacked_body = Some(content.into_any_element());
        self
    }

    /// Turns this row into an Apple macOS 27 collapsible Disclosure FormRow (`Forms/Rows - Leading/Disclosure`):
    /// renders a leading disclosure triangle and only displays `.body(...)` when `expanded == true`.
    pub fn expandable(
        mut self,
        id: impl Into<ElementId>,
        expanded: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.disclosure = Some((id.into(), expanded, Rc::new(on_toggle)));
        self
    }
}

impl RenderOnce for FormRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let show_body = match &self.disclosure {
            Some((_, expanded, _)) => *expanded,
            None => true,
        };

        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .when_some(self.disclosure, |row, (id, expanded, handler)| {
                                row.child(
                                    DisclosureTriangle::new(id, expanded).on_toggle(
                                        move |next, _, w, cx| handler(next, w, cx),
                                    ),
                                )
                            })
                            .when_some(self.leading, |row, leading| {
                                row.child(div().flex_shrink_0().child(leading))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_size(tokens.typography.body)
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(tokens.text.primary)
                                            .child(self.title),
                                    )
                                    .when_some(self.subtitle, |col, sub| {
                                        col.child(
                                            div()
                                                .text_size(tokens.typography.caption)
                                                .text_color(tokens.text.secondary)
                                                .child(sub),
                                        )
                                    }),
                            ),
                    )
                    .when_some(self.trailing, |row, control| {
                        row.child(div().flex_shrink_0().child(control))
                    }),
            )
            .when(show_body, |col| {
                col.when_some(self.stacked_body, |col, body| col.child(body))
            })
    }
}

/// Grouped macOS System Settings section container with automatic hairline dividers between rows.
#[derive(IntoElement)]
pub struct FormSection {
    title: Option<SharedString>,
    footer: Option<SharedString>,
    rows: Vec<AnyElement>,
}

impl Default for FormSection {
    fn default() -> Self {
        Self::new()
    }
}

impl FormSection {
    pub fn new() -> Self {
        Self {
            title: None,
            footer: None,
            rows: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.rows.push(row.into_any_element());
        self
    }
}

impl ParentElement for FormSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for FormSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);

        let mut card_body = div()
            .relative()
            .w_full()
            .px(px(14.0))
            .py(px(11.0))
            .flex()
            .flex_col()
            .gap(px(10.0));

        let total = self.rows.len();
        for (idx, row) in self.rows.into_iter().enumerate() {
            card_body = card_body.child(row);
            if idx + 1 < total {
                card_body = card_body.child(Separator::horizontal());
            }
        }

        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .when_some(self.title, |col, title| {
                col.child(
                    div()
                        .px(px(4.0))
                        .text_size(tokens.typography.body_sm)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens.text.secondary)
                        .child(title),
                )
            })
            .child(l1_card(&tokens, grid).w_full().child(card_body))
            .when_some(self.footer, |col, footer| {
                col.child(
                    div()
                        .px(px(4.0))
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.tertiary)
                        .child(footer),
                )
            })
    }
}

/// Declarative multi-field form validation accumulator producing per-field error messages
/// directly compatible with `TextField::maybe_error(...)`.
#[derive(Debug, Clone, Default)]
pub struct FormValidator {
    errors: Vec<(SharedString, SharedString)>,
}

impl FormValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn required(
        mut self,
        field: impl Into<SharedString>,
        value: &str,
        message: impl Into<SharedString>,
    ) -> Self {
        if value.trim().is_empty() {
            self.push_first(field.into(), message.into());
        }
        self
    }

    pub fn min_len(
        mut self,
        field: impl Into<SharedString>,
        value: &str,
        min: usize,
        message: impl Into<SharedString>,
    ) -> Self {
        if value.trim().chars().count() < min {
            self.push_first(field.into(), message.into());
        }
        self
    }

    pub fn number_range(
        mut self,
        field: impl Into<SharedString>,
        value: f64,
        min: f64,
        max: f64,
        message: impl Into<SharedString>,
    ) -> Self {
        if !value.is_finite() || value < min || value > max {
            self.push_first(field.into(), message.into());
        }
        self
    }

    pub fn custom(
        mut self,
        field: impl Into<SharedString>,
        valid: bool,
        message: impl Into<SharedString>,
    ) -> Self {
        if !valid {
            self.push_first(field.into(), message.into());
        }
        self
    }

    fn push_first(&mut self, field: SharedString, message: SharedString) {
        if !self.errors.iter().any(|(f, _)| *f == field) {
            self.errors.push((field, message));
        }
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn error_for(&self, field: &str) -> Option<SharedString> {
        self.errors
            .iter()
            .find(|(f, _)| f.as_ref() == field)
            .map(|(_, msg)| msg.clone())
    }

    pub fn first_error(&self) -> Option<(&SharedString, &SharedString)> {
        self.errors.first().map(|(f, m)| (f, m))
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
    }
}

#[cfg(test)]
mod tests {
    use super::FormValidator;

    #[test]
    fn form_validator_accumulates_first_error_per_field() {
        let res = FormValidator::new()
            .required("name", "  ", "名称不能为空")
            .min_len("name", "", 3, "至少 3 个字符")
            .number_range("budget", 150.0, 0.0, 100.0, "超出预算上限")
            .custom("email", true, "无效邮箱");

        assert!(!res.is_valid());
        assert_eq!(res.error_count(), 2);
        assert_eq!(res.error_for("name").as_deref(), Some("名称不能为空"));
        assert_eq!(res.error_for("budget").as_deref(), Some("超出预算上限"));
        assert_eq!(res.error_for("email"), None);
    }
}
