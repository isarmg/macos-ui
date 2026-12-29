//! Clickable `Breadcrumb` trail (with automatic middle ellipsis collapse) and `Pagination` bar.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ControlHeight, PhysicalPixelGrid};

use crate::controls::{Icon, IconName};
use crate::surface::interactive_continuous_layer;

#[derive(Debug, Clone)]
pub struct BreadcrumbItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
}

impl BreadcrumbItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

type BreadcrumbClickHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Interactive breadcrumb navigation bar with optional max-items middle collapse (`…`).
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    max_visible: Option<usize>,
    on_select: Option<BreadcrumbClickHandler>,
}

impl Breadcrumb {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = BreadcrumbItem>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            max_visible: None,
            on_select: None,
        }
    }

    /// Collapses middle items into `…` when total items exceed `max_visible` (minimum 3).
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = Some(max_visible.max(3));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let pill_spec = tokens.corner(px(6.0));
        let total = self.items.len();
        let collapsed = self.max_visible.is_some_and(|m| total > m);

        let mut row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(3.0));

        let indices: Vec<Option<usize>> = if collapsed {
            let max_v = self.max_visible.unwrap_or(4);
            let tail_count = (max_v - 2).max(1);
            let mut out = vec![Some(0), None];
            for i in (total - tail_count)..total {
                out.push(Some(i));
            }
            out
        } else {
            (0..total).map(Some).collect()
        };

        for (pos, entry) in indices.into_iter().enumerate() {
            if pos > 0 {
                row = row.child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(10.0))
                        .color(tokens.text.tertiary),
                );
            }
            match entry {
                None => {
                    row = row.child(
                        div()
                            .px(px(5.0))
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.tertiary)
                            .child("…"),
                    );
                }
                Some(idx) => {
                    let item = &self.items[idx];
                    let is_last = idx + 1 == total;
                    let on_sel = self.on_select.clone();
                    let target_id = item.id.clone();

                    let mut seg = div()
                        .id(ElementId::Name(format!("{}-bc-{}", self.id, item.id).into()))
                        .relative()
                        .px(px(6.0))
                        .py(px(2.5))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .when(!is_last && on_sel.is_some(), |el| {
                            el.cursor_pointer()
                                .hover(|s| s)
                                .child(interactive_continuous_layer(
                                    pill_spec,
                                    gpui::transparent_black(),
                                    tokens.control.fill_ghost_hover,
                                    false,
                                    None,
                                    None,
                                ))
                        })
                        .when_some(item.icon, |el, ic| {
                            el.child(
                                div().relative().child(
                                    Icon::new(ic).size(px(13.0)).color(if is_last {
                                        tokens.text.primary
                                    } else {
                                        tokens.text.secondary
                                    }),
                                ),
                            )
                        })
                        .child(
                            div()
                                .relative()
                                .text_size(tokens.typography.body_sm)
                                .font_weight(if is_last {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if is_last {
                                    tokens.text.primary
                                } else {
                                    tokens.text.secondary
                                })
                                .child(item.label.clone()),
                        );

                    if !is_last
                        && let Some(h) = on_sel
                    {
                        seg = seg.on_click(move |_, window, cx| h(target_id.clone(), window, cx));
                    }
                    row = row.child(seg);
                }
            }
        }

        row
    }
}

/// Computes compact page slots (`Some(page)` or `None` for ellipsis) for 1-indexed pagination.
pub fn pagination_slots(current: usize, total: usize) -> Vec<Option<usize>> {
    if total == 0 {
        return Vec::new();
    }
    let cur = current.clamp(1, total);
    if total <= 7 {
        return (1..=total).map(Some).collect();
    }
    let mut slots = vec![Some(1)];
    let start = cur.saturating_sub(1).max(2);
    let end = (cur + 1).min(total - 1);
    if start > 2 {
        slots.push(None);
    }
    for p in start..=end {
        slots.push(Some(p));
    }
    if end < total - 1 {
        slots.push(None);
    }
    slots.push(Some(total));
    slots
}

type PageChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Desktop page navigation bar (`Pagination`) with Prev/Next buttons and compact ellipsis windowing.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    current_page: usize,
    total_pages: usize,
    height: ControlHeight,
    on_change: Option<PageChangeHandler>,
}

impl Pagination {
    pub fn new(
        id: impl Into<ElementId>,
        current_page: usize,
        total_pages: usize,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            current_page: current_page.max(1),
            total_pages: total_pages.max(1),
            height,
            on_change: None,
        }
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();
        let h = grid.snap_even(self.height.height());
        let pill_spec = tokens.capsule_corner(h);
        let cur = self.current_page.clamp(1, self.total_pages);
        let total = self.total_pages;

        let can_prev = cur > 1;
        let can_next = cur < total;
        let on_prev = self.on_change.clone();
        let on_next = self.on_change.clone();

        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(
                div()
                    .id(ElementId::Name(format!("{}-prev", self.id).into()))
                    .relative()
                    .h(h)
                    .px(px(8.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .when(can_prev, |el| el.cursor_pointer().hover(|s| s))
                    .child(interactive_continuous_layer(
                        pill_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        !can_prev,
                        None,
                        None,
                    ))
                    .child(
                        div().relative().child(
                            Icon::new(IconName::ChevronLeft)
                                .size(px(10.0))
                                .color(if can_prev {
                                    tokens.text.secondary
                                } else {
                                    tokens.text.disabled
                                }),
                        ),
                    )
                    .child(
                        div()
                            .relative()
                            .text_size(tokens.typography.caption)
                            .text_color(if can_prev {
                                tokens.text.secondary
                            } else {
                                tokens.text.disabled
                            })
                            .child(tokens.locale.previous_page),
                    )
                    .when(can_prev, |el| {
                        el.on_click(move |_, window, cx| {
                            if let Some(ref handler) = on_prev {
                                handler(cur - 1, window, cx);
                            }
                        })
                    }),
            );

        for (slot_idx, slot) in pagination_slots(cur, total).into_iter().enumerate() {
            match slot {
                None => {
                    bar = bar.child(
                        div()
                            .w(px(22.0))
                            .h(h)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child("…"),
                    );
                }
                Some(page) => {
                    let is_cur = page == cur;
                    let (bg, rim, fg) = if is_cur {
                        if is_dark {
                            (
                                tokens.control.accent_tinted_bg,
                                Some((tokens.control.accent_tinted_rim, hairline)),
                                tokens.control.accent_tinted_text,
                            )
                        } else {
                            (tokens.control.accent, None, tokens.text.on_accent)
                        }
                    } else {
                        (gpui::transparent_black(), None, tokens.text.primary)
                    };
                    let on_ch = self.on_change.clone();

                    bar = bar.child(
                        div()
                            .id(ElementId::Name(
                                format!("{}-pg-{}-{}", self.id, slot_idx, page).into(),
                            ))
                            .relative()
                            .min_w(h)
                            .h(h)
                            .px(px(6.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s)
                            .child(interactive_continuous_layer(
                                pill_spec,
                                bg,
                                if is_cur {
                                    bg
                                } else {
                                    tokens.control.fill_ghost_hover
                                },
                                false,
                                rim,
                                None,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(if is_cur {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(fg)
                                    .child(format!("{page}")),
                            )
                            .on_click(move |_, window, cx| {
                                if let Some(ref handler) = on_ch {
                                    handler(page, window, cx);
                                }
                            }),
                    );
                }
            }
        }

        bar.child(
            div()
                .id(ElementId::Name(format!("{}-next", self.id).into()))
                .relative()
                .h(h)
                .px(px(8.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .when(can_next, |el| el.cursor_pointer().hover(|s| s))
                .child(interactive_continuous_layer(
                    pill_spec,
                    gpui::transparent_black(),
                    tokens.control.fill_ghost_hover,
                    !can_next,
                    None,
                    None,
                ))
                .child(
                    div()
                        .relative()
                        .text_size(tokens.typography.caption)
                        .text_color(if can_next {
                            tokens.text.secondary
                        } else {
                            tokens.text.disabled
                        })
                        .child(tokens.locale.next_page),
                )
                .child(
                    div().relative().child(
                        Icon::new(IconName::ChevronRight)
                            .size(px(10.0))
                            .color(if can_next {
                                tokens.text.secondary
                            } else {
                                tokens.text.disabled
                            }),
                    ),
                )
                .when(can_next, |el| {
                    el.on_click(move |_, window, cx| {
                        if let Some(ref handler) = on_next {
                            handler(cur + 1, window, cx);
                        }
                    })
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::pagination_slots;

    #[test]
    fn pagination_windowing_collapses_long_ranges_cleanly() {
        assert_eq!(pagination_slots(1, 5), vec![Some(1), Some(2), Some(3), Some(4), Some(5)]);
        assert_eq!(
            pagination_slots(1, 12),
            vec![Some(1), Some(2), None, Some(12)]
        );
        assert_eq!(
            pagination_slots(6, 12),
            vec![Some(1), None, Some(5), Some(6), Some(7), None, Some(12)]
        );
        assert_eq!(
            pagination_slots(12, 12),
            vec![Some(1), None, Some(11), Some(12)]
        );
    }
}
