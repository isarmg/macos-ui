//! Apple macOS 27 `ColorWell` (`NSColorWell`) with interactive Liquid Glass capsule bezel
//! and 12-color Apple system swatch picker popover featuring active-swatch selection ring.

use std::rc::Rc;

use gpui::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, PathBuilder, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px, rgba,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid, RadiusScale};

use crate::overlay::{Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_glass_layer};

type ColorChangeHandler = Rc<dyn Fn(Hsla, SharedString, &mut Window, &mut App)>;

/// Curated Apple macOS system swatches presented inside the `ColorWell` popover.
const APPLE_SWATCHES: &[(u32, &str)] = &[
    (0x007AFFFF, "#007AFF"),
    (0x5856D6FF, "#5856D6"),
    (0xAF52DEFF, "#AF52DE"),
    (0xFF2D55FF, "#FF2D55"),
    (0xFF3B30FF, "#FF3B30"),
    (0xFF9500FF, "#FF9500"),
    (0xFFCC00FF, "#FFCC00"),
    (0x34C759FF, "#34C759"),
    (0x00C7BEFF, "#00C7BE"),
    (0x30B0C7FF, "#30B0C7"),
    (0x8E8E93FF, "#8E8E93"),
    (0x1D1D1FFF, "#1D1D1F"),
];

#[derive(IntoElement)]
pub struct ColorWell {
    id: ElementId,
    height: ControlHeight,
    color: Hsla,
    hex_label: Option<SharedString>,
    on_change: Option<ColorChangeHandler>,
}

impl ColorWell {
    pub fn new(id: impl Into<ElementId>, color: Hsla, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            height,
            color,
            hex_label: None,
            on_change: None,
        }
    }

    pub fn hex_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hex_label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(Hsla, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorWell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height,grid);
        let height = metrics.height;
        let inset = grid.snap(metrics.height*0.16);
        let swatch_h = px(f32::from(height) - 2.0 * f32::from(inset));
        let radius = RadiusScale::capsule(height);
        let spec = tokens.capsule_corner(height);
        let swatch_spec = tokens.concentric_capsule_corner(height, inset);
        let selected_hex = self.hex_label.clone();

        let top = tokens.glass.platter_bg;
        let bot = top.opacity((top.a * 0.90).max(0.20));
        let hov_top = tokens.glass.platter_hover_bg;
        let hov_bot = hov_top.opacity((hov_top.a * 0.92).max(0.25));

        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let label = self.hex_label.clone().map(|hex| super::capsule_label::centered_label_layout(hex,metrics,tokens.text.secondary,window,cx));
        let trigger = gpui_base::Button::new(trigger_id)
            .accessibility_label("Color Well")
            .relative()
            .h(height)
            .p(inset)
            .rounded(radius)
            .shadow(tokens.glass.platter_shadow.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .hover(|s| s)
            .child(interactive_glass_layer(
                spec,
                top,
                bot,
                hov_top,
                hov_bot,
                tokens.glass.platter_bottom_shade,
                tokens.glass.platter_outer_rim,
                tokens.glass.platter_specular_rim,
                tokens.glass.platter_specular_fade,
                hairline,
                false,
            ))
            .child(
                div()
                    .relative()
                    .w(metrics.height*1.04)
                    .h(swatch_h)
                    .rounded(px(f32::from(swatch_h) * 0.5))
                    .child(continuous_layer(
                        swatch_spec,
                        Some(self.color),
                        Some((Hsla::from(rgba(0x0000002C)), hairline)),
                        None,
                    )),
            )
            .when_some(label, |el, (label,pad)| {
                el.px(pad).min_w(metrics.minimum_width(true,grid)).justify_center()
                    .text_color(tokens.text.secondary).child(label)
            });

        let on_change = self.on_change;
        let pop_id = self.id.clone();

        Popover::new(self.id)
            .anchor(PopoverAnchor::BottomLeft)
            .trigger(trigger)
            .content(move |_, window, cx| {
                let pop_entity = cx.entity().clone();
                let t = cx.theme_tokens().clone();
                let hl = PhysicalPixelGrid::from_window(window).hairline();

                let mut grid_box = div()
                    .w(px(184.0))
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(t.typography.caption)
                            .text_color(t.text.secondary)
                            .child("macOS 系统色板"),
                    );

                let mut swatches_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
                for (idx, &(hex_u32, hex_str)) in APPLE_SWATCHES.iter().enumerate() {
                    let swatch_color = Hsla::from(rgba(hex_u32));
                    let is_active_swatch = selected_hex
                        .as_deref()
                        .map(|h| h.eq_ignore_ascii_case(hex_str))
                        .unwrap_or(false);
                    let handler = on_change.clone();
                    let pop_close = pop_entity.clone();
                    let sw_id = ElementId::Name(format!("{}-sw-{}", pop_id, idx).into());

                    swatches_row = swatches_row.child(
                        div()
                            .id(sw_id)
                            .w(px(21.0))
                            .h(px(21.0))
                            .rounded(px(999.0))
                            .bg(swatch_color)
                            .border(hl)
                            .border_color(Hsla::from(rgba(0x00000028)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .when(is_active_swatch, |el| {
                                el.child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, (), window, _| {
                                            let ox = f32::from(bounds.origin.x);
                                            let oy = f32::from(bounds.origin.y);
                                            let w = f32::from(bounds.size.width);
                                            let h = f32::from(bounds.size.height);
                                            let mut pb = PathBuilder::stroke(px(1.6));
                                            pb.move_to(point(
                                                px(ox + w * 0.20),
                                                px(oy + h * 0.54),
                                            ));
                                            pb.line_to(point(
                                                px(ox + w * 0.43),
                                                px(oy + h * 0.76),
                                            ));
                                            pb.line_to(point(
                                                px(ox + w * 0.82),
                                                px(oy + h * 0.26),
                                            ));
                                            if let Ok(path) = pb.build() {
                                                window.paint_path(path, gpui::white());
                                            }
                                        },
                                    )
                                    .w(px(10.0))
                                    .h(px(10.0)),
                                )
                            })
                            .on_click(move |_, window, cx| {
                                pop_close.update(cx, |s, cx| s.dismiss(window, cx));
                                if let Some(ref h) = handler {
                                    h(swatch_color, SharedString::from(hex_str), window, cx);
                                }
                            }),
                    );
                }

                grid_box = grid_box.child(swatches_row);
                grid_box
            })
    }
}
