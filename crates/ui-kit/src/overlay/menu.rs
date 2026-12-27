//! Reusable Apple macOS 27 `NSMenu` content primitives (`MenuList`, `MenuItem`, `MenuEntry`).
//!
//! Enforces Apple HIG menu anatomy:
//! - `5px` menu inset + concentric `R = menu - 5px = 9px` G⁴ row highlights
//! - Mandatory `14px` left checkmark gutter (`✓` painted via GPU vector `PathBuilder`,
//!   automatically inverting to `on_accent` white when the row is hovered!)
//! - Optional leading icon column, right-aligned shortcut hint (`⌘O`, `⌥⌘C`), destructive red rows,
//!   and physical-pixel hairline dividers.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathBuilder, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::interactive_continuous_layer;

type MenuAction = Rc<dyn Fn(&mut Window, &mut App)>;

pub enum MenuEntry {
    Item(MenuItem),
    Separator,
}

pub struct MenuItem {
    pub id: ElementId,
    pub label: SharedString,
    pub checked: bool,
    pub shortcut: Option<SharedString>,
    pub leading_icon: Option<AnyElement>,
    pub destructive: bool,
    pub disabled: bool,
    pub on_select: Option<MenuAction>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            shortcut: None,
            leading_icon: None,
            destructive: false,
            disabled: false,
            on_select: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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
    navigation: Option<(ElementId, FocusHandle)>,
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
            navigation: None,
        }
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    /// Enable roving keyboard selection. Pair with Popover::track_focus using
    /// the same handle; Up/Down wrap, Home/End jump, and Enter/Space activate
    /// only the highlighted enabled action. No initial implicit activation.
    pub fn keyboard_navigation(mut self, id: impl Into<ElementId>, focus: &FocusHandle) -> Self {
        self.navigation = Some((id.into(), focus.clone()));
        self
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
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

        let navigation = self.navigation.map(|(id, focus)| {
            let selection = window.use_keyed_state(id.clone(), cx, |_, _| None::<usize>);
            (focus, selection)
        });
        let highlighted = navigation.as_ref().and_then(|(_, state)| *state.read(cx));
        let actions: Vec<_> = self.entries.iter().enumerate().filter_map(|(i, entry)| {
            match entry {
                MenuEntry::Item(item) if !item.disabled => item.on_select.clone().map(|handler| (i, handler)),
                _ => None,
            }
        }).collect();

        let mut col = div()
            .min_w(self.min_width)
            .p(px(5.0))
            .flex()
            .flex_col()
            .gap(px(1.0));

        if let Some((focus, selection)) = navigation {
            col = col.track_focus(&focus).on_key_down(move |event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut App| {
                if !focus.is_focused(window) { return; }
                let key = event.keystroke.key.as_str();
                if !matches!(key, "up" | "down" | "home" | "end" | "enter" | "space") {
                    return;
                }
                // Claim navigation and activation; never hand Enter to an
                // outer dialog or let the popup trigger handle it.
                window.prevent_default();
                cx.stop_propagation();
                if actions.is_empty() { return; }
                let current = *selection.read(cx);
                let position = current.and_then(|index| actions.iter().position(|(i, _)| *i == index));
                if matches!(key, "enter" | "space") {
                    if let Some(position) = position { (actions[position].1)(window, cx); }
                    return;
                }
                let next = match key {
                    "home" => 0,
                    "end" => actions.len() - 1,
                    "up" => position.map_or(actions.len() - 1, |n| if n == 0 { actions.len() - 1 } else { n - 1 }),
                    _ => position.map_or(0, |n| (n + 1) % actions.len()),
                };
                selection.update(cx, |s, cx| { *s = Some(actions[next].0); cx.notify(); });
                window.refresh();
            });
        }

        for (index, entry) in self.entries.into_iter().enumerate() {
            match entry {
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
                    let accent = if item.destructive {
                        tokens.control.destructive
                    } else {
                        tokens.control.accent
                    };
                    let on_accent = tokens.text.on_accent;
                    let base_fg = if item.disabled {
                        tokens.text.disabled
                    } else if item.destructive {
                        tokens.destructive_ink()
                    } else {
                        tokens.text.primary
                    };
                    let shortcut_fg = if item.disabled {
                        tokens.text.disabled
                    } else if item.destructive {
                        tokens.destructive_ink()
                    } else {
                        tokens.text.tertiary
                    };
                    let keyboard_selected = highlighted == Some(index) && !item.disabled;
                    let checked = item.checked;
                    let disabled = item.disabled;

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
                        .font_weight(if checked {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .when(!disabled, |el| {
                            el.cursor_pointer().hover(move |s| s.text_color(on_accent))
                        })
                        .child(interactive_continuous_layer(
                            item_spec,
                            if keyboard_selected { accent } else { gpui::transparent_black() },
                            accent,
                            disabled,
                            None,
                            None,
                        ))
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                // Mandatory 14px left checkmark gutter with hover-inverting GPU tick
                                .child(
                                    div()
                                        .w(px(14.0))
                                        .h(px(14.0))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(checked, |g| {
                                            g.child(
                                                canvas(
                                                    |_, _, _| (),
                                                    move |bounds, (), window, _| {
                                                        // Expand hit check horizontally across row band
                                                        let mouse = window.mouse_position();
                                                        let row_hovered = !disabled
                                                            && mouse.y >= bounds.top() - px(5.0)
                                                            && mouse.y <= bounds.bottom() + px(5.0)
                                                            && mouse.x >= bounds.left() - px(10.0)
                                                            && mouse.x <= bounds.left() + px(220.0);
                                                        let color = if row_hovered || keyboard_selected {
                                                            on_accent
                                                        } else {
                                                            base_fg
                                                        };
                                                        let ox = f32::from(bounds.origin.x);
                                                        let oy = f32::from(bounds.origin.y);
                                                        let w = f32::from(bounds.size.width);
                                                        let h = f32::from(bounds.size.height);
                                                        let mut pb = PathBuilder::stroke(px(1.65));
                                                        pb.move_to(point(
                                                            px(ox + w * 0.16),
                                                            px(oy + h * 0.54),
                                                        ));
                                                        pb.line_to(point(
                                                            px(ox + w * 0.42),
                                                            px(oy + h * 0.78),
                                                        ));
                                                        pb.line_to(point(
                                                            px(ox + w * 0.84),
                                                            px(oy + h * 0.24),
                                                        ));
                                                        if let Ok(path) = pb.build() {
                                                            window.paint_path(path, color);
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
                                .child(item.label),
                        )
                        .when_some(item.shortcut, |el, sc| {
                            el.child(
                                div()
                                    .relative()
                                    .text_size(tokens.typography.footnote)
                                    .line_height(gpui::relative(1.0))
                                    .text_color(if keyboard_selected { on_accent } else { shortcut_fg })
                                    .child(sc),
                            )
                        });

                    if !disabled
                        && let Some(on_select) = item.on_select
                    {
                        row = row.on_click(move |_, window, cx| on_select(window, cx));
                    }

                    col = col.child(row);
                }
            }
        }

        col
    }
}
