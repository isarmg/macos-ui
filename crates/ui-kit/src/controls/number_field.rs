//! Formatted numeric input (`NumberField`) with min/max clamping, precision formatting,
//! optional prefix/suffix units (`$`, `%`, `px`), inline step buttons, and Up/Down key stepping.

use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::{Input, input::InputState};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid};

use crate::controls::{Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer};

fn parse_field_number(
    raw: &str,
    prefix: Option<&str>,
    suffix: Option<&str>,
    min: f64,
    max: f64,
    precision: usize,
) -> Option<f64> {
    let mut s = raw.trim();
    if let Some(p) = prefix
        && !p.is_empty()
        && let Some(rest) = s.strip_prefix(p)
    {
        s = rest.trim_start();
    }
    if let Some(sf) = suffix
        && !sf.is_empty()
        && let Some(rest) = s.strip_suffix(sf)
    {
        s = rest.trim_end();
    }
    parse_number(s, min, max, precision)
}

/// Parses a user-typed numeric string (stripping currency symbols, `%`, spaces, and commas),
/// clamps into `[min, max]`, and rounds to `precision` decimals.
pub fn parse_number(raw: &str, min: f64, max: f64, precision: usize) -> Option<f64> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
        .collect();
    let parsed = cleaned.parse::<f64>().ok()?;
    if !parsed.is_finite() {
        return None;
    }
    Some(step_number(parsed, 0.0, min, max, precision))
}

/// Steps a numeric value by `delta`, clamps into normalized `[min, max]`, and snaps floating-point drift.
/// Never panics even if `min > max` or any argument is `NaN`/`Infinity`.
pub fn step_number(value: f64, delta: f64, min: f64, max: f64, precision: usize) -> f64 {
    let lo = if min.is_finite() { min } else { 0.0 };
    let hi = if max.is_finite() { max } else { lo };
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    let base = if value.is_finite() { value } else { lo };
    let step = if delta.is_finite() { delta } else { 0.0 };
    let clamped = (base + step).clamp(lo, hi);
    let factor = 10_f64.powi(precision.min(6) as i32);
    (clamped * factor).round() / factor
}

/// Formats a numeric value with fixed decimal precision and optional prefix/suffix.
pub fn format_number(
    value: f64,
    precision: usize,
    prefix: Option<&str>,
    suffix: Option<&str>,
) -> SharedString {
    let body = format!("{:.*}", precision.min(6), value);
    match (prefix, suffix) {
        (Some(p), Some(s)) => format!("{p}{body}{s}").into(),
        (Some(p), None) => format!("{p}{body}").into(),
        (None, Some(s)) => format!("{body}{s}").into(),
        (None, None) => body.into(),
    }
}

type NumberChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    prefix: Option<SharedString>,
    suffix: Option<SharedString>,
    height: ControlHeight,
    disabled: bool,
    input_state: Option<Entity<InputState>>,
    on_change: Option<NumberChangeHandler>,
}

impl NumberField {
    pub fn new(id: impl Into<ElementId>, value: f64, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            precision: 0,
            prefix: None,
            suffix: None,
            height,
            disabled: false,
            input_state: None,
            on_change: None,
        }
    }

    /// Enables direct keyboard text typing/pasting into the field; pressing `Enter` parses,
    /// clamps to `[min, max]`, formats back, and invokes `on_change`.
    pub fn editable(mut self, state: &Entity<InputState>) -> Self {
        self.input_state = Some(state.clone());
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        let lo = if min.is_finite() { min } else { 0.0 };
        let hi = if max.is_finite() { max } else { lo };
        if lo <= hi {
            self.min = lo;
            self.max = hi;
        } else {
            self.min = hi;
            self.max = lo;
        }
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = if step.is_finite() {
            step.abs().max(1e-6)
        } else {
            1.0
        };
        self
    }

    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision.min(6);
        self
    }

    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let btn_spec = tokens.corner(px((f32::from(radius) - 2.0).max(3.0)));
        let btn_sz = grid.snap_even(px((f32::from(height) - 6.0).max(14.0)));

        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-nf-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone()
            .tab_stop(!self.disabled && self.input_state.is_none());

        let val = if self.value.is_finite() {
            self.value
        } else {
            self.min
        };
        let formatted = format_number(
            val,
            self.precision,
            self.prefix.as_deref(),
            self.suffix.as_deref(),
        );

        let is_input_focused = self
            .input_state
            .as_ref()
            .is_some_and(|st| super::sync_input_focus(st, self.disabled, window, cx));
        let is_focused = is_input_focused || focus_handle.is_focused(window);

        if let Some(ref input_st) = self.input_state {
            let synced_state = window.use_keyed_state(
                ElementId::Name(format!("{}-nf-synced", self.id).into()),
                cx,
                |_, _| (f64::NAN, false),
            );
            let (last_val, was_focused) = *synced_state.read(cx);
            if !is_input_focused {
                if was_focused {
                    // Blur commit: normalize or revert any uncommitted edits.
                    let raw = input_st.read(cx).value().to_string();
                    let committed = parse_field_number(
                        &raw,
                        self.prefix.as_deref(),
                        self.suffix.as_deref(),
                        self.min,
                        self.max,
                        self.precision,
                    )
                    .unwrap_or(val);
                    let txt = format_number(
                        committed,
                        self.precision,
                        self.prefix.as_deref(),
                        self.suffix.as_deref(),
                    );
                    if input_st.read(cx).value().as_ref() != txt.as_ref() {
                        input_st.update(cx, |s, cx| s.set_value(txt, window, cx));
                    }
                    if (committed - val).abs() > 1e-9
                        && let Some(ref h) = self.on_change
                    {
                        h(committed, window, cx);
                    }
                    synced_state.update(cx, |st, _| *st = (committed, false));
                } else if !last_val.is_finite() || (last_val - val).abs() > 1e-9 {
                    if input_st.read(cx).value().as_ref() != formatted.as_ref() {
                        let txt = formatted.clone();
                        input_st.update(cx, |s, cx| s.set_value(txt, window, cx));
                    }
                    synced_state.update(cx, |st, _| *st = (val, false));
                }
            } else if !was_focused {
                synced_state.update(cx, |st, _| *st = (val, true));
            }
        }

        let can_dec = !self.disabled && val > self.min + 1e-9;
        let can_inc = !self.disabled && val < self.max - 1e-9;

        let min = self.min;
        let max = self.max;
        let step = self.step;
        let prec = self.precision;
        let on_dec = self.on_change.clone();
        let on_inc = self.on_change.clone();
        let on_commit = self.on_change.clone();
        let on_key = self.on_change;
        let dec_input = self.input_state.clone();
        let inc_input = self.input_state.clone();
        let key_input = self.input_state.clone();
        let is_editable_active = self.input_state.is_some() && !self.disabled;
        let prefix_dec = self.prefix.clone();
        let suffix_dec = self.suffix.clone();
        let prefix_inc = self.prefix.clone();
        let suffix_inc = self.suffix.clone();
        let prefix_key = self.prefix.clone();
        let suffix_key = self.suffix.clone();
        let prefix_commit = self.prefix.clone();
        let suffix_commit = self.suffix.clone();

        let (fill_color, border_color) =
            super::input_frame_colors(&tokens, self.disabled, is_focused, false);

        div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .relative()
            .h(height)
            .min_w(px(118.0))
            .px(px(3.0))
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(4.0))
            .child(continuous_layer(
                spec,
                Some(fill_color),
                Some((border_color, hairline)),
                None,
            ))
            .when(!self.disabled, |el| {
                el.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let mult = if ev.keystroke.modifiers.shift { 10.0 } else { 1.0 };
                    let delta = match ev.keystroke.key.as_str() {
                        "up" => Some(step * mult),
                        "down" => Some(-step * mult),
                        "right" if !is_editable_active => Some(step * mult),
                        "left" if !is_editable_active => Some(-step * mult),
                        _ => None,
                    };
                    if let (Some(d), Some(h)) = (delta, &on_key) {
                        window.prevent_default();
                        cx.stop_propagation();
                        let cur_base = key_input
                            .as_ref()
                            .and_then(|st| {
                                parse_field_number(
                                    st.read(cx).value().as_ref(),
                                    prefix_key.as_deref(),
                                    suffix_key.as_deref(),
                                    min,
                                    max,
                                    prec,
                                )
                            })
                            .unwrap_or(val);
                        let next = step_number(cur_base, d, min, max, prec);
                        if let Some(ref st) = key_input {
                            let txt = format_number(
                                next,
                                prec,
                                prefix_key.as_deref(),
                                suffix_key.as_deref(),
                            );
                            st.update(cx, |s, cx| s.set_value(txt, window, cx));
                        }
                        h(next, window, cx);
                    }
                })
            })
            .child(
                div()
                    .id(ElementId::Name(format!("{}-dec", self.id).into()))
                    .relative()
                    .w(btn_sz)
                    .h(btn_sz)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(can_dec, |b| b.cursor_pointer().hover(|s| s))
                    .child(interactive_continuous_layer(
                        btn_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        !can_dec,
                        None,
                        None,
                    ))
                    .child(
                        div().relative().child(
                            Icon::new(IconName::Minus).size(px(10.0)).color(if can_dec {
                                tokens.text.secondary
                            } else {
                                tokens.text.disabled
                            }),
                        ),
                    )
                    .when(can_dec, |b| {
                        b.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |ev, window, cx| {
                                cx.stop_propagation();
                                if let Some(ref h) = on_dec {
                                    let mult = if ev.modifiers().shift { 10.0 } else { 1.0 };
                                    let cur_base = dec_input
                                        .as_ref()
                                        .and_then(|st| {
                                            parse_field_number(
                                                st.read(cx).value().as_ref(),
                                                prefix_dec.as_deref(),
                                                suffix_dec.as_deref(),
                                                min,
                                                max,
                                                prec,
                                            )
                                        })
                                        .unwrap_or(val);
                                    let next = step_number(cur_base, -step * mult, min, max, prec);
                                    if let Some(ref st) = dec_input {
                                        let txt = format_number(
                                            next,
                                            prec,
                                            prefix_dec.as_deref(),
                                            suffix_dec.as_deref(),
                                        );
                                        st.update(cx, |s, cx| s.set_value(txt, window, cx));
                                    }
                                    h(next, window, cx);
                                }
                            })
                    }),
            )
            .child(if let Some(input_st) = self.input_state.filter(|_| !self.disabled) {
                let st_commit = input_st.clone();
                div()
                    .id(ElementId::Name(format!("{}-edit", self.id).into()))
                    .relative()
                    .flex_1()
                    .min_w(px(52.0))
                    .h_full()
                    .px(px(4.0))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .text_size(metrics.text_size)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text.primary)
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key.as_str() == "enter" {
                            if st_commit.read(cx).is_composing() {
                                return;
                            }
                            cx.stop_propagation();
                            let raw = st_commit.read(cx).value().to_string();
                            let next = parse_field_number(
                                &raw,
                                prefix_commit.as_deref(),
                                suffix_commit.as_deref(),
                                min,
                                max,
                                prec,
                            )
                            .unwrap_or(val);
                            let txt = format_number(
                                next,
                                prec,
                                prefix_commit.as_deref(),
                                suffix_commit.as_deref(),
                            );
                            st_commit.update(cx, |s, cx| s.set_value(txt, window, cx));
                            if let Some(ref h) = on_commit {
                                h(next, window, cx);
                            }
                        }
                    })
                    .child(Input::new(&input_st))
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .flex_1()
                    .min_w(px(44.0))
                    .overflow_hidden()
                    .truncate()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(metrics.text_size)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if self.disabled {
                        tokens.text.disabled
                    } else {
                        tokens.text.primary
                    })
                    .child(formatted)
                    .into_any_element()
            })
            .child(
                div()
                    .id(ElementId::Name(format!("{}-inc", self.id).into()))
                    .relative()
                    .w(btn_sz)
                    .h(btn_sz)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(can_inc, |b| b.cursor_pointer().hover(|s| s))
                    .child(interactive_continuous_layer(
                        btn_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        !can_inc,
                        None,
                        None,
                    ))
                    .child(
                        div().relative().child(
                            Icon::new(IconName::Plus).size(px(10.0)).color(if can_inc {
                                tokens.text.secondary
                            } else {
                                tokens.text.disabled
                            }),
                        ),
                    )
                    .when(can_inc, |b| {
                        b.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |ev, window, cx| {
                                cx.stop_propagation();
                                if let Some(ref h) = on_inc {
                                    let mult = if ev.modifiers().shift { 10.0 } else { 1.0 };
                                    let cur_base = inc_input
                                        .as_ref()
                                        .and_then(|st| {
                                            parse_field_number(
                                                st.read(cx).value().as_ref(),
                                                prefix_inc.as_deref(),
                                                suffix_inc.as_deref(),
                                                min,
                                                max,
                                                prec,
                                            )
                                        })
                                        .unwrap_or(val);
                                    let next = step_number(cur_base, step * mult, min, max, prec);
                                    if let Some(ref st) = inc_input {
                                        let txt = format_number(
                                            next,
                                            prec,
                                            prefix_inc.as_deref(),
                                            suffix_inc.as_deref(),
                                        );
                                        st.update(cx, |s, cx| s.set_value(txt, window, cx));
                                    }
                                    h(next, window, cx);
                                }
                            })
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_field_steps_clamps_and_formats_precisely() {
        assert_eq!(step_number(0.1, 0.2, 0.0, 1.0, 2), 0.3);
        assert_eq!(step_number(95.0, 10.0, 0.0, 100.0, 0), 100.0);
        assert_eq!(step_number(2.0, -5.0, 0.0, 100.0, 0), 0.0);
        assert_eq!(format_number(12.5, 1, Some("$"), Some("/mo")).as_ref(), "$12.5/mo");
        assert_eq!(parse_number("$1,250.75", 0.0, 5000.0, 2), Some(1250.75));
        assert_eq!(parse_number("  350% ", 50.0, 300.0, 0), Some(300.0));
        assert_eq!(parse_number("abc", 0.0, 100.0, 0), None);
        // Regression test: reversed or NaN bounds must never panic
        assert_eq!(step_number(50.0, 10.0, 100.0, 0.0, 0), 60.0);
        assert!(step_number(f64::NAN, f64::INFINITY, f64::NAN, 10.0, 2).is_finite());
    }
}
