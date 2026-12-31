//! Multi-value dropdown selector (`MultiSelect`) with grouped options, chip summary trigger,
//! and L2 macOS 27 checkable option list.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, Focusable, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_base::{Input, Selectable, input::InputState};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid};

use crate::controls::{Icon, IconName};
use crate::overlay::{Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_continuous_layer, interactive_glass_layer};

#[derive(Debug, Clone)]
pub struct MultiSelectOption {
    pub value: SharedString,
    pub label: SharedString,
    pub group: Option<SharedString>,
}

impl MultiSelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            group: None,
        }
    }

    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }
}

type MultiChangeHandler = Rc<dyn Fn(BTreeSet<SharedString>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct MultiSelect {
    id: ElementId,
    options: Vec<MultiSelectOption>,
    selected: BTreeSet<SharedString>,
    placeholder: Option<SharedString>,
    height: ControlHeight,
    max_visible_chips: usize,
    search_state: Option<Entity<InputState>>,
    on_change: Option<MultiChangeHandler>,
}

impl MultiSelect {
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = MultiSelectOption>,
        selected: BTreeSet<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().collect(),
            selected,
            placeholder: None,
            height,
            max_visible_chips: 2,
            search_state: None,
            on_change: None,
        }
    }

    /// Adds a live keyword search input at the top of the dropdown popover.
    pub fn searchable(mut self, search_state: &Entity<InputState>) -> Self {
        self.search_state = Some(search_state.clone());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(BTreeSet<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MultiSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let trigger_id = ElementId::Name(format!("{}-ms-trigger", self.id).into());
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| SharedString::from(tokens.locale.select_placeholder));

        let selected_labels: Vec<SharedString> = self
            .options
            .iter()
            .filter(|o| self.selected.contains(&o.value))
            .map(|o| o.label.clone())
            .collect();
        let max_chips = self.max_visible_chips;
        let options = self.options;
        let selected = self.selected;
        let search_state = self.search_state;
        let on_change = self.on_change;
        let id_str = format!("{}", self.id);

        let tokens_trig = tokens.clone();
        let search_focus = search_state.as_ref().map(|st| st.focus_handle(cx));
        let mut pop = Popover::new(self.id)
            .anchor(PopoverAnchor::TopLeft)
            .menu_style();
        if let Some(ref sf) = search_focus {
            pop = pop.track_focus(sf);
        }
        pop.trigger_with(move |is_open, _, _| {
                let bg = if is_open {
                    tokens_trig.glass.platter_hover_bg
                } else {
                    tokens_trig.glass.platter_bg
                };
                let mut content = div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .overflow_hidden();

                if selected_labels.is_empty() {
                    content = content.child(
                        div()
                            .text_size(metrics.text_size)
                            .text_color(tokens_trig.text.tertiary)
                            .child(placeholder),
                    );
                } else {
                    for lbl in selected_labels.iter().take(max_chips) {
                        let chip_spec = tokens_trig.corner(px(5.0));
                        content = content.child(
                            div()
                                .relative()
                                .px(px(6.0))
                                .py(px(1.5))
                                .flex_shrink_0()
                                .child(continuous_layer(
                                    chip_spec,
                                    Some(tokens_trig.control.accent_tinted_bg),
                                    Some((tokens_trig.control.accent_tinted_rim, hairline)),
                                    None,
                                ))
                                .child(
                                    div()
                                        .relative()
                                        .text_size(tokens_trig.typography.caption1)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(tokens_trig.control.accent_tinted_text)
                                        .child(lbl.clone()),
                                ),
                        );
                    }
                    if selected_labels.len() > max_chips {
                        content = content.child(
                            div()
                                .flex_shrink_0()
                                .text_size(tokens_trig.typography.caption1)
                                .text_color(tokens_trig.text.secondary)
                                .child(format!("+{}", selected_labels.len() - max_chips)),
                        );
                    }
                }

                gpui_base::Button::new(trigger_id)
                    .open(is_open)
                    .accessibility_label("Multi Select")
                    .relative()
                    .h(height)
                    .min_w(px(190.0))
                    .px(px(8.0))
                    .rounded(radius)
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .hover(|s| s)
                    .child(interactive_glass_layer(
                        spec,
                        bg,
                        bg,
                        tokens_trig.glass.platter_hover_bg,
                        tokens_trig.glass.platter_hover_bg,
                        tokens_trig.glass.platter_bottom_shade,
                        if is_open {
                            tokens_trig.control.input_border_focus
                        } else {
                            tokens_trig.glass.platter_outer_rim
                        },
                        tokens_trig.glass.platter_specular_rim,
                        tokens_trig.glass.platter_specular_fade,
                        hairline,
                        false,
                    ))
                    .child(content)
                    .child(
                        div().relative().flex_shrink_0().child(
                            Icon::new(IconName::ChevronDown)
                                .size(px(10.0))
                                .color(tokens_trig.text.tertiary),
                        ),
                    )
                    .into_any_element()
            })
            .content(move |_, window, cx| {
                if let Some(ref st) = search_state {
                    let pop_ent = cx.entity().clone();
                    let _obs = window.use_keyed_state(
                        ElementId::Name(format!("{}-ms-search-obs", id_str).into()),
                        cx,
                        |_, cx| {
                            let sub: Subscription = cx.observe(st, move |_, _, cx| {
                                pop_ent.update(cx, |_, cx| cx.notify());
                            });
                            sub
                        },
                    );
                }

                let mut col = div()
                    .w(px(230.0))
                    .p(px(5.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0));
                let row_spec = tokens.corner(px(8.0));
                let query = search_state
                    .as_ref()
                    .map(|st| st.read(cx).value().trim().to_lowercase())
                    .unwrap_or_default();

                if let Some(ref st) = search_state {
                    let s_spec = tokens.corner(px(7.0));
                    let s_focused = st.focus_handle(cx).is_focused(window);
                    let (s_bg, s_border) =
                        super::input_frame_colors(&tokens, false, s_focused, false);
                    col = col.child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(26.0))
                            .mb(px(4.0))
                            .px(px(8.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(continuous_layer(
                                s_spec,
                                Some(s_bg),
                                Some((s_border, hairline)),
                                None,
                            ))
                            .child(
                                div().relative().flex_shrink_0().child(
                                    Icon::new(IconName::Search)
                                        .size(px(12.0))
                                        .color(tokens.text.tertiary),
                                ),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.primary)
                                    .child(Input::new(st)),
                            ),
                    );
                }

                let mut list_inner = div().w_full().flex().flex_col().gap(px(2.0));
                let mut last_group: Option<SharedString> = None;
                let mut matched_count = 0usize;
                let is_dark = tokens.mode.is_dark();

                for (idx, opt) in options.iter().enumerate() {
                    if !query.is_empty() {
                        let lbl_l = opt.label.to_lowercase();
                        let grp_l = opt.group.as_deref().unwrap_or("").to_lowercase();
                        if !lbl_l.contains(&query) && !grp_l.contains(&query) {
                            continue;
                        }
                    }
                    matched_count += 1;
                    if opt.group != last_group {
                        if let Some(ref g) = opt.group {
                            list_inner = list_inner.child(
                                div()
                                    .px(px(8.0))
                                    .pt(px(4.0))
                                    .pb(px(2.0))
                                    .text_size(tokens.typography.caption1)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.tertiary)
                                    .child(g.clone()),
                            );
                        }
                        last_group = opt.group.clone();
                    }

                    let checked = selected.contains(&opt.value);
                    let val = opt.value.clone();
                    let cur_sel = selected.clone();
                    let on_ch = on_change.clone();
                    let box_spec = tokens.corner(px(4.5));
                    let (box_fill, box_rim, check_fg) = if checked {
                        if is_dark {
                            (
                                tokens.control.accent_tinted_bg,
                                tokens.control.accent_tinted_rim,
                                tokens.control.accent_tinted_text,
                            )
                        } else {
                            (
                                tokens.control.accent,
                                tokens.control.accent_active.opacity(0.20),
                                tokens.text.on_accent,
                            )
                        }
                    } else {
                        (
                            tokens.control.input_bg,
                            tokens.control.input_border,
                            gpui::transparent_black(),
                        )
                    };

                    list_inner = list_inner.child(
                        gpui_base::Button::new(ElementId::Name(
                            format!("{}-opt-{}", id_str, idx).into(),
                        ))
                        .accessibility_label(opt.label.clone())
                        .relative()
                        .w_full()
                        .h(px(26.0))
                        .flex_shrink_0()
                        .px(px(8.0))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .hover(|s| s)
                        .child(interactive_continuous_layer(
                            row_spec,
                            gpui::transparent_black(),
                            tokens.control.fill_ghost_hover,
                            false,
                            None,
                            None,
                        ))
                        .child(
                            div()
                                .relative()
                                .w(px(14.0))
                                .h(px(14.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(continuous_layer(
                                    box_spec,
                                    Some(box_fill),
                                    Some((box_rim, hairline)),
                                    None,
                                ))
                                .child(
                                    div().relative().child(if checked {
                                        Icon::new(IconName::Check)
                                            .size(px(10.0))
                                            .color(check_fg)
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(tokens.typography.body_sm)
                                .text_color(tokens.text.primary)
                                .child(opt.label.clone()),
                        )
                        .on_click(move |_, window, cx| {
                            if let Some(ref h) = on_ch {
                                let mut next = cur_sel.clone();
                                if !next.remove(&val) {
                                    next.insert(val.clone());
                                }
                                h(next, window, cx);
                            }
                        }),
                    );
                }

                if matched_count == 0 {
                    list_inner = list_inner.child(
                        div()
                            .w_full()
                            .py(px(12.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(tokens.locale.no_results),
                    );
                }

                col = col.child(
                    div()
                        .id(ElementId::Name(format!("{}-ms-scroll", id_str).into()))
                        .w_full()
                        .max_h(px(240.0))
                        .overflow_y_scroll()
                        .child(list_inner),
                );

                if !selected.is_empty()
                    && let Some(ref on_ch) = on_change
                {
                    let on_clear = on_ch.clone();
                    col = col.child(
                        div()
                            .mt(px(3.0))
                            .pt(px(4.0))
                            .border_t(hairline)
                            .border_color(tokens.border.subtle)
                            .flex()
                            .justify_end()
                            .child(
                                div()
                                    .id(ElementId::Name(format!("{}-clear", id_str).into()))
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .cursor_pointer()
                                    .text_size(tokens.typography.caption1)
                                    .text_color(tokens.control.accent_tinted_text)
                                    .child(tokens.locale.clear_text)
                                    .on_click(move |_, window, cx| {
                                        on_clear(BTreeSet::new(), window, cx);
                                    }),
                            ),
                    );
                }

                col.into_any_element()
            })
    }
}
