//! Apple macOS 27 `PopUpButton` (`NSPopUpButton`) backed by `Popover::menu_style()` and `MenuList`.
//!
//! Features:
//! - Capsule Liquid Glass button with 135°+315° dual-corner specular rim
//! - Trailing circular Accent double-chevron orb (desaturating to neutral gray when Inactive)
//! - Anchored L2 Liquid Glass menu (`R=14pt`) via [`MenuList`] with Apple HIG's mandatory
//!   **left-gutter `✓` checkmark** that cleanly inverts to white on row hover.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder, RenderOnce,
    SharedString, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid, RadiusScale};

use crate::overlay::{MenuItem, MenuList, Popover, PopoverAnchor};
use crate::surface::interactive_glass_layer;

#[derive(Debug, Clone)]
pub struct PopUpOption {
    pub value: SharedString,
    pub label: SharedString,
    pub shortcut: Option<SharedString>,
}

impl PopUpOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            shortcut: None,
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
}

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct PopUpButton {
    id: ElementId,
    options: Vec<PopUpOption>,
    selected: SharedString,
    height: ControlHeight,
    min_width: Option<gpui::Pixels>,
    on_change: Option<ChangeHandler>,
}

impl PopUpButton {
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = PopUpOption>,
        selected: impl Into<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().collect(),
            selected: selected.into(),
            height,
            min_width: None,
            on_change: None,
        }
    }

    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
        self
    }

    pub fn min_width(mut self, width: gpui::Pixels) -> Self {
        self.min_width = Some(width);
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PopUpButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = RadiusScale::capsule(height);
        let spec = tokens.capsule_corner(height);
        let is_active = tokens.activity.is_active();

        let selected_label = self
            .options
            .iter()
            .find(|o| o.value == self.selected)
            .map(|o| o.label.clone())
            .unwrap_or_else(|| self.selected.clone());

        let chevron_bg = if is_active {
            tokens.control.accent
        } else {
            tokens.control.track_well
        };
        let chevron_fg = if is_active {
            tokens.text.on_accent
        } else {
            tokens.text.secondary
        };

        let chevron_orb = div()
            .w(metrics.icon_size)
            .h(metrics.icon_size)
            .rounded(px(999.0))
            .bg(chevron_bg)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let w: f32 = bounds.size.width.into();
                        let h: f32 = bounds.size.height.into();
                        let ox: f32 = bounds.origin.x.into();
                        let oy: f32 = bounds.origin.y.into();

                        let mut up = PathBuilder::stroke(px(1.35));
                        up.move_to(point(px(ox + w * 0.28), px(oy + h * 0.42)));
                        up.line_to(point(px(ox + w * 0.50), px(oy + h * 0.20)));
                        up.line_to(point(px(ox + w * 0.72), px(oy + h * 0.42)));
                        if let Ok(path) = up.build() {
                            window.paint_path(path, chevron_fg);
                        }

                        let mut dn = PathBuilder::stroke(px(1.35));
                        dn.move_to(point(px(ox + w * 0.28), px(oy + h * 0.58)));
                        dn.line_to(point(px(ox + w * 0.50), px(oy + h * 0.80)));
                        dn.line_to(point(px(ox + w * 0.72), px(oy + h * 0.58)));
                        if let Ok(path) = dn.build() {
                            window.paint_path(path, chevron_fg);
                        }
                    },
                )
                .w(metrics.icon_size * 0.71)
                .h(metrics.icon_size * 0.71),
            );

        let top = tokens.glass.platter_bg;
        let bot = tokens.glass.platter_bg.opacity((top.a * 0.90).max(0.20));
        let hov_top = tokens.glass.platter_hover_bg;
        let hov_bot = hov_top.opacity((hov_top.a * 0.92).max(0.25));

        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let audit = super::capsule_audit_box(format!("popup-{}", self.id), selected_label.clone(), spec, metrics);
        let (label, h_pad) = super::capsule_label::centered_label_layout(selected_label.clone(), metrics, tokens.text.primary, window, cx);
        let min_width = metrics.minimum_width(!selected_label.trim().is_empty(),grid);
        let trigger = gpui_base::Button::new(trigger_id)
            .accessibility_label(selected_label.clone())
            .relative()
            .h(height)
            .min_w(min_width)
            .px(h_pad)
            .rounded(radius)
            .shadow(tokens.glass.platter_shadow.clone())
            .when_some(self.min_width, |el, w| el.min_w(w.max(min_width)))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(metrics.gap)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(tokens.text.primary)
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
            .when_some(audit, |b, a| b.child(a))
            .child(label)
            .child(div().relative().child(chevron_orb));

        let options = self.options;
        let selected = self.selected;
        let on_change = self.on_change;
        let menu_id = self.id.clone();

        Popover::new(self.id)
            .menu_style()
            .anchor(PopoverAnchor::BottomLeft)
            .trigger(trigger)
            .content(move |_pop_state, _window, cx| {
                let pop_entity = cx.entity().clone();
                let mut list = MenuList::new().min_width(px(164.0));

                for (idx, opt) in options.iter().enumerate() {
                    let is_sel = opt.value == selected;
                    let val = opt.value.clone();
                    let handler = on_change.clone();
                    let pop_close = pop_entity.clone();
                    let row_id = ElementId::Name(format!("{}-opt-{}", menu_id, idx).into());

                    let mut item = MenuItem::new(row_id, opt.label.clone())
                        .checked(is_sel)
                        .on_select(move |window, cx| {
                            pop_close.update(cx, |s, cx| s.dismiss(window, cx));
                            if let Some(ref h) = handler {
                                h(val.clone(), window, cx);
                            }
                        });
                    if let Some(sc) = opt.shortcut.clone() {
                        item = item.shortcut(sc);
                    }
                    list = list.item(item);
                }

                list
            })
    }
}
