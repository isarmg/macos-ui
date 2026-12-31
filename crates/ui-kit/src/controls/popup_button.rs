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
use gpui_base::Selectable;
use ui_theme::{
    ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid,
    RadiusScale,
};

use crate::controls::{Icon, IconName, IconWeight};
use crate::focus::apply_focus_ring;
use crate::overlay::{MenuEntry, MenuItem, MenuList, Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_glass_layer};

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
    disabled: bool,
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
            disabled: false,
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
        let is_active = tokens.activity.is_active() && !self.disabled;
        let label_fg = if self.disabled {
            tokens.text.disabled
        } else {
            tokens.text.primary
        };

        let selected_label = self
            .options
            .iter()
            .find(|o| o.value == self.selected)
            .map(|o| o.label.clone())
            .unwrap_or_else(|| self.selected.clone());

        let is_dark = tokens.mode.is_dark();
        let (chevron_bg, chevron_rim, chevron_fg) = if self.disabled {
            (tokens.control.track_well, None, tokens.text.disabled)
        } else if is_active {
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
            (tokens.control.track_well, None, tokens.text.secondary)
        };

        let orb_d = grid.snap_even(metrics.icon_size);
        let chevron_orb = div()
            .relative()
            .w(orb_d)
            .h(orb_d)
            .rounded(orb_d * 0.5)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(continuous_layer(
                ContinuousCornerSpec::circle(orb_d),
                Some(chevron_bg),
                chevron_rim,
                None,
            ))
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
        let hov_top = tokens.glass.platter_hover_bg;

        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let focus_tokens = tokens.clone();
        let audit = super::capsule_audit_box(format!("popup-{}", self.id), selected_label.clone(), spec, metrics);
        let (label, h_pad) = super::capsule_label::centered_label_layout(selected_label.clone(), metrics, label_fg, window, cx);
        let orb_inset = grid.snap((height - metrics.icon_size) * 0.5);
        let min_width = metrics.minimum_width(!selected_label.trim().is_empty(),grid);
        let label_font = super::capsule_label::label_font(metrics, cx);
        let disabled = self.disabled;
        let min_w_override = self.min_width;
        let build_trigger = move |is_open: bool| {
            let resting_top = if is_open { hov_top } else { top };
            gpui_base::Button::new(trigger_id)
                .disabled(disabled)
                .open(is_open)
                .accessibility_label(selected_label.clone())
                .relative()
                .h(height)
                .min_w(min_width)
                .pl(h_pad)
                .pr(orb_inset)
                .rounded(radius)
                .when(!disabled, |el| el.shadow(tokens.glass.platter_shadow.clone()))
                .when_some(min_w_override, |el, w| el.min_w(w.max(min_width)))
                .flex()
                .flex_row()
                .items_center()
                .when(min_w_override.is_some(), |el| el.justify_between())
                .when(min_w_override.is_none(), |el| el.justify_center())
                .gap(metrics.gap)
                .font(label_font)
                .text_size(metrics.text_size)
                .line_height(metrics.line_height)
                .text_color(label_fg)
                .when(!disabled, |el| el.hover(|s| s))
                .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                .child(if disabled {
                    crate::surface::interactive_continuous_layer(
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
                        resting_top,
                        resting_top,
                        hov_top,
                        hov_top,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    )
                })
                .when_some(audit, |b, a| b.child(a))
                .child(label)
                .child(div().relative().child(chevron_orb))
        };

        if disabled {
            return build_trigger(false).into_any_element();
        }

        let menu_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-menu-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let menu_nav_focus = menu_focus.clone();
        let options = self.options;
        let selected = self.selected;
        let on_change = self.on_change;
        let menu_id = self.id.clone();

        Popover::new(self.id)
            .menu_style()
            .anchor(PopoverAnchor::TopLeft)
            .track_focus(&menu_focus)
            .trigger_with(move |is_open, _, _| build_trigger(is_open))
            .content(move |_pop_state, _window, cx| {
                let pop_entity = cx.entity().clone();
                let nav_id = ElementId::Name(format!("{}-nav", menu_id).into());
                let mut list = MenuList::new()
                    .min_width(px(164.0))
                    .keyboard_navigation(nav_id, &menu_nav_focus);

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
            .into_any_element()
    }
}

/// Apple macOS 27 `PullDownButton` (`Pop-up and Pull-down Buttons` → `Pulldown Buttons`).
///
/// Unlike [`PopUpButton`] (which displays a double chevron and mutates its title to the chosen
/// option), `PullDownButton` presents a fixed action title with a single trailing downward
/// chevron (`⌄`) opening an action [`MenuList`] (supporting headers, separators, shortcuts,
/// destructive rows, and nested submenus).
#[derive(IntoElement)]
pub struct PullDownButton {
    id: ElementId,
    label: SharedString,
    leading_icon: Option<gpui::AnyElement>,
    entries: Vec<MenuEntry>,
    height: ControlHeight,
    min_menu_width: gpui::Pixels,
    disabled: bool,
}

impl PullDownButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading_icon: None,
            entries: Vec::new(),
            height,
            min_menu_width: px(180.0),
            disabled: false,
        }
    }

    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_icon = Some(icon.into_any_element());
        self
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    pub fn header(mut self, title: impl Into<SharedString>) -> Self {
        self.entries.push(MenuEntry::Header(title.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        self.entries.extend(entries);
        self
    }

    pub fn min_menu_width(mut self, width: gpui::Pixels) -> Self {
        self.min_menu_width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for PullDownButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = RadiusScale::capsule(height);
        let spec = tokens.capsule_corner(height);
        let disabled = self.disabled;
        let label_fg = if disabled {
            tokens.text.disabled
        } else {
            tokens.text.primary
        };

        let top = tokens.glass.platter_bg;
        let hov_top = tokens.glass.platter_hover_bg;

        let trigger_id = ElementId::Name(format!("{}-pulldown-trigger", self.id).into());
        let focus_tokens = tokens.clone();
        let (label_el, h_pad) = super::capsule_label::centered_label_layout(
            self.label.clone(),
            metrics,
            label_fg,
            window,
            cx,
        );
        let label_font = super::capsule_label::label_font(metrics, cx);
        let min_width = metrics.minimum_width(!self.label.trim().is_empty(), grid);
        let leading_icon = self.leading_icon;
        let a11y_label = self.label.clone();

        let build_trigger = move |is_open: bool| {
            let resting_top = if is_open { hov_top } else { top };
            gpui_base::Button::new(trigger_id)
                .disabled(disabled)
                .open(is_open)
                .accessibility_label(a11y_label)
                .relative()
                .h(height)
                .min_w(min_width)
                .pl(h_pad)
                .pr(grid.snap(px((f32::from(h_pad) * 0.78).max(6.0))))
                .rounded(radius)
                .when(!disabled, |el| el.shadow(tokens.glass.platter_shadow.clone()))
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(metrics.gap)
                .font(label_font)
                .text_size(metrics.text_size)
                .line_height(metrics.line_height)
                .text_color(label_fg)
                .when(!disabled, |el| el.hover(|s| s))
                .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                .child(if disabled {
                    crate::surface::interactive_continuous_layer(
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
                        resting_top,
                        resting_top,
                        hov_top,
                        hov_top,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    )
                })
                .when_some(leading_icon, |el, icon| {
                    el.child(div().relative().flex_shrink_0().child(icon))
                })
                .child(label_el)
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px((f32::from(metrics.icon_size) * 0.74).max(9.0)))
                        .weight(IconWeight::Medium)
                        .color(if disabled {
                            tokens.text.disabled
                        } else {
                            label_fg.opacity(0.75)
                        }),
                )
        };

        if disabled {
            return build_trigger(false).into_any_element();
        }

        let menu_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-pulldown-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let menu_nav_focus = menu_focus.clone();
        let entries = self.entries;
        let min_menu_width = self.min_menu_width;
        let menu_id = self.id.clone();

        fn wrap_entries_with_dismiss(
            entries: Vec<MenuEntry>,
            pop_entity: &gpui::Entity<gpui_base::PopoverState>,
        ) -> Vec<MenuEntry> {
            entries
                .into_iter()
                .map(|entry| match entry {
                    MenuEntry::Item(mut item) => {
                        if let Some(sub) = item.submenu.take() {
                            item.submenu = Some(wrap_entries_with_dismiss(sub, pop_entity));
                        } else if !item.disabled {
                            let orig = item.on_select.take();
                            let pop_close = pop_entity.clone();
                            item.on_select = Some(Rc::new(move |window, cx| {
                                pop_close.update(cx, |s, cx| s.dismiss(window, cx));
                                if let Some(ref handler) = orig {
                                    handler(window, cx);
                                }
                            }));
                        }
                        MenuEntry::Item(item)
                    }
                    other => other,
                })
                .collect()
        }

        Popover::new(self.id)
            .menu_style()
            .anchor(PopoverAnchor::TopLeft)
            .track_focus(&menu_focus)
            .trigger_with(move |is_open, _, _| build_trigger(is_open))
            .content(move |_pop_state, _, cx| {
                let pop_entity = cx.entity().clone();
                let wrapped = wrap_entries_with_dismiss(entries, &pop_entity);
                let nav_id = ElementId::Name(format!("{}-pulldown-nav", menu_id).into());
                MenuList::new()
                    .min_width(min_menu_width)
                    .keyboard_navigation(nav_id, &menu_nav_focus)
                    .entries(wrapped)
            })
            .into_any_element()
    }
}
