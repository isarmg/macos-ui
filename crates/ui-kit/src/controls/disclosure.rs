//! Apple macOS 27 `Disclosure` expandable group with GPU vector disclosure chevron,
//! G⁴ continuous hover pill, and restrained reveal motion.

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight,
    InteractiveElement, IntoElement, ParentElement, PathBuilder, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ControlHeight, MotionCurve, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::interactive_continuous_layer;

type ToggleHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Disclosure {
    id: ElementId,
    height: ControlHeight,
    label: SharedString,
    expanded: bool,
    children: Vec<AnyElement>,
    on_toggle: Option<ToggleHandler>,
}

impl Disclosure {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, expanded: bool, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            height,
            label: label.into(),
            expanded,
            children: Vec::new(),
            on_toggle: None,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let focus_tokens = tokens.clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let chevron_color = tokens.text.secondary;
        let expanded = self.expanded;
        let next_state = !expanded;
        let hover_bg = tokens.control.fill_ghost_hover;
        let header_r = tokens.radius.control;
        let header_spec = tokens.corner(header_r);
        let body_anim_id = ElementId::Name(format!("{}-body-anim", self.id).into());

        let chevron = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();

                let mut pb = PathBuilder::stroke(px(1.5));
                if expanded {
                    pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.34)));
                    pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.66)));
                    pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.34)));
                } else {
                    pb.move_to(point(px(ox + w * 0.34), px(oy + h * 0.22)));
                    pb.line_to(point(px(ox + w * 0.66), px(oy + h * 0.50)));
                    pb.line_to(point(px(ox + w * 0.34), px(oy + h * 0.78)));
                }
                if let Ok(path) = pb.build() {
                    window.paint_path(path, chevron_color);
                }
            },
        )
        .relative()
        .w(grid.snap(self.height.height()*0.48))
        .h(grid.snap(self.height.height()*0.48))
        .flex_shrink_0();

        let header_h = grid.snap(self.height.height());
        let mut header = gpui_base::Button::new(self.id)
            .accessibility_label(self.label.clone())
            .relative()
            .h(header_h)
            .px(px(6.0))
            .rounded(header_r)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .text_size(self.height.font_size())
            .font_weight(FontWeight::MEDIUM)
            .text_color(tokens.text.primary)
            .hover(|s| s)
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(interactive_continuous_layer(
                header_spec,
                gpui::transparent_black(),
                hover_bg,
                false,
                None,
                None,
            ))
            .child(chevron)
            .child(div().relative().child(self.label));

        if let Some(handler) = self.on_toggle {
            header = header.on_click(move |ev, window, cx| handler(next_state, ev, window, cx));
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(header)
            .when(expanded && !self.children.is_empty(), |this| {
                let body = div()
                    .ml(px(16.0))
                    .pl(px(10.0))
                    .border_l(hairline)
                    .border_color(tokens.border.hairline)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(self.children);

                if tokens.motion.reduced {
                    this.child(body)
                } else {
                    this.child(body.with_animation(
                        body_anim_id,
                        Animation::new(tokens.motion.standard)
                            .with_easing(MotionCurve::eval_ease_out),
                        |el, delta| el.opacity(0.35 + 0.65 * delta),
                    ))
                }
            })
    }
}
