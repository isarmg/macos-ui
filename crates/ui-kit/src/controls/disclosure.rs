//! Apple macOS 27 `Disclosure` expandable group and inline `DisclosureTriangle`
//! (`Disclosure Controls` page) with GPU vector chevrons, G⁴ continuous hover pills,
//! and restrained reveal motion.

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::Selectable;
use ui_theme::{ActiveThemeExt, ControlHeight, MotionCurve, PhysicalPixelGrid};

use crate::controls::{Icon, IconName, IconWeight};
use crate::focus::apply_focus_ring;
use crate::surface::{interactive_continuous_layer, interactive_glass_layer};

type ToggleHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

/// Apple macOS 27 bordered `DisclosureButton` (`Disclosure Controls` → `Disclosure Buttons`).
///
/// A square or pill Liquid Glass push button displaying an up/down chevron (`⌄` / `⌃`) used
/// beside Save Dialog filename fields or expandable inspector panes.
#[derive(IntoElement)]
pub struct DisclosureButton {
    id: ElementId,
    expanded: bool,
    height: ControlHeight,
    label: Option<SharedString>,
    disabled: bool,
    on_toggle: Option<ToggleHandler>,
}

impl DisclosureButton {
    pub fn new(id: impl Into<ElementId>, expanded: bool, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            expanded,
            height,
            label: None,
            disabled: false,
            on_toggle: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for DisclosureButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let focus_tokens = tokens.clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let height = grid.snap_even(self.height.height());
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let expanded = self.expanded;
        let next_state = !expanded;
        let disabled = self.disabled;
        let fg = if disabled {
            tokens.text.disabled
        } else {
            tokens.text.primary
        };
        let has_label = self.label.is_some();
        let icon_name = if expanded {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        };
        let a11y = self
            .label
            .clone()
            .unwrap_or_else(|| if expanded { "Hide details".into() } else { "Show details".into() });

        let mut btn = gpui_base::Button::new(self.id)
            .disabled(disabled)
            .open(expanded)
            .accessibility_label(a11y)
            .relative()
            .h(height)
            .when(!has_label, |s| s.w(height).flex_shrink_0())
            .when(has_label, |s| s.px(px(10.0)))
            .rounded(radius)
            .when(!disabled, |s| s.shadow(tokens.glass.platter_shadow.clone()))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .when(!disabled, |s| s.cursor_pointer().hover(|h| h))
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(if disabled {
                interactive_continuous_layer(
                    spec,
                    tokens.control.input_bg_disabled,
                    tokens.control.input_bg_disabled,
                    true,
                    Some((tokens.border.subtle, hairline)),
                    None,
                )
            } else {
                interactive_glass_layer(
                    spec,
                    tokens.glass.platter_bg,
                    tokens.glass.platter_bg,
                    tokens.glass.platter_hover_bg,
                    tokens.glass.platter_hover_bg,
                    tokens.glass.platter_bottom_shade,
                    tokens.glass.platter_outer_rim,
                    tokens.glass.platter_specular_rim,
                    tokens.glass.platter_specular_fade,
                    hairline,
                    false,
                )
            })
            .when_some(self.label, |row, label| {
                row.child(
                    div()
                        .relative()
                        .text_size(self.height.font_size())
                        .text_color(fg)
                        .child(label),
                )
            })
            .child(
                Icon::new(icon_name)
                    .size(px((f32::from(height) * 0.44).clamp(9.0, 14.0)))
                    .weight(IconWeight::Medium)
                    .color(fg),
            );

        if let Some(handler) = self.on_toggle {
            btn = btn.on_click(move |ev, window, cx| handler(next_state, ev, window, cx));
        }

        btn
    }
}

/// Compact inline macOS disclosure triangle (`▸` / `▾`, `Disclosure Controls` page) with optional
/// inline label for outlines, inspector headers, and table sub-rows.
#[derive(IntoElement)]
pub struct DisclosureTriangle {
    id: ElementId,
    expanded: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_toggle: Option<ToggleHandler>,
}

impl DisclosureTriangle {
    pub fn new(id: impl Into<ElementId>, expanded: bool) -> Self {
        Self {
            id: id.into(),
            expanded,
            label: None,
            disabled: false,
            on_toggle: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for DisclosureTriangle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let focus_tokens = tokens.clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let expanded = self.expanded;
        let next_state = !expanded;
        let disabled = self.disabled;
        let fg = if disabled {
            tokens.text.disabled
        } else {
            tokens.text.secondary
        };
        let label_fg = if disabled {
            tokens.text.disabled
        } else {
            tokens.text.primary
        };
        let icon_name = if expanded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let pill_r = px(5.0);
        let pill_spec = tokens.corner(pill_r);
        let has_label = self.label.is_some();
        let h = grid.snap_even(px(20.0));
        let a11y = self
            .label
            .clone()
            .unwrap_or_else(|| if expanded { "Collapse".into() } else { "Expand".into() });

        let mut btn = gpui_base::Button::new(self.id)
            .disabled(disabled)
            .open(expanded)
            .accessibility_label(a11y)
            .relative()
            .h(h)
            .when(!has_label, |s| s.w(h))
            .when(has_label, |s| s.px(px(5.0)))
            .rounded(pill_r)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(5.0))
            .when(!disabled, |s| s.cursor_pointer().hover(|h| h))
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(interactive_continuous_layer(
                pill_spec,
                gpui::transparent_black(),
                tokens.control.fill_ghost_hover,
                disabled,
                None,
                None,
            ))
            .child(
                Icon::new(icon_name)
                    .size(px(11.0))
                    .weight(IconWeight::Medium)
                    .color(fg),
            )
            .when_some(self.label, |row, label| {
                row.child(
                    div()
                        .relative()
                        .text_size(tokens.typography.body_sm)
                        .text_color(label_fg)
                        .child(label),
                )
            });

        if let Some(handler) = self.on_toggle {
            btn = btn.on_click(move |ev, window, cx| handler(next_state, ev, window, cx));
        }

        btn
    }
}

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
        let header_r = self.height.radius(&tokens.radius);
        let header_spec = tokens.corner(header_r);
        let toggle_state = window.use_keyed_state(
            ElementId::Name(format!("{}-expanded-state", self.id).into()),
            cx,
            |_, _| (expanded, 0u64),
        );
        let toggle_gen = toggle_state.update(cx, |slot, _| {
            if slot.0 != expanded {
                slot.0 = expanded;
                slot.1 = slot.1.wrapping_add(1);
            }
            slot.1
        });
        let body_anim_id = ElementId::Name(format!("{}-body-anim-{}", self.id, toggle_gen).into());

        let chevron = Icon::new(if expanded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        })
        .size(grid.snap(self.height.height() * 0.48))
        .weight(IconWeight::Medium)
        .color(chevron_color);

        let header_h = grid.snap(self.height.height());
        let mut header = gpui_base::Button::new(self.id)
            .open(expanded)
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

                if tokens.motion.reduced || toggle_gen == 0 {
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
