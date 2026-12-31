//! Reusable Apple macOS 27 `NSMenu` content primitives (`MenuList`, `MenuItem`, `MenuEntry`).
//!
//! Enforces Apple HIG menu anatomy:
//! - `5px` menu inset + concentric `R = menu - 5px = 9px` G⁴ row highlights
//! - Mandatory `14px` left indicator gutter (`✓` checked or `−` mixed state painted via GPU vector
//!   `PathBuilder`, automatically inverting to `on_accent` white when hovered or keyboard-selected)
//! - Nested submenus (`MenuItem::submenu(...)`) with trailing chevron, hover/keyboard open, and
//!   automatic viewport edge-collision flipping via `gpui_base::Popup`
//! - Optional `.max_height(...)` scrollable long menus with macOS overlay scrollbar & top/bottom
//!   overflow hint chevrons.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, ElementId, FocusHandle, FontWeight, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels, RenderOnce, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::chrome::OverlayScrollbar;
use crate::controls::{Icon, IconName, IconWeight};
use crate::surface::l2_elevated_panel;

type MenuAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Apple macOS 27 menu item check/mixed state (`NSMenuItem.StateValue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuItemState {
    #[default]
    Off,
    Checked,
    Mixed,
}

pub enum MenuEntry {
    Item(MenuItem),
    /// Apple macOS 27 non-interactive section title (`Menus/Dark/Regular/Header`).
    Header(SharedString),
    Separator,
}

pub struct MenuItem {
    pub id: ElementId,
    pub label: SharedString,
    pub state: MenuItemState,
    pub shortcut: Option<SharedString>,
    pub leading_icon: Option<AnyElement>,
    pub submenu: Option<Vec<MenuEntry>>,
    pub destructive: bool,
    pub disabled: bool,
    pub on_select: Option<MenuAction>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: MenuItemState::Off,
            shortcut: None,
            leading_icon: None,
            submenu: None,
            destructive: false,
            disabled: false,
            on_select: None,
        }
    }

    /// Creates a submenu parent row (`▸`) opening nested [`MenuEntry`] items on hover or click.
    pub fn submenu(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entries: Vec<MenuEntry>,
    ) -> Self {
        Self::new(id, label).submenu_entries(entries)
    }

    pub fn submenu_entries(mut self, entries: Vec<MenuEntry>) -> Self {
        self.submenu = Some(entries);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            MenuItemState::Checked
        } else {
            MenuItemState::Off
        };
        self
    }

    /// Sets macOS mixed (`−`) indicator state in the 14px left gutter.
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.state = if mixed {
            MenuItemState::Mixed
        } else {
            MenuItemState::Off
        };
        self
    }

    pub fn state(mut self, state: MenuItemState) -> Self {
        self.state = state;
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_icon = Some(icon.into_any_element());
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

#[derive(IntoElement)]
pub struct MenuList {
    entries: Vec<MenuEntry>,
    min_width: Pixels,
    max_height: Option<Pixels>,
    navigation: Option<(ElementId, FocusHandle)>,
    on_close_submenu: Option<MenuAction>,
}

impl Default for MenuList {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuList {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            min_width: px(180.0),
            max_height: None,
            navigation: None,
            on_close_submenu: None,
        }
    }

    fn on_close_submenu(mut self, handler: MenuAction) -> Self {
        self.on_close_submenu = Some(handler);
        self
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    /// Caps the menu height for long scrolling menus, showing top/bottom macOS scroll chevron
    /// indicators and an overlay scrollbar.
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Enable roving keyboard selection. Pair with Popover::track_focus using
    /// the same handle; Up/Down wrap, Home/End jump, Right opens submenu, Left closes submenu,
    /// and Enter/Space activate only the highlighted enabled action.
    pub fn keyboard_navigation(mut self, id: impl Into<ElementId>, focus: &FocusHandle) -> Self {
        self.navigation = Some((id.into(), focus.clone()));
        self
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        self.entries.extend(entries);
        self
    }

    /// Inserts an official macOS 27 menu section header (skipped by keyboard navigation).
    pub fn header(mut self, title: impl Into<SharedString>) -> Self {
        self.entries.push(MenuEntry::Header(title.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }
}

impl RenderOnce for MenuList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let item_r = tokens.radius.menu_item(px(5.0));
        let item_spec = tokens.corner(item_r);
        let ctl_scale = 1.0 + (tokens.typography.scale.factor() - 1.0) * 0.75;
        let row_h = grid.snap_even(px(22.0 * ctl_scale));

        let first_item_id = self.entries.iter().find_map(|entry| match entry {
            MenuEntry::Item(it) => Some(format!("{}", it.id)),
            _ => None,
        });
        let nav_scope = self
            .navigation
            .as_ref()
            .map(|(id, _)| format!("{id}"))
            .unwrap_or_else(|| match first_item_id {
                Some(first) => format!("menu-{first}-{}", self.entries.len()),
                None => format!("menu-{}", self.entries.len()),
            });

        let open_submenu_state = window.use_keyed_state(
            ElementId::Name(format!("{nav_scope}-open-submenu").into()),
            cx,
            |_, _| None::<usize>,
        );
        let active_submenu = *open_submenu_state.read(cx);
        let submenu_focuses: Vec<(usize, FocusHandle)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| match entry {
                MenuEntry::Item(item) if item.submenu.is_some() => {
                    let fh = window
                        .use_keyed_state(
                            ElementId::Name(format!("{nav_scope}-{}-sub-focus", item.id).into()),
                            cx,
                            |_, cx| cx.focus_handle(),
                        )
                        .read(cx)
                        .clone();
                    Some((i, fh))
                }
                _ => None,
            })
            .collect();
        let any_submenu_focused = submenu_focuses
            .iter()
            .any(|(_, fh)| fh.is_focused(window));

        let navigation = self.navigation.map(|(id, focus)| {
            let selection = window.use_keyed_state(id.clone(), cx, |_, _| None::<usize>);
            // Clear any stale highlight from a previous open session once focus leaves this menu tree.
            if !focus.is_focused(window) && !any_submenu_focused {
                if selection.read(cx).is_some() {
                    selection.update(cx, |s, _| *s = None);
                }
                if open_submenu_state.read(cx).is_some() {
                    open_submenu_state.update(cx, |s, _| *s = None);
                }
            }
            (focus, selection)
        });
        let parent_focus_for_sub = navigation.as_ref().map(|(f, _)| f.clone());
        let highlighted = navigation.as_ref().and_then(|(_, state)| *state.read(cx));
        let click_clear_selection = navigation.as_ref().map(|(_, state)| state.clone());
        let hover_clear_selection = navigation.as_ref().map(|(_, state)| state.clone());

        let scroll_handle_opt = self.max_height.map(|_| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{nav_scope}-scroll-handle").into()),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone()
        });

        let navigable: Vec<(usize, Option<MenuAction>, bool)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| match entry {
                MenuEntry::Item(item)
                    if !item.disabled && (item.on_select.is_some() || item.submenu.is_some()) =>
                {
                    Some((i, item.on_select.clone(), item.submenu.is_some()))
                }
                _ => None,
            })
            .collect();

        let mut col = div()
            .min_w(self.min_width)
            .p(px(5.0))
            .flex()
            .flex_col()
            .gap(px(1.0));

        if let Some((focus, selection)) = navigation {
            let sub_for_keys = open_submenu_state.clone();
            let sub_focuses_key = submenu_focuses.clone();
            let on_close_sub_key = self.on_close_submenu;
            let scroll_for_keys = scroll_handle_opt.clone();
            col = col.track_focus(&focus).on_key_down(
                move |event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App| {
                    if !focus.is_focused(window) {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    if !matches!(
                        key,
                        "up" | "down" | "home" | "end" | "enter" | "space" | "right" | "left" | "escape"
                    ) {
                        return;
                    }
                    if key == "escape" {
                        if let Some(ref close_sub) = on_close_sub_key {
                            window.prevent_default();
                            cx.stop_propagation();
                            close_sub(window, cx);
                        }
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    if navigable.is_empty() {
                        return;
                    }
                    let current = *selection.read(cx);
                    let position =
                        current.and_then(|index| navigable.iter().position(|(i, _, _)| *i == index));

                    match key {
                        "left" => {
                            if sub_for_keys.read(cx).is_some() {
                                sub_for_keys.update(cx, |s, cx| {
                                    *s = None;
                                    cx.notify();
                                });
                                window.refresh();
                            } else if let Some(ref close_sub) = on_close_sub_key {
                                close_sub(window, cx);
                            }
                            return;
                        }
                        "right" => {
                            if let Some(pos) = position
                                && navigable[pos].2
                            {
                                let idx = navigable[pos].0;
                                sub_for_keys.update(cx, |s, cx| {
                                    *s = Some(idx);
                                    cx.notify();
                                });
                                if let Some((_, sub_fh)) =
                                    sub_focuses_key.iter().find(|(i, _)| *i == idx)
                                {
                                    window.focus(sub_fh, cx);
                                }
                                window.refresh();
                            }
                            return;
                        }
                        "enter" | "space" => {
                            if let Some(pos) = position {
                                let (idx, ref handler, has_sub) = navigable[pos];
                                if has_sub {
                                    sub_for_keys.update(cx, |s, cx| {
                                        *s = Some(idx);
                                        cx.notify();
                                    });
                                    if let Some((_, sub_fh)) =
                                        sub_focuses_key.iter().find(|(i, _)| *i == idx)
                                    {
                                        window.focus(sub_fh, cx);
                                    }
                                    window.refresh();
                                } else if let Some(action) = handler {
                                    selection.update(cx, |s, _| *s = None);
                                    sub_for_keys.update(cx, |s, _| *s = None);
                                    action(window, cx);
                                }
                            }
                            return;
                        }
                        _ => {}
                    }

                    let next = match key {
                        "home" => 0,
                        "end" => navigable.len() - 1,
                        "up" => position.map_or(navigable.len() - 1, |n| {
                            if n == 0 {
                                navigable.len() - 1
                            } else {
                                n - 1
                            }
                        }),
                        _ => position.map_or(0, |n| (n + 1) % navigable.len()),
                    };
                    let next_row = navigable[next].0;
                    selection.update(cx, |s, cx| {
                        *s = Some(next_row);
                        cx.notify();
                    });
                    if let Some(ref sh) = scroll_for_keys {
                        sh.scroll_to_item(next_row);
                    }
                    sub_for_keys.update(cx, |s, cx| {
                        if *s != Some(next_row) {
                            *s = None;
                            cx.notify();
                        }
                    });
                    window.refresh();
                },
            );
        }

        for (index, entry) in self.entries.into_iter().enumerate() {
            match entry {
                MenuEntry::Header(title) => {
                    col = col.child(
                        div()
                            .px(px(10.0))
                            .pt(px(5.0))
                            .pb(px(3.0))
                            .text_size(tokens.typography.caption)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens.text.tertiary)
                            .child(title),
                    );
                }
                MenuEntry::Separator => {
                    col = col.child(
                        div()
                            .my(px(4.0))
                            .mx(px(8.0))
                            .h(hairline)
                            .bg(tokens.border.hairline),
                    );
                }
                MenuEntry::Item(item) => {
                    let is_dark = tokens.mode.is_dark();
                    let (accent, accent_rim, on_accent) = if is_dark {
                        if item.destructive {
                            (
                                tokens.control.destructive_tinted_bg,
                                Some((tokens.control.destructive_tinted_rim, hairline)),
                                tokens.destructive_ink(),
                            )
                        } else {
                            (
                                tokens.control.accent_tinted_bg,
                                Some((tokens.control.accent_tinted_rim, hairline)),
                                tokens.control.accent_tinted_text,
                            )
                        }
                    } else if item.destructive {
                        (tokens.control.destructive, None, tokens.text.on_accent)
                    } else {
                        (tokens.control.accent, None, tokens.text.on_accent)
                    };
                    let base_fg = if item.disabled {
                        tokens.text.disabled
                    } else if item.destructive {
                        tokens.destructive_ink()
                    } else {
                        tokens.text.primary
                    };
                    let has_submenu = item.submenu.is_some();
                    let submenu_open = has_submenu && active_submenu == Some(index) && !item.disabled;
                    let keyboard_selected = (highlighted == Some(index) || submenu_open) && !item.disabled;
                    let item_state = item.state;
                    let disabled = item.disabled;
                    let row_hitbox: Rc<RefCell<Option<Hitbox>>> = Rc::new(RefCell::new(None));
                    let hitbox_capture = row_hitbox.clone();
                    let hitbox_for_bg = row_hitbox.clone();
                    let hitbox_for_tick = row_hitbox.clone();
                    let hitbox_for_chevron = row_hitbox;
                    let sub_state_hover = open_submenu_state.clone();
                    let sub_state_click = open_submenu_state.clone();
                    let item_id = item.id.clone();

                    let mut row = gpui_base::Button::new(item.id)
                        .focusable(false)
                        .role(gpui::Role::MenuItem)
                        .accessibility_label(item.label.clone())
                        .disabled(item.disabled)
                        .relative()
                        .h(row_h)
                        .px(px(6.0))
                        .rounded(item_r)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .text_size(tokens.typography.body_sm)
                        .line_height(gpui::relative(1.0))
                        .text_color(if keyboard_selected { on_accent } else { base_fg })
                        .font_weight(if item_state != MenuItemState::Off {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .when(!disabled, |el| {
                            let clear_on_hover = hover_clear_selection.clone();
                            el.cursor_pointer()
                                .hover(move |s| s.text_color(on_accent))
                                .on_hover(move |&hovered, window, cx| {
                                    if hovered {
                                        if let Some(ref sel) = clear_on_hover
                                            && sel.read(cx).is_some()
                                        {
                                            sel.update(cx, |s, cx| {
                                                *s = None;
                                                cx.notify();
                                            });
                                        }
                                        let target_sub = if has_submenu { Some(index) } else { None };
                                        if *sub_state_hover.read(cx) != target_sub {
                                            sub_state_hover.update(cx, |s, cx| {
                                                *s = target_sub;
                                                cx.notify();
                                            });
                                            window.refresh();
                                        }
                                    }
                                })
                        })
                        .child(
                            canvas(
                                move |bounds, window, _| {
                                    let hb = if disabled {
                                        None
                                    } else {
                                        Some(window.insert_hitbox(bounds, HitboxBehavior::Normal))
                                    };
                                    *hitbox_capture.borrow_mut() = hb;
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), window, _| {
                                    let row_hovered = !disabled
                                        && hitbox_for_bg
                                            .borrow()
                                            .as_ref()
                                            .is_some_and(|hb| hb.is_hovered(window));
                                    if row_hovered || keyboard_selected {
                                        if accent.a > 0.001
                                            && let Some(path) = item_spec.build_fill_path(bounds)
                                        {
                                            window.paint_path(path, accent);
                                        }
                                        if let Some((rim_col, sw)) = accent_rim
                                            && rim_col.a > 0.001
                                            && let Some(path) =
                                                item_spec.build_stroke_path(bounds, sw)
                                        {
                                            window.paint_path(path, rim_col);
                                        }
                                    }
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                // Mandatory 14px left indicator gutter (✓ checked or − mixed)
                                .child(
                                    div()
                                        .w(px(14.0))
                                        .h(px(14.0))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(item_state != MenuItemState::Off, |g| {
                                            g.child(
                                                canvas(
                                                    |_, _, _| (),
                                                    move |bounds, (), window, _| {
                                                        let row_hovered = !disabled
                                                            && hitbox_for_tick
                                                                .borrow()
                                                                .as_ref()
                                                                .is_some_and(|hb| hb.is_hovered(window));
                                                        let color = if row_hovered || keyboard_selected {
                                                            on_accent
                                                        } else {
                                                            base_fg
                                                        };
                                                        let ox = f32::from(bounds.origin.x);
                                                        let oy = f32::from(bounds.origin.y);
                                                        let w = f32::from(bounds.size.width);
                                                        let h = f32::from(bounds.size.height);
                                                        match item_state {
                                                            MenuItemState::Checked => {
                                                                crate::controls::icon::paint_rounded_checkmark(
                                                                    window,
                                                                    (ox + w * 0.17, oy + h * 0.54),
                                                                    (ox + w * 0.42, oy + h * 0.77),
                                                                    (ox + w * 0.83, oy + h * 0.25),
                                                                    1.75,
                                                                    color,
                                                                );
                                                            }
                                                            MenuItemState::Mixed => {
                                                                let mut pb = PathBuilder::stroke(px(1.65));
                                                                pb.move_to(point(
                                                                    px(ox + w * 0.18),
                                                                    px(oy + h * 0.50),
                                                                ));
                                                                pb.line_to(point(
                                                                    px(ox + w * 0.82),
                                                                    px(oy + h * 0.50),
                                                                ));
                                                                if let Ok(path) = pb.build() {
                                                                    window.paint_path(path, color);
                                                                }
                                                            }
                                                            MenuItemState::Off => {}
                                                        }
                                                    },
                                                )
                                                .w(px(10.0))
                                                .h(px(10.0)),
                                            )
                                        }),
                                )
                                .when_some(item.leading_icon, |el, icon| {
                                    el.child(div().flex_shrink_0().child(icon))
                                })
                                .child(div().flex_1().min_w_0().truncate().child(item.label)),
                        )
                        .when_some(item.shortcut, |el, sc| {
                            el.child(
                                div()
                                    .relative()
                                    .opacity(0.68)
                                    .text_size(tokens.typography.footnote)
                                    .line_height(gpui::relative(1.0))
                                    .child(sc),
                            )
                        })
                        .when(has_submenu, |el| {
                            el.child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        let row_hovered = !disabled
                                            && hitbox_for_chevron
                                                .borrow()
                                                .as_ref()
                                                .is_some_and(|hb| hb.is_hovered(window));
                                        let color = if row_hovered || keyboard_selected {
                                            on_accent
                                        } else {
                                            base_fg.opacity(0.65)
                                        };
                                        let ox = f32::from(bounds.origin.x);
                                        let oy = f32::from(bounds.origin.y);
                                        let w = f32::from(bounds.size.width);
                                        let h = f32::from(bounds.size.height);
                                        let mut pb = PathBuilder::stroke(px(1.5));
                                        pb.move_to(point(px(ox + w * 0.30), px(oy + h * 0.20)));
                                        pb.line_to(point(px(ox + w * 0.68), px(oy + h * 0.50)));
                                        pb.line_to(point(px(ox + w * 0.30), px(oy + h * 0.80)));
                                        if let Ok(path) = pb.build() {
                                            window.paint_path(path, color);
                                        }
                                    },
                                )
                                .relative()
                                .w(px(10.0))
                                .h(px(10.0))
                                .flex_shrink_0(),
                            )
                        });

                    if !disabled {
                        if has_submenu {
                            row = row.on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                sub_state_click.update(cx, |s, cx| {
                                    *s = if *s == Some(index) { None } else { Some(index) };
                                    cx.notify();
                                });
                                window.refresh();
                            });
                        } else if let Some(on_select) = item.on_select {
                            let clear_sel = click_clear_selection.clone();
                            row = row.on_click(move |_, window, cx| {
                                if let Some(ref sel) = clear_sel {
                                    sel.update(cx, |s, _| *s = None);
                                }
                                sub_state_click.update(cx, |s, _| *s = None);
                                on_select(window, cx);
                            });
                        }
                    }

                    if let Some(sub_entries) = item.submenu {
                        let mut sub_tokens = tokens.clone();
                        sub_tokens.surface.l2_elevated.a = 1.0;
                        let popup_id = ElementId::Name(format!("{item_id}-submenu-popup").into());
                        let mut popup = gpui_base::Popup::new(popup_id, row)
                            .anchor(Anchor::LeftCenter)
                            .offset(px(4.0));
                        if submenu_open {
                            let mut sub_list = MenuList::new()
                                .min_width(px(164.0))
                                .entries(sub_entries);
                            if let Some((_, sub_fh)) =
                                submenu_focuses.iter().find(|(i, _)| *i == index)
                            {
                                let sub_nav_id =
                                    ElementId::Name(format!("{nav_scope}-{item_id}-sub-nav").into());
                                let close_sub_state = open_submenu_state.clone();
                                let restore_parent = parent_focus_for_sub.clone();
                                sub_list = sub_list
                                    .keyboard_navigation(sub_nav_id, sub_fh)
                                    .on_close_submenu(Rc::new(move |window, cx| {
                                        close_sub_state.update(cx, |s, cx| {
                                            *s = None;
                                            cx.notify();
                                        });
                                        if let Some(ref pf) = restore_parent {
                                            window.focus(pf, cx);
                                        }
                                        window.refresh();
                                    }));
                            }
                            popup = popup.content(l2_elevated_panel(
                                &sub_tokens,
                                grid,
                                sub_tokens.radius.menu,
                                sub_list,
                            ));
                        }
                        col = col.child(popup);
                    } else {
                        col = col.child(row);
                    }
                }
            }
        }

        if let (Some(max_h), Some(scroll_handle)) = (self.max_height, scroll_handle_opt) {
            let offset_y = f32::from(scroll_handle.offset().y);
            let max_y = f32::from(scroll_handle.max_offset().y);
            let show_up = offset_y < -1.0;
            let show_down = max_y > 1.0 && (-offset_y) < (max_y - 1.0);
            let hint_color = tokens.text.tertiary;

            div()
                .relative()
                .flex()
                .flex_col()
                .when(show_up, |this| {
                    this.child(
                        div()
                            .w_full()
                            .h(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_b(hairline)
                            .border_color(tokens.border.hairline)
                            .child(
                                Icon::new(IconName::ChevronUp)
                                    .size(px(10.0))
                                    .weight(IconWeight::Medium)
                                    .color(hint_color),
                            ),
                    )
                })
                .child(
                    div()
                        .relative()
                        .max_h(max_h)
                        .overflow_hidden()
                        .child(
                            div()
                                .id(ElementId::Name(format!("{nav_scope}-scroll-viewport").into()))
                                .max_h(max_h)
                                .overflow_y_scroll()
                                .track_scroll(&scroll_handle)
                                .child(col),
                        )
                        .child(
                            OverlayScrollbar::vertical(&scroll_handle)
                                .id(ElementId::Name(format!("{nav_scope}-scrollbar").into())),
                        ),
                )
                .when(show_down, |this| {
                    this.child(
                        div()
                            .w_full()
                            .h(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_t(hairline)
                            .border_color(tokens.border.hairline)
                            .child(
                                Icon::new(IconName::ChevronDown)
                                    .size(px(10.0))
                                    .weight(IconWeight::Medium)
                                    .color(hint_color),
                            ),
                    )
                })
                .into_any_element()
        } else {
            col.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_item_states_and_submenu_builders_work() {
        let checked = MenuItem::new("a", "Sort by Date").checked(true);
        assert_eq!(checked.state, MenuItemState::Checked);

        let mixed = MenuItem::new("b", "Show Grid").mixed(true);
        assert_eq!(mixed.state, MenuItemState::Mixed);

        let sub = MenuItem::submenu(
            "c",
            "Export As",
            vec![MenuEntry::Item(MenuItem::new("c1", "PNG"))],
        );
        assert_eq!(sub.submenu.as_ref().map(Vec::len), Some(1));
    }
}
