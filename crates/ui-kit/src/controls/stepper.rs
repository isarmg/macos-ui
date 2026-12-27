//! Classic Apple macOS 27 `Stepper` (paired numeric value pill + crisp GPU vector chevron capsule).

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder, RenderOnce,
    SharedString, Styled, Window, canvas, div, point, px,
};
use ui_theme::{ActiveThemeExt, ControlHeight, PhysicalPixelGrid};

use crate::surface::liquid_glass_layer;

type StepHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    height: ControlHeight,
    value_label: SharedString,
    on_increment: Option<StepHandler>,
    on_decrement: Option<StepHandler>,
}

impl Stepper {
    pub fn new(id: impl Into<ElementId>, value_label: impl Into<SharedString>, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            height,
            value_label: value_label.into(),
            on_increment: None,
            on_decrement: None,
        }
    }

    pub fn on_increment(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_increment = Some(Rc::new(handler));
        self
    }

    pub fn on_decrement(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_decrement = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let height = grid.snap(self.height.height());
        let field_r = tokens.radius.control;
        let spec = tokens.corner(field_r);
        let hover_bg = tokens.control.fill_ghost_hover;
        let chevron_color = tokens.text.secondary;

        let inc_id = ElementId::Name(format!("{}-inc", self.id).into());
        let dec_id = ElementId::Name(format!("{}-dec", self.id).into());

        let up_chevron = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();
                let mut pb = PathBuilder::stroke(px(1.35));
                pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.68)));
                pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.30)));
                pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.68)));
                if let Ok(path) = pb.build() {
                    window.paint_path(path, chevron_color);
                }
            },
        )
        .w(height*0.36)
        .h(height*0.32);

        let dn_chevron = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();
                let mut pb = PathBuilder::stroke(px(1.35));
                pb.move_to(point(px(ox + w * 0.22), px(oy + h * 0.32)));
                pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.70)));
                pb.line_to(point(px(ox + w * 0.78), px(oy + h * 0.32)));
                if let Ok(path) = pb.build() {
                    window.paint_path(path, chevron_color);
                }
            },
        )
        .w(height*0.36)
        .h(height*0.32);

        let mut inc_btn = gpui_base::Button::new(inc_id)
            .accessibility_label("Increment")
            .w(height*0.76)
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .hover(move |s| s.bg(hover_bg))
            .child(up_chevron);
        if let Some(h) = self.on_increment {
            inc_btn = inc_btn.on_click(move |_, w, cx| h(w, cx));
        }

        let mut dec_btn = gpui_base::Button::new(dec_id)
            .accessibility_label("Decrement")
            .w(height*0.76)
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .hover(move |s| s.bg(hover_bg))
            .child(dn_chevron);
        if let Some(h) = self.on_decrement {
            dec_btn = dec_btn.on_click(move |_, w, cx| h(w, cx));
        }

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            // Numeric value readout field (6.5pt G⁴)
            .child(
                div()
                    .relative()
                    .h(height)
                    .px(height*0.36)
                    .rounded(field_r)
                    .flex()
                    .items_center()
                    .text_size(self.height.font_size())
                    .text_color(tokens.text.primary)
                    .child(liquid_glass_layer(
                        spec,
                        tokens.control.input_bg,
                        tokens.glass.platter_top_sheen.opacity(0.4),
                        tokens.control.input_border,
                        tokens.glass.platter_specular_rim.opacity(0.45),
                        tokens.glass.platter_specular_fade,
                        hairline,
                    ))
                    .child(div().relative().child(self.value_label)),
            )
            // Paired up/down glass stepper (6.5pt G⁴)
            .child(
                div()
                    .relative()
                    .w(height*0.76)
                    .h(height)
                    .rounded(field_r)
                    .overflow_hidden()
                    .shadow(tokens.glass.platter_shadow.clone())
                    .child(liquid_glass_layer(
                        tokens.corner(field_r),
                        tokens.glass.platter_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    ))
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .flex()
                            .flex_col()
                            .child(inc_btn)
                            .child(div().w_full().h(hairline).bg(tokens.border.hairline))
                            .child(dec_btn),
                    ),
            )
    }
}
