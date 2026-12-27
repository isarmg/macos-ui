//! Apple HIG macOS 27 `SegmentedControl` built atop `gpui_base::Tabs` + `gpui_base::Tab`.
//!
//! Features:
//! - Roving keyboard focus (Left/Right arrow keys + Enter/Space) and ARIA tab-list semantics
//! - Full-capsule Liquid Glass track & strictly concentric active Liquid Glass thumb (`135°+315°` specular rim)
//! - Subtle physical-pixel vertical dividers between unselected segments (automatically hidden adjacent to active thumb)
//! - Restrained 150ms micro-motion entrance (respects `prefers_reduced_motion`)

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, App, Axis, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlSize, MotionCurve, PhysicalPixelGrid, RadiusScale};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_continuous_layer, liquid_glass_layer};

#[derive(Clone)]
pub struct SegmentItem {
    pub value: SharedString,
    pub label: SharedString,
    pub disabled: bool,
}

impl SegmentItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    items: Vec<SegmentItem>,
    selected: SharedString,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl SegmentedControl {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = SegmentItem>,
        selected: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            selected: selected.into(),
            size: ControlSize::Sm,
            on_change: None,
        }
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let text_scale = tokens.typography.scale;
        let metrics = CapsuleMetrics::resolve(self.size, text_scale, grid);
        let track_inset = grid.snap(px(2.0));
        let track_height = metrics.enclosing_track_height(track_inset);
        let h_pad = metrics.padding;
        let font_sz = metrics.text_size;
        let track_radius = RadiusScale::capsule(track_height);
        let track_spec = tokens.capsule_corner(track_height);
        let thumb_radius = RadiusScale::concentric(track_radius, track_inset);
        let thumb_spec = tokens.concentric_capsule_corner(track_height, track_inset);

        let total = self.items.len();
        let selected_idx = self.items.iter().position(|it| it.value == self.selected);
        let on_change = self.on_change.clone();
        let anim_duration = tokens.motion.standard;
        let is_reduced = tokens.motion.reduced;
        let ctl_scale = 1.0 + (text_scale.factor() - 1.0) * 0.75;
        let div_h = grid.snap(px(11.0 * ctl_scale));
        let thumb_shadow = tokens.glass.thumb_shadow.clone();

        let mut tabs = gpui_base::Tabs::new(self.id.clone())
            .axis(Axis::Horizontal)
            .relative()
            .h(track_height)
            .p(track_inset)
            .rounded(track_radius)
            .flex()
            .flex_row()
            .items_center()
            .child(continuous_layer(
                track_spec,
                Some(tokens.control.track_well),
                Some((tokens.border.subtle, hairline)),
                None,
            ));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_selected = item.value == self.selected;
            let value = item.value.clone();
            let on_change = on_change.clone();
            let item_tokens = tokens.clone();

            let tab_id = ElementId::Name(format!("{}-seg-{}", self.id, idx).into());
            let audit = super::capsule_audit_box(format!("segment-{}-{}", self.id, idx), item.label.clone());

            let fg = if is_selected { item_tokens.text.primary } else { item_tokens.text.secondary };
            let label = super::capsule_label::centered_label(item.label.clone(), metrics, fg, window, cx);
            let mut tab = gpui_base::Tab::new(tab_id)
                .selected(is_selected)
                .disabled(item.disabled)
                .set_position(idx + 1, total)
                .accessibility_label(item.label.clone())
                .relative()
                .h(metrics.height)
                .min_w(metrics.height)
                .px(h_pad)
                .rounded(thumb_radius)
                .flex()
                .items_center()
                .justify_center()
                .font(super::capsule_label::label_font(metrics, cx))
                .text_size(font_sz)
                .line_height(metrics.line_height)
                .when(is_selected, |s| {
                    s.text_color(item_tokens.text.primary)
                        .shadow(thumb_shadow.clone())
                })
                .when(!is_selected, |s| {
                    s.text_color(item_tokens.text.secondary)
                        .hover(move |h| h.text_color(item_tokens.text.primary))
                })
                .focus_visible(move |s| apply_focus_ring(s, &item_tokens))
                .child(if is_selected {
                    liquid_glass_layer(
                        thumb_spec,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    )
                } else {
                    interactive_continuous_layer(
                        thumb_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        item.disabled,
                        None,
                        None,
                    )
                })
                .when_some(audit, |tab, a| tab.child(a))
                .child(label);

            if let Some(handler) = on_change {
                tab = tab.on_click(move |_, window, cx| {
                    handler(&value, window, cx);
                });
            }

            let seg_el = if is_selected && !is_reduced {
                let anim_id = ElementId::Name(format!("{}-thumb-anim-{}", self.id, idx).into());
                div()
                    .h_full()
                    .child(tab)
                    .with_animation(
                        anim_id,
                        Animation::new(anim_duration).with_easing(MotionCurve::eval_ease_out),
                        |el, delta| el.opacity(0.68 + 0.32 * delta),
                    )
                    .into_any_element()
            } else {
                tab.into_any_element()
            };

            tabs = tabs.child(seg_el);

            // Subtle physical-pixel divider between unselected segments (hidden next to active thumb)
            if idx + 1 < total {
                let hide_div = selected_idx == Some(idx) || selected_idx == Some(idx + 1);
                tabs = tabs.child(
                    div()
                        .w(hairline)
                        .h(div_h)
                        .flex_shrink_0()
                        .bg(if hide_div {
                            gpui::transparent_black()
                        } else {
                            tokens.border.hairline
                        }),
                );
            }
        }

        tabs
    }
}
