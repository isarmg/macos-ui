//! Apple HIG macOS 27 `SegmentedControl` built atop `gpui_base::Tabs` + `gpui_base::Tab`.
//!
//! Features:
//! - Roving keyboard focus (Left/Right arrow keys + Enter/Space) and ARIA tab-list semantics
//! - Full-capsule Liquid Glass track & strictly concentric active Liquid Glass thumb (`135°+315°` specular rim)
//! - Subtle physical-pixel vertical dividers between unselected segments (automatically hidden adjacent to active thumb)
//! - Restrained 150ms micro-motion entrance (respects `prefers_reduced_motion`)

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, App, Axis, BoxShadow, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, point, prelude::FluentBuilder,
    px, rgba,
};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, MotionCurve, PhysicalPixelGrid, RadiusScale};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_continuous_layer};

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
    height: ControlHeight,
    on_change: Option<ChangeHandler>,
}

impl SegmentedControl {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = SegmentItem>,
        selected: impl Into<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            selected: selected.into(),
            height,
            on_change: None,
        }
    }

    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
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

        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let track_inset = grid.snap(px(2.0));
        let track_height = metrics.enclosing_track_height(track_inset);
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
        let div_h = grid.snap(metrics.height * 0.45);
        // Official Apple macOS 27 `Segmented Controls` spec (`Apple macOS 27 UI Kit.sketch`):
        // - Borderless recessed track well (`#000000 @ 0.08` Light / `#FFFFFF @ 0.08` Dark)
        // - Clean flat lifted thumb (`#FFFFFF` Light / `#FFFFFF @ 0.16` Dark) with subtle
        //   1-physical-pixel edge definition and whisper contact shadow (zero glossy gradients).
        let is_dark = tokens.mode.is_dark();
        let thumb_fill = if is_dark {
            gpui::Hsla::from(rgba(0xFFFFFF29))
        } else {
            gpui::Hsla::from(rgba(0xFFFFFFFF))
        };
        let thumb_outer_rim = if is_dark {
            gpui::Hsla::from(rgba(0xFFFFFF1C))
        } else {
            gpui::Hsla::from(rgba(0x00000012))
        };
        let thumb_shadow = if is_dark {
            vec![BoxShadow {
                color: gpui::Hsla::from(rgba(0x0000002E)),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.5),
                spread_radius: px(0.0),
                inset: false,
            }]
        } else {
            vec![
                BoxShadow {
                    color: gpui::Hsla::from(rgba(0x00000014)),
                    offset: point(px(0.0), px(0.5)),
                    blur_radius: px(1.5),
                    spread_radius: px(0.0),
                    inset: false,
                },
                BoxShadow {
                    color: gpui::Hsla::from(rgba(0x0000000F)),
                    offset: point(px(0.0), px(1.5)),
                    blur_radius: px(4.0),
                    spread_radius: px(-0.5),
                    inset: false,
                },
            ]
        };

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
                None,
                None,
            ));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_selected = item.value == self.selected;
            let value = item.value.clone();
            let on_change = on_change.clone();
            let item_tokens = tokens.clone();

            let tab_id = ElementId::Name(format!("{}-seg-{}", self.id, idx).into());
            let audit = super::capsule_audit_box(format!("segment-{}-{}", self.id, idx), item.label.clone(), thumb_spec, metrics);

            let fg = if item.disabled { item_tokens.text.disabled }
                else if is_selected { item_tokens.text.primary } else { item_tokens.text.secondary };
            let (label, h_pad) = super::capsule_label::centered_label_layout(item.label.clone(), metrics, fg, window, cx);
            let mut tab = gpui_base::Tab::new(tab_id)
                .selected(is_selected)
                .disabled(item.disabled)
                .set_position(idx + 1, total)
                .accessibility_label(item.label.clone())
                .relative()
                .h(metrics.height)
                .min_w(metrics.minimum_width(!item.label.trim().is_empty(),grid))
                .px(h_pad)
                .rounded(thumb_radius)
                .flex()
                .items_center()
                .justify_center()
                .font(super::capsule_label::label_font(metrics, cx))
                .text_size(font_sz)
                .line_height(metrics.line_height)
                .text_color(fg)
                .when(is_selected && !item.disabled, |s| s.shadow(thumb_shadow.clone()))
                .when(!is_selected && !item.disabled, |s| s.hover(move |h| h.text_color(item_tokens.text.primary)))
                .focus_visible(move |s| apply_focus_ring(s, &item_tokens))
                .child(if is_selected {
                    continuous_layer(
                        thumb_spec,
                        Some(thumb_fill),
                        Some((thumb_outer_rim, hairline)),
                        None,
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

            let seg_el = if is_selected && !item.disabled && !is_reduced {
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
