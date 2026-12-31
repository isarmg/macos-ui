//! macOS 27 `Sidebar`, `SidebarGroup`, and `SidebarItem` with selectable `SidebarStyle`.
//!
//! Supports both:
//! - [`SidebarStyle::EdgeToEdge`] (default): flush full-bleed translucent L0 sidebar seamlessly
//!   extending to the window's leading corners with a single 1 physical-pixel vertical hairline
//!   (no extra nested rounded rectangle).
//! - [`SidebarStyle::Floating`]: macOS 26/27 Tahoe inset `16pt` G⁴ Liquid Glass sidebar hovering
//!   directly over the unified L1 canvas (no separate gutter color seam).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder,
    px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::{interactive_continuous_layer, liquid_glass_layer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarStyle {
    /// Clean flush edge-to-edge macOS translucent sidebar separated by 1 physical-pixel hairline
    /// (zero nested rounded rectangle).
    #[default]
    EdgeToEdge,
    /// macOS 26/27 Tahoe inset floating `16pt` G⁴ Liquid Glass sidebar over unified canvas.
    Floating,
}

#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    width: Pixels,
    style: SidebarStyle,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            id: "ui-sidebar".into(),
            width: px(216.0),
            style: SidebarStyle::EdgeToEdge,
            header: None,
            footer: None,
            children: Vec::new(),
        }
    }

    /// Give multiple sidebars distinct ID scopes for their independent scroll state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn style(mut self, style: SidebarStyle) -> Self {
        self.style = style;
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for Sidebar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let pad = match self.style {
            SidebarStyle::EdgeToEdge => px(8.0),
            SidebarStyle::Floating => px(6.0), // 16pt floating sidebar - 6pt = 10pt sidebar item (exact!)
        };
        let scroll_body_id = ElementId::Name(format!("{}-scroll-body", self.id).into());
        let inner_column = div()
            .relative()
            .flex_1()
            .min_w_0()
            .w_full()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .p(pad)
            .gap(px(8.0))
            .when_some(self.header, |this, header| {
                this.child(div().w_full().min_w_0().flex_shrink_0().child(header))
            })
            .child(
                div()
                    .id(scroll_body_id)
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .children(self.children),
                    ),
            )
            .when_some(self.footer, |this, footer| {
                this.child(div().w_full().min_w_0().flex_shrink_0().child(footer))
            });

        match self.style {
            SidebarStyle::EdgeToEdge => div()
                .id(self.id.clone())
                .w(grid.snap(self.width))
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .bg(crate::surface::sidebar_background(&tokens))
                .child(inner_column)
                .child(
                    div()
                        .w(hairline)
                        .h_full()
                        .flex_shrink_0()
                        .bg(tokens.border.hairline),
                ),
            SidebarStyle::Floating => {
                // Floats cleanly over the host's unified canvas with equal inset on all 4 sides
                // (no hard right-edge gutter seam or clipped shadow).
                let pad = grid.snap(px(8.0));
                let radius = tokens.radius.floating_sidebar;
                let spec = tokens.corner(radius);
                let shadow_r = px(f32::from(radius) * 1.15);
                div()
                    .id(self.id)
                    .w(grid.snap(self.width))
                    .h_full()
                    .flex_shrink_0()
                    .p(pad)
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .rounded(shadow_r)
                            .flex()
                            .flex_col()
                            .shadow(tokens.glass.floating_sidebar_shadow.clone())
                            .child(liquid_glass_layer(
                                spec,
                                tokens.glass.floating_sidebar_bg,
                                tokens.glass.platter_top_sheen,
                                tokens.glass.platter_outer_rim,
                                tokens.glass.platter_specular_rim,
                                tokens.glass.platter_specular_fade,
                                hairline,
                            ))
                            .child(inner_column),
                    )
            }
        }
    }
}

#[derive(IntoElement)]
pub struct SidebarGroup {
    label: SharedString,
    children: Vec<AnyElement>,
}

impl SidebarGroup {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for SidebarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();

        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .px(px(8.0))
                    .pb(px(3.0))
                    .text_size(tokens.typography.caption)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.tertiary)
                    .child(self.label),
            )
            .children(self.children)
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Maximum supported macOS 27 Sidebar tree hierarchy level (`Level 0..=4`).
pub const MAX_SIDEBAR_LEVEL: usize = 4;

#[derive(IntoElement)]
pub struct SidebarItem {
    id: ElementId,
    label: SharedString,
    badge: Option<SharedString>,
    leading_icon: Option<AnyElement>,
    level: usize,
    expandable: Option<(bool, Option<ExpandHandler>)>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl SidebarItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
            leading_icon: None,
            level: 0,
            expandable: None,
            selected: false,
            on_click: None,
        }
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Optional leading vector icon (`Icon` / `TagDot`).
    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_icon = Some(icon.into_any_element());
        self
    }

    /// Hierarchical outline indentation level (`0..=4`, matching Apple macOS 27 `Sidebars` Levels 0–4).
    pub fn level(mut self, level: usize) -> Self {
        self.level = level.min(MAX_SIDEBAR_LEVEL);
        self
    }

    /// Turns this item into a collapsible sidebar tree branch with an interactive disclosure chevron.
    pub fn expandable(
        mut self,
        expanded: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.expandable = Some((expanded, Some(Rc::new(on_toggle))));
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let ctl_scale = 1.0 + (tokens.typography.scale.factor() - 1.0) * 0.75;
        let item_h = grid.snap_even(px(28.0 * ctl_scale));
        let selected = self.selected;
        let corner_spec = tokens.corner(tokens.radius.sidebar_item);
        let badge_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.tertiary
        };
        let badge_font_sz = tokens.typography.caption;
        let chevron_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.tertiary
        };
        let indent = px(8.0 + (self.level as f32) * 14.0);

        let bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            gpui::transparent_black()
        };
        let hover_bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            tokens.control.fill_ghost_hover
        };

        let selected_border = if selected && tokens.mode.is_dark() {
            Some((tokens.control.accent_tinted_rim, grid.hairline()))
        } else {
            None
        };

        let chevron_id = ElementId::Name(format!("{}-disclosure", self.id).into());
        let mut btn = gpui_base::Button::new(self.id)
            .selected(selected)
            .accessibility_label(self.label.clone())
            .relative()
            .w_full()
            .h(item_h)
            .pl(indent)
            .pr(px(8.0))
            .rounded(tokens.radius.sidebar_item)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .text_size(tokens.typography.body)
            .when(selected, |s| {
                s.text_color(tokens.control.sidebar_selection_text)
                    .font_weight(FontWeight::MEDIUM)
            })
            .when(!selected, |s| {
                s.text_color(tokens.text.primary)
                    .font_weight(FontWeight::NORMAL)
            })
            .hover(|s| s)
            .focus_visible(move |s| apply_focus_ring(s, &tokens))
            .child(interactive_continuous_layer(
                corner_spec,
                bg,
                hover_bg,
                false,
                selected_border,
                None,
            ))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .when_some(self.expandable, |row, (expanded, on_toggle)| {
                        let next_state = !expanded;
                        let icon_name = if expanded {
                            crate::controls::IconName::ChevronDown
                        } else {
                            crate::controls::IconName::ChevronRight
                        };
                        row.child(
                            div()
                                .id(chevron_id)
                                .w(px(14.0))
                                .h(px(14.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    if let Some(ref handler) = on_toggle {
                                        handler(next_state, window, cx);
                                    }
                                })
                                .child(
                                    crate::controls::Icon::new(icon_name)
                                        .size(px(10.0))
                                        .color(chevron_color),
                                ),
                        )
                    })
                    .when_some(self.leading_icon, |row, icon| {
                        row.child(div().flex_shrink_0().child(icon))
                    })
                    .child(div().flex_1().min_w_0().truncate().child(self.label)),
            )
            .when_some(self.badge, |this, badge| {
                this.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .text_size(badge_font_sz)
                        .text_color(badge_color)
                        .child(badge),
                )
            });

        if let Some(handler) = self.on_click {
            btn = btn.on_click(move |event, window, cx| handler(event, window, cx));
        }

        btn
    }
}

/// Multi-level collapsible container pairing a branch [`SidebarItem`] with its indented children.
#[derive(IntoElement)]
pub struct SidebarTreeNode {
    item: SidebarItem,
    expanded: bool,
    children: Vec<AnyElement>,
}

impl SidebarTreeNode {
    pub fn new(item: SidebarItem, expanded: bool) -> Self {
        Self {
            item,
            expanded,
            children: Vec::new(),
        }
    }
}

impl ParentElement for SidebarTreeNode {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarTreeNode {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.item)
            .when(self.expanded && !self.children.is_empty(), |col| {
                col.children(self.children)
            })
    }
}
