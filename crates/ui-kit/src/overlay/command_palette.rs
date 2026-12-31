//! Spotlight / `Cmd+K` style `CommandPalette` floating L2 command launcher.
//!
//! Features:
//! - Automatic focus acquisition on open + focus restoration on close
//! - `OverlayStack` Escape coordination so nested overlays never conflict
//! - Live case-insensitive multi-term filtering with query-change selection reset
//! - IME-safe Enter handling, `Up`/`Down` clamped navigation, and occluding scrim.

use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, FocusHandle, Focusable, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, anchored, deferred, div, point,
    prelude::FluentBuilder, px,
};
use gpui_base::{
    Input,
    input::{InputState, MoveDown, MoveUp},
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use super::layer_stack::{OverlayGuard, OverlayStack};
use crate::chrome::OverlayScrollbar;
use crate::controls::{Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer, l2_elevated_panel};

type CommandAction = Rc<dyn Fn(&mut Window, &mut App)>;
type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct CommandItem {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub category: Option<SharedString>,
    pub keywords: SharedString,
    pub icon: Option<IconName>,
    pub shortcut: Option<SharedString>,
    pub on_run: Option<CommandAction>,
}

impl CommandItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            category: None,
            keywords: SharedString::from(""),
            icon: None,
            shortcut: None,
            on_run: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn keywords(mut self, keywords: impl Into<SharedString>) -> Self {
        self.keywords = keywords.into();
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn on_run(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_run = Some(Rc::new(handler));
        self
    }
}

/// Filters commands by case-insensitive whitespace-separated query tokens matching title,
/// subtitle, category, or keywords.
pub fn filter_commands<'a>(items: &'a [CommandItem], query: &str) -> Vec<&'a CommandItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return items.iter().collect();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    items
        .iter()
        .filter(|item| {
            let hay = format!(
                "{} {} {} {}",
                item.title.to_lowercase(),
                item.subtitle.as_deref().unwrap_or("").to_lowercase(),
                item.category.as_deref().unwrap_or("").to_lowercase(),
                item.keywords.to_lowercase()
            );
            terms.iter().all(|t| hay.contains(t))
        })
        .collect()
}

/// Steps command selection index cleanly even when filtering just shrank `count`.
pub(crate) fn step_palette_index(current: usize, count: usize, key: &str) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let clamped = current.min(count - 1);
    match key {
        "down" => Some((clamped + 1).min(count - 1)),
        "up" => Some(clamped.saturating_sub(1)),
        "home" => Some(0),
        "end" => Some(count - 1),
        _ => None,
    }
}

#[derive(Default)]
struct PaletteLifecycle {
    was_open: bool,
    previous_focus: Option<FocusHandle>,
    overlay_guard: Option<OverlayGuard>,
    last_query: String,
    selected: usize,
}

#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    open: bool,
    query_state: Entity<InputState>,
    items: Vec<CommandItem>,
    placeholder: Option<SharedString>,
    on_close: Option<CloseHandler>,
}

impl CommandPalette {
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        query_state: &Entity<InputState>,
        items: impl IntoIterator<Item = CommandItem>,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            query_state: query_state.clone(),
            items: items.into_iter().collect(),
            placeholder: None,
            on_close: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer_id: SharedString = format!("cmd-palette-{}", self.id).into();
        let life = window.use_keyed_state(
            ElementId::Name(format!("{}-cp-life", self.id).into()),
            cx,
            |_, _| PaletteLifecycle::default(),
        );
        let panel_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-cp-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        let prev_open = life.read(cx).was_open;
        if self.open && !prev_open {
            let prev_focus = window.focused(cx);
            let guard = cx
                .try_global::<OverlayStack>()
                .map(|stack| stack.acquire(layer_id.clone()));
            life.update(cx, |s, _| {
                s.was_open = true;
                s.previous_focus = prev_focus;
                s.overlay_guard = guard;
                s.selected = 0;
            });
            let input_fh = self.query_state.focus_handle(cx);
            window.focus(&input_fh, cx);
        } else if !self.open && prev_open {
            let restore = life.update(cx, |s, _| {
                s.was_open = false;
                s.selected = 0;
                s.last_query.clear();
                s.overlay_guard = None;
                s.previous_focus.take()
            });
            if let Some(pf) = restore {
                window.focus(&pf, cx);
            }
        }

        if !self.open {
            return div().into_any_element();
        }

        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();

        let query_state_ref = self.query_state.read(cx);
        let query_text = query_state_ref.value().to_string();
        let is_composing = query_state_ref.is_composing();

        if life.read(cx).last_query != query_text {
            let qt = query_text.clone();
            life.update(cx, |s, _| {
                s.last_query = qt;
                s.selected = 0;
            });
        }

        let filtered: Vec<CommandItem> = filter_commands(&self.items, &query_text)
            .into_iter()
            .cloned()
            .collect();
        let count = filtered.len();
        let active_idx = if count == 0 {
            0
        } else {
            life.read(cx).selected.min(count - 1)
        };

        let scroll_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-cp-scroll-handle", self.id).into()),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();

        let on_close_bg = self.on_close.clone();
        let on_close_key = self.on_close.clone();
        let life_key = life.clone();
        let life_up = life.clone();
        let life_down = life.clone();
        let filtered_key = filtered.clone();
        let query_for_key = self.query_state.clone();
        let esc_layer_id = layer_id;

        let row_spec = tokens.corner(px(9.0));
        let mut results_scroll = div()
            .id(ElementId::Name(format!("{}-cp-scroll", self.id).into()))
            .w_full()
            .max_h(px(320.0))
            .overflow_y_scroll()
            .track_scroll(&scroll_handle)
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(2.0));
        let mut row_child_indices: Vec<usize> = Vec::with_capacity(filtered.len());
        let mut child_cursor = 0usize;

        if filtered.is_empty() {
            results_scroll = results_scroll.child(
                div()
                    .w_full()
                    .py(px(28.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .child(Icon::new(IconName::Search).size(px(20.0)).color(tokens.text.tertiary))
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.tertiary)
                            .child(tokens.locale.no_results),
                    ),
            );
        } else {
            let mut last_cat: Option<SharedString> = None;
            for (idx, item) in filtered.iter().enumerate() {
                if item.category != last_cat {
                    if let Some(ref cat) = item.category {
                        results_scroll = results_scroll.child(
                            div()
                                .px(px(10.0))
                                .pt(px(5.0))
                                .pb(px(2.0))
                                .text_size(tokens.typography.caption1)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tokens.text.tertiary)
                                .child(cat.clone()),
                        );
                        child_cursor += 1;
                    }
                    last_cat = item.category.clone();
                }

                row_child_indices.push(child_cursor);
                child_cursor += 1;

                let is_sel = idx == active_idx;
                let bg = if is_sel {
                    tokens.control.selection_bg
                } else {
                    gpui::transparent_black()
                };
                let hover_bg = if is_sel {
                    tokens.control.selection_bg
                } else {
                    tokens.control.fill_ghost_hover
                };
                let border = if is_sel && is_dark {
                    Some((tokens.control.accent_tinted_rim, hairline))
                } else {
                    None
                };
                let title_fg = if is_sel {
                    tokens.control.selection_text
                } else {
                    tokens.text.primary
                };
                let sub_fg = if is_sel {
                    tokens.control.selection_text.opacity(0.80)
                } else {
                    tokens.text.tertiary
                };
                let on_run = item.on_run.clone();
                let on_cl = self.on_close.clone();

                results_scroll = results_scroll.child(
                    div()
                        .id(ElementId::Name(format!("{}-cmd-{}", self.id, item.id).into()))
                        .relative()
                        .w_full()
                        .px(px(10.0))
                        .py(px(7.0))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .hover(|s| s)
                        .child(interactive_continuous_layer(
                            row_spec, bg, hover_bg, false, border, None,
                        ))
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(9.0))
                                .when_some(item.icon, |el, ic| {
                                    el.child(
                                        div().flex_shrink_0().child(
                                            Icon::new(ic).size(px(15.0)).color(if is_sel {
                                                tokens.control.selection_text
                                            } else {
                                                tokens.text.secondary
                                            }),
                                        ),
                                    )
                                })
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .truncate()
                                                .text_size(tokens.typography.body)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(title_fg)
                                                .child(item.title.clone()),
                                        )
                                        .when_some(item.subtitle.clone(), |el, sub| {
                                            el.child(
                                                div()
                                                    .truncate()
                                                    .text_size(tokens.typography.caption1)
                                                    .text_color(sub_fg)
                                                    .child(sub),
                                            )
                                        }),
                                ),
                        )
                        .when_some(item.shortcut.clone(), |el, sc| {
                            let badge_spec = tokens.corner(px(5.0));
                            el.child(
                                div()
                                    .relative()
                                    .flex_shrink_0()
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .child(continuous_layer(
                                        badge_spec,
                                        Some(if is_sel {
                                            tokens.control.selection_text.opacity(0.14)
                                        } else {
                                            tokens.control.track_well
                                        }),
                                        Some((tokens.border.subtle, hairline)),
                                        None,
                                    ))
                                    .child(
                                        div()
                                            .relative()
                                            .text_size(tokens.typography.caption1)
                                            .text_color(sub_fg)
                                            .child(sc),
                                    ),
                            )
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(ref run) = on_run {
                                run(window, cx);
                            }
                            if let Some(ref cl) = on_cl {
                                cl(window, cx);
                            }
                        }),
                );
            }
        }

        let placeholder_hint = self
            .placeholder
            .unwrap_or_else(|| SharedString::from(tokens.locale.command_palette_placeholder));
        let show_placeholder = query_text.is_empty() && !is_composing;

        let scroll_up = scroll_handle.clone();
        let scroll_down = scroll_handle.clone();
        let scroll_key = scroll_handle.clone();
        let child_indices_up = row_child_indices.clone();
        let child_indices_down = row_child_indices.clone();
        let child_indices_key = row_child_indices;

        let panel_body = div()
            .id(ElementId::Name(format!("{}-cp-panel", self.id).into()))
            .track_focus(&panel_focus)
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_any_mouse_down(|_, _, cx| {
                cx.stop_propagation();
            })
            // Intercept Input's bound Up/Down actions before gpui_base::Input swallows them in single-line mode.
            .capture_action(move |_: &MoveUp, _window, cx| {
                if let Some(next) = step_palette_index(life_up.read(cx).selected, count, "up") {
                    cx.stop_propagation();
                    life_up.update(cx, |s, cx| {
                        s.selected = next;
                        cx.notify();
                    });
                    if let Some(&child_idx) = child_indices_up.get(next) {
                        scroll_up.scroll_to_item(child_idx);
                    }
                }
            })
            .capture_action(move |_: &MoveDown, _window, cx| {
                if let Some(next) = step_palette_index(life_down.read(cx).selected, count, "down") {
                    cx.stop_propagation();
                    life_down.update(cx, |s, cx| {
                        s.selected = next;
                        cx.notify();
                    });
                    if let Some(&child_idx) = child_indices_down.get(next) {
                        scroll_down.scroll_to_item(child_idx);
                    }
                }
            })
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.as_str();
                match key {
                    "escape" => {
                        let topmost = cx
                            .try_global::<OverlayStack>()
                            .is_none_or(|s| s.is_topmost(&esc_layer_id));
                        if topmost {
                            cx.stop_propagation();
                            if let Some(ref cl) = on_close_key {
                                cl(window, cx);
                            }
                        }
                    }
                    "down" | "up" | "home" | "end" => {
                        if let Some(next) = step_palette_index(life_key.read(cx).selected, count, key) {
                            cx.stop_propagation();
                            life_key.update(cx, |s, cx| {
                                s.selected = next;
                                cx.notify();
                            });
                            if let Some(&child_idx) = child_indices_key.get(next) {
                                scroll_key.scroll_to_item(child_idx);
                            }
                        }
                    }
                    "enter" => {
                        if query_for_key.read(cx).is_composing() {
                            return;
                        }
                        if let Some(item) = filtered_key.get(active_idx) {
                            cx.stop_propagation();
                            if let Some(ref run) = item.on_run {
                                run(window, cx);
                            }
                            if let Some(ref cl) = on_close_key {
                                cl(window, cx);
                            }
                        }
                    }
                    _ => {}
                }
            })
            .child(
                div()
                    .w_full()
                    .h(px(46.0))
                    .px(px(14.0))
                    .border_b(hairline)
                    .border_color(tokens.border.hairline)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div().flex_shrink_0().child(
                            Icon::new(IconName::Search)
                                .size(px(16.0))
                                .color(tokens.text.secondary),
                        ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .text_size(tokens.typography.title3)
                            .when(show_placeholder, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .flex()
                                        .items_center()
                                        .text_size(tokens.typography.body)
                                        .text_color(tokens.text.tertiary)
                                        .child(placeholder_hint),
                                )
                            })
                            .child(Input::new(&self.query_state)),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .px(px(6.0))
                            .py(px(2.0))
                            .text_size(tokens.typography.caption1)
                            .text_color(tokens.text.tertiary)
                            .child("ESC"),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .max_h(px(320.0))
                    .child(results_scroll)
                    .child(
                        OverlayScrollbar::vertical(&scroll_handle)
                            .id(ElementId::Name(format!("{}-cp-scrollbar", self.id).into())),
                    ),
            );
        let panel = l2_elevated_panel(&tokens, grid, px(18.0), panel_body)
            .w_full()
            .max_w(px(540.0));

        let viewport = window.viewport_size();
        deferred(
            anchored()
                .position(point(px(0.0), px(0.0)))
                .child(
                    div()
                        .id(ElementId::Name(format!("{}-cp-scrim", self.id).into()))
                        .w(viewport.width)
                        .h(viewport.height)
                        .occlude()
                        .bg(tokens.surface.modal_scrim)
                        .px(px(16.0))
                        .pt(px(88.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_start()
                        .on_any_mouse_down(move |_, window, cx| {
                            cx.stop_propagation();
                            if let Some(ref cl) = on_close_bg {
                                cl(window, cx);
                            }
                        })
                        .child(panel),
                ),
        )
        .with_priority(5000)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_filter_matches_title_category_and_keywords() {
        let items = vec![
            CommandItem::new("theme", "切换深色模式")
                .category("外观")
                .keywords("dark appearance"),
            CommandItem::new("export", "导出配置")
                .category("文件")
                .keywords("json save"),
        ];

        assert_eq!(filter_commands(&items, "").len(), 2);
        assert_eq!(filter_commands(&items, "dark").len(), 1);
        assert_eq!(filter_commands(&items, "文件 json").len(), 1);
        assert_eq!(filter_commands(&items, "不存在").len(), 0);
    }

    #[test]
    fn step_palette_index_clamps_immediately_after_filter_shrink() {
        // Regression test: previously `5.saturating_sub(1)` left selection visually stuck at `1`
        assert_eq!(step_palette_index(5, 2, "up"), Some(0));
        assert_eq!(step_palette_index(5, 2, "down"), Some(1));
        assert_eq!(step_palette_index(0, 0, "down"), None);
    }
}
