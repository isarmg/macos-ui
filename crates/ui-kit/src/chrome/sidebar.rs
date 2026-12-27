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
        let inner_column = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .p(pad)
            .gap(px(8.0))
            .when_some(self.header, |this, header| {
                this.child(div().w_full().min_w_0().flex_shrink_0().child(header))
            })
            .child(
                div()
                    .id("sidebar-scroll-body")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(self.children),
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
                // Floats directly over the unified L1 canvas (no separate gray gutter box!)
                let radius = tokens.radius.floating_sidebar;
                let spec = tokens.corner(radius);
                div()
                    .id(self.id)
                    .w(grid.snap(self.width))
                    .h_full()
                    .flex_shrink_0()
                    .p(px(10.0))
                    .pr(px(0.0))
                    .bg(crate::surface::sidebar_background(&tokens))
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .rounded(radius)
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

#[derive(IntoElement)]
pub struct SidebarItem {
    id: ElementId,
    label: SharedString,
    badge: Option<SharedString>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl SidebarItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
            selected: false,
            on_click: None,
        }
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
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

        let mut btn = gpui_base::Button::new(self.id)
            .selected(selected)
            .accessibility_label(self.label.clone())
            .relative()
            .w_full()
            .h(item_h)
            .px(px(8.0))
            .rounded(tokens.radius.sidebar_item)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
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
                None,
                None,
            ))
            .child(div().relative().truncate().child(self.label))
            .when_some(self.badge, |this, badge| {
                this.child(
                    div()
                        .relative()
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
