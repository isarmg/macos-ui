//! Apple macOS 27 `RatingControl` (`NSLevelIndicator` Rating style) with crisp GPU vector stars.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder, RenderOnce,
    Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::ActiveThemeExt;

use crate::focus::apply_focus_ring;

type ChangeHandler = Rc<dyn Fn(u8, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct RatingControl {
    id: ElementId,
    value: u8,
    max: u8,
    on_change: Option<ChangeHandler>,
}

impl RatingControl {
    pub fn new(id: impl Into<ElementId>, value: u8) -> Self {
        Self {
            id: id.into(),
            value,
            max: 5,
            on_change: None,
        }
    }

    pub fn max(mut self, max: u8) -> Self {
        self.max = max.clamp(1, 10);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RatingControl {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let filled_color = tokens.text.secondary;
        let empty_color = tokens.text.tertiary.opacity(0.45);
        let on_change = self.on_change;

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(3.0))
            .children((1..=self.max).map(move |star| {
                let is_filled = star <= self.value;
                let cb = on_change.clone();
                let star_id = ElementId::Name(format!("{}-star-{}", self.id, star).into());
                let focus_tokens = tokens.clone();

                let interactive = cb.is_some();
                let mut btn = gpui_base::Button::new(star_id)
                    .focusable(interactive)
                    .disabled(!interactive)
                    .accessibility_label(format!("{star} of {} stars", self.max))
                    .w(px(15.0))
                    .h(px(15.0))
                    .rounded(px(4.0))
                    .when(interactive, |b| b.cursor_pointer())
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(interactive, |b| {
                        b.focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let cx_p = ox + w * 0.5;
                                let cy_p = oy + h * 0.52;
                                let r_out = w.min(h) * 0.44;
                                let r_in = r_out * 0.43;

                                let mut pb = if is_filled {
                                    PathBuilder::fill()
                                } else {
                                    PathBuilder::stroke(px(1.2))
                                };
                                for i in 0..10 {
                                    let ang = -std::f32::consts::FRAC_PI_2
                                        + (i as f32) * std::f32::consts::PI / 5.0;
                                    let r = if i % 2 == 0 { r_out } else { r_in };
                                    let pt = point(px(cx_p + r * ang.cos()), px(cy_p + r * ang.sin()));
                                    if i == 0 {
                                        pb.move_to(pt);
                                    } else {
                                        pb.line_to(pt);
                                    }
                                }
                                pb.close();
                                if let Ok(path) = pb.build() {
                                    window.paint_path(
                                        path,
                                        if is_filled { filled_color } else { empty_color },
                                    );
                                }
                            },
                        )
                        .size_full(),
                    );

                if let Some(handler) = cb {
                    btn = btn.on_click(move |_, window, cx| handler(star, window, cx));
                }
                btn
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_keeps_value_when_scale_changes() {
        let rating = RatingControl::new("rating", 8).max(4).max(10);
        assert_eq!(rating.value, 8);
        assert_eq!(rating.max, 10);
    }
}
