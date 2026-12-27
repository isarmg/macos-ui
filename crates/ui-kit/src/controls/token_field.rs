//! Apple macOS 27 `TokenField` (`NSTokenField`) displaying removable Accent-Tinted capsule chips
//! with crisp GPU vector dismiss crosses (`PathBuilder`) and G⁴ continuous outer frame.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid, RadiusScale};

use crate::surface::continuous_layer;

type RemoveHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TokenField {
    id: ElementId,
    tokens: Vec<SharedString>,
    placeholder: SharedString,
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
            on_remove: None,
            chip_height,
        }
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
        let spec = theme.corner(theme.radius.control);

        let metrics = CapsuleMetrics::resolve(self.chip_height, grid);
        let chip_h = metrics.height;
        let mut row = div()
            .relative()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(5.0));

        if self.tokens.is_empty() {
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
                let mut chip = div()
                    .relative()
                    .h(chip_h)
                    .min_w(metrics.minimum_width(!tok.trim().is_empty(),grid))
                    .px(h_pad)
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
                    chip = chip.child(
                        div()
                            .id(rm_id)
                            .relative()
                            .w(metrics.icon_size)
                            .h(metrics.icon_size)
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(hov_bg))
                            .on_click(move |_, window, cx| h(idx, window, cx))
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
        }

        div()
            .relative()
            .w_full()
            .min_h(chip_h + grid.snap(px(4.0)) * 2.0)
            .p(px(3.0))
            .rounded(theme.radius.control)
            .child(continuous_layer(
                spec,
                Some(theme.control.input_bg),
                Some((theme.control.input_border, hairline)),
                None,
            ))
            .child(row)
    }
}
