//! Apple HIG macOS 27 `TextField` & `SearchField` wrapping `gpui_base::Input` + `InputBase`
//! with true Apple G⁴ continuous corners, GPU vector magnifying glass & clear cross,
//! physical-pixel hairline border, and Accent keyboard focus ring.

use gpui::{
    App, ElementId, Entity, Focusable, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use gpui_base::{Input, InputBase, input::InputState};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid, RadiusScale};

use crate::focus::focus_ring_shadow;
use crate::surface::continuous_layer;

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
    accessibility_label: Option<SharedString>,
    clear_accessibility_label: SharedString,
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
            accessibility_label: None,
            clear_accessibility_label: "Clear text".into(),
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
        self.clear_accessibility_label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
        let horizontal_pad = if self.capsule { metrics.padding } else { grid.snap(px(8.0)) };

        let is_focused = super::sync_input_focus(&self.state, self.disabled, window, cx);
        let has_value = !self.state.read(cx).value().is_empty();
        let clear_state = self.state.clone();
        let clear_focus = self.state.read(cx).focus_handle(cx);
        let clear_slot = grid.snap(metrics.height*0.75);

        let focus_shadows = if is_focused {
            focus_ring_shadow(&tokens)
        } else {
            Vec::new()
        };

        let border_color = if is_focused {
            tokens.control.input_border_focus
        } else {
            tokens.control.input_border
        };

        let fill_color = if self.disabled {
            tokens.control.input_bg_disabled
        } else {
            tokens.control.input_bg
        };

        let icon_color = tokens.text.tertiary;

        let mut frame = InputBase::new(self.id.clone())
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .h(height)
            .px(horizontal_pad)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .gap(metrics.gap)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(tokens.text.primary)
            .when(!focus_shadows.is_empty(), |s| s.shadow(focus_shadows));

        if let Some(label) = self.accessibility_label {
            frame = frame.accessibility_label(label);
        }

        frame
            .child(continuous_layer(
                corner_spec,
                Some(fill_color),
                Some((border_color, hairline)),
                None,
            ))
            // Crisp GPU vector magnifying glass (macOS NSSearchField)
            .when(self.search_icon, |this| {
                this.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let cx_p = ox + w * 0.43;
                            let cy_p = oy + h * 0.43;
                            let r = w.min(h) * 0.30;

                            let mut ring = PathBuilder::stroke(px(1.4));
                            let steps = 16;
                            for i in 0..=steps {
                                let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                                let pt = point(px(cx_p + r * a.cos()), px(cy_p + r * a.sin()));
                                if i == 0 {
                                    ring.move_to(pt);
                                } else {
                                    ring.line_to(pt);
                                }
                            }
                            if let Ok(path) = ring.build() {
                                window.paint_path(path, icon_color);
                            }

                            let mut handle = PathBuilder::stroke(px(1.5));
                            let d = r * 0.72;
                            handle.move_to(point(px(cx_p + d), px(cy_p + d)));
                            handle.line_to(point(px(ox + w * 0.88), px(oy + h * 0.88)));
                            if let Ok(path) = handle.build() {
                                window.paint_path(path, icon_color);
                            }
                        },
                    )
                    .relative()
                    .w(metrics.icon_size)
                    .h(metrics.icon_size)
                    .flex_shrink_0(),
                )
            })
            .when_some(self.leading_icon, |this, glyph| {
                this.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .text_size(tokens.typography.callout)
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
                        .accessibility_label(self.clear_accessibility_label)
                        .relative()
                        .w(clear_slot)
                        .h(clear_slot)
                        .rounded(px(999.0))
                        .bg(clear_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_, window, cx| {
                            clear_state.update(cx, |state, cx| {
                                state.set_value("", window, cx);
                            });
                            window.focus(&clear_focus, cx);
                        })
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), window, _| {
                                    let ox = f32::from(bounds.origin.x);
                                    let oy = f32::from(bounds.origin.y);
                                    let w = f32::from(bounds.size.width);
                                    let h = f32::from(bounds.size.height);
                                    let mut pb = PathBuilder::stroke(px(1.3));
                                    pb.move_to(point(px(ox + w * 0.24), px(oy + h * 0.24)));
                                    pb.line_to(point(px(ox + w * 0.76), px(oy + h * 0.76)));
                                    pb.move_to(point(px(ox + w * 0.76), px(oy + h * 0.24)));
                                    pb.line_to(point(px(ox + w * 0.24), px(oy + h * 0.76)));
                                    if let Ok(path) = pb.build() {
                                        window.paint_path(path, x_color);
                                    }
                                },
                            )
                            .w(metrics.icon_size*0.6)
                            .h(metrics.icon_size*0.6),
                        ),
                    )),
                )
            })
    }
}
