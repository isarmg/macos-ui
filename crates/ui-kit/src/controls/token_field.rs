//! Apple macOS 27 `TokenField` (`NSTokenField`) displaying removable Accent-Tinted capsule chips
//! with crisp GPU vector dismiss crosses (`PathBuilder`) and G⁴ continuous outer frame.

use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, Focusable, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, PathBuilder, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window, canvas, div, point, prelude::FluentBuilder, px,
};
use gpui_base::{Input, input::InputState};
use ui_theme::{
    ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid,
    RadiusScale,
};

use crate::surface::{continuous_layer, interactive_continuous_layer};

type RemoveHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type AddHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TokenField {
    id: ElementId,
    tokens: Vec<SharedString>,
    placeholder: SharedString,
    input_state: Option<Entity<InputState>>,
    on_add: Option<AddHandler>,
    on_remove: Option<RemoveHandler>,
    chip_height: ControlHeight,
}

impl TokenField {
    pub fn new(
        id: impl Into<ElementId>,
        tokens: impl IntoIterator<Item = impl Into<SharedString>>,
        chip_height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            tokens: tokens.into_iter().map(Into::into).collect(),
            placeholder: "暂无标签".into(),
            input_state: None,
            on_add: None,
            on_remove: None,
            chip_height,
        }
    }

    /// Enables inline typing inside the `TokenField`: pressing `Enter` or `,` commits a new
    /// token chip, and pressing `Backspace` on an empty input removes the trailing chip.
    pub fn editable(
        mut self,
        input_state: &Entity<InputState>,
        on_add: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.input_state = Some(input_state.clone());
        self.on_add = Some(Rc::new(on_add));
        self
    }

    pub fn chip_height(mut self, height: ControlHeight) -> Self {
        self.chip_height = height;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn on_remove(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TokenField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let pad = grid.snap(px(3.0));
        let metrics = CapsuleMetrics::resolve(self.chip_height, grid);
        let chip_h = metrics.height;
        let frame_r = (self.chip_height.radius(&theme.radius) + pad).min(RadiusScale::capsule(chip_h) + pad);
        let spec = theme.corner(frame_r);
        let mut row = div()
            .relative()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(5.0));

        let token_count = self.tokens.len();
        if self.tokens.is_empty() && self.input_state.is_none() {
            row = row.child(
                div()
                    .text_size(theme.typography.body_sm)
                    .text_color(theme.text.tertiary)
                    .child(self.placeholder),
            );
        } else {
            for (idx, tok) in self.tokens.into_iter().enumerate() {
                let chip_bg = theme.control.accent_tinted_bg;
                let chip_fg = theme.control.accent_tinted_text;
                let chip_rim = theme.control.accent_tinted_rim;
                let rm_handler = self.on_remove.clone();
                let rm_id = ElementId::Name(format!("{}-rm-{}", self.id, idx).into());

                let (label, h_pad) = super::capsule_label::centered_label_layout(tok.clone(), metrics, chip_fg, window, cx);
                let chip_spec = theme.capsule_corner(chip_h);
                let audit = super::capsule_audit_box(format!("chip-{}-{}", self.id, idx), tok.clone(), chip_spec, metrics);
                let pad_right = if rm_handler.is_some() {
                    grid.snap((chip_h - metrics.icon_size) * 0.5)
                } else {
                    h_pad
                };
                let mut chip = div()
                    .relative()
                    .max_w_full()
                    .overflow_hidden()
                    .h(chip_h)
                    .min_w(metrics.minimum_width(!tok.trim().is_empty(),grid))
                    .pl(h_pad)
                    .pr(pad_right)
                    .rounded(RadiusScale::capsule(chip_h))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(metrics.gap)
                    .font(super::capsule_label::label_font(metrics, cx))
                    .text_size(metrics.text_size)
                    .line_height(metrics.line_height)
                    .text_color(chip_fg)
                    .child(continuous_layer(
                        chip_spec,
                        Some(chip_bg),
                        Some((chip_rim, hairline)),
                        None,
                    ))
                    .when_some(audit, |b, a| b.child(a))
                    .child(label);

                if let Some(h) = rm_handler {
                    let x_col = chip_fg.opacity(0.78);
                    let hov_bg = chip_fg.opacity(0.16);
                    let rm_d = grid.snap_even(metrics.icon_size);
                    chip = chip.child(
                        div()
                            .id(rm_id)
                            .relative()
                            .flex_shrink_0()
                            .w(rm_d)
                            .h(rm_d)
                            .rounded(rm_d * 0.5)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s)
                            .child(interactive_continuous_layer(
                                ContinuousCornerSpec::circle(rm_d),
                                gpui::transparent_black(),
                                hov_bg,
                                false,
                                None,
                                None,
                            ))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                h(idx, window, cx);
                            })
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        let ox = f32::from(bounds.origin.x);
                                        let oy = f32::from(bounds.origin.y);
                                        let w = f32::from(bounds.size.width);
                                        let h = f32::from(bounds.size.height);
                                        let mut pb = PathBuilder::stroke(px(1.25));
                                        pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.22)));
                                        pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.78)));
                                        pb.move_to(point(px(ox + w * 0.78), px(oy + h * 0.22)));
                                        pb.line_to(point(px(ox + w * 0.22), px(oy + h * 0.78)));
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, x_col);
                                        }
                                    },
                                )
                                .w(metrics.icon_size*0.54)
                                .h(metrics.icon_size*0.54),
                            ),
                    );
                }

                row = row.child(chip);
            }
            if let Some(ref input_state) = self.input_state {
                let on_add = self.on_add;
                let on_rm_last = self.on_remove;
                let st_key = input_state.clone();
                row = row.child(
                    div()
                        .id(ElementId::Name(format!("{}-inline-input", self.id).into()))
                        .relative()
                        .flex_1()
                        .min_w(px(88.0))
                        .h(chip_h)
                        .px(px(4.0))
                        .flex()
                        .items_center()
                        .text_size(metrics.text_size)
                        .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                            if st_key.read(cx).is_composing() {
                                return;
                            }
                            let key = ev.keystroke.key.as_str();
                            if key == "enter" || key == "," {
                                if key == "," {
                                    window.prevent_default();
                                }
                                let raw = st_key
                                    .read(cx)
                                    .value()
                                    .trim()
                                    .trim_matches(|c| c == ',' || c == '，')
                                    .trim()
                                    .to_string();
                                cx.stop_propagation();
                                st_key.update(cx, |s, cx| s.set_value("", window, cx));
                                if !raw.is_empty()
                                    && let Some(ref add_h) = on_add
                                {
                                    add_h(raw.into(), window, cx);
                                }
                            } else if key == "backspace"
                                && st_key.read(cx).value().is_empty()
                                && token_count > 0
                                && let Some(ref rm_h) = on_rm_last
                            {
                                cx.stop_propagation();
                                rm_h(token_count - 1, window, cx);
                            }
                        })
                        .child(Input::new(input_state)),
                );
            }
        }

        let is_focused = self
            .input_state
            .as_ref()
            .is_some_and(|st| st.focus_handle(cx).is_focused(window));
        let (frame_bg, frame_border) =
            super::input_frame_colors(&theme, false, is_focused, false);
        let click_focus = self.input_state.map(|st| st.focus_handle(cx));
        div()
            .id(self.id)
            .relative()
            .w_full()
            .min_h(chip_h + pad * 2.0)
            .p(pad)
            .rounded(frame_r)
            .when_some(click_focus, |el, fh| {
                el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.focus(&fh, cx);
                })
            })
            .child(continuous_layer(
                spec,
                Some(frame_bg),
                Some((frame_border, hairline)),
                None,
            ))
            .child(row)
    }
}
