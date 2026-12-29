//! General-purpose desktop feedback & disclosure widgets:
//! - [`Banner`] / [`BannerVariant`]: inline page-level status callout (Info / Success / Warning / Destructive)
//! - [`EmptyState`]: centered zero-data placeholder with SF vector icon, title, subtitle, and optional CTA
//! - [`Skeleton`]: subtle shimmer-free loading placeholder block (G⁴ rounded or circular)
//! - [`Accordion`] / [`AccordionItem`]: stacked collapsible sections inside an L1 card.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    div, prelude::FluentBuilder, px, rgba,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::controls::{DisclosureTriangle, Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer, l1_card};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BannerVariant {
    #[default]
    Info,
    Success,
    Warning,
    Destructive,
}

/// Inline page-level status banner / callout matching the macOS 27 tinted surface grammar.
#[derive(IntoElement)]
pub struct Banner {
    title: SharedString,
    description: Option<SharedString>,
    variant: BannerVariant,
    action: Option<AnyElement>,
}

impl Banner {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: BannerVariant::Info,
            action: None,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn variant(mut self, variant: BannerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn info(mut self) -> Self {
        self.variant = BannerVariant::Info;
        self
    }

    pub fn success(mut self) -> Self {
        self.variant = BannerVariant::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.variant = BannerVariant::Warning;
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = BannerVariant::Destructive;
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);

        let (bg, rim, accent_fg, icon) = match self.variant {
            BannerVariant::Info => (
                tokens.control.accent_tinted_bg,
                tokens.control.accent_tinted_rim,
                tokens.control.accent_tinted_text,
                IconName::Info,
            ),
            BannerVariant::Success => {
                let (fill_c, fg_c) = if is_dark {
                    (Hsla::from(rgba(0x30D158FF)), Hsla::from(rgba(0x52E073FF)))
                } else {
                    let c = Hsla::from(rgba(0x248A3DFF));
                    (c, c)
                };
                (
                    fill_c.opacity(if is_dark { 0.18 } else { 0.10 }),
                    fill_c.opacity(if is_dark { 0.30 } else { 0.24 }),
                    fg_c,
                    IconName::CheckCircle,
                )
            }
            BannerVariant::Warning => {
                let (fill_c, fg_c) = if is_dark {
                    (Hsla::from(rgba(0xFF9F0AFF)), Hsla::from(rgba(0xFFB340FF)))
                } else {
                    let c = Hsla::from(rgba(0xC95E00FF));
                    (c, c)
                };
                (
                    fill_c.opacity(if is_dark { 0.18 } else { 0.10 }),
                    fill_c.opacity(if is_dark { 0.30 } else { 0.24 }),
                    fg_c,
                    IconName::Warning,
                )
            }
            BannerVariant::Destructive => (
                tokens.control.destructive_tinted_bg,
                tokens.control.destructive_tinted_rim,
                tokens.destructive_ink(),
                IconName::Warning,
            ),
        };

        div()
            .relative()
            .w_full()
            .px(px(12.0))
            .py(px(10.0))
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(continuous_layer(spec, Some(bg), Some((rim, hairline)), None))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(9.0))
                    .child(
                        div()
                            .pt(px(1.5))
                            .flex_shrink_0()
                            .child(Icon::new(icon).size(px(16.0)).color(accent_fg)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(accent_fg)
                                    .child(self.title),
                            )
                            .when_some(self.description, |el, desc| {
                                el.child(
                                    div()
                                        .text_size(tokens.typography.caption)
                                        .text_color(tokens.text.secondary)
                                        .child(desc),
                                )
                            }),
                    ),
            )
            .when_some(self.action, |el, act| {
                el.child(div().relative().flex_shrink_0().child(act))
            })
    }
}

/// Centered zero-data placeholder panel (`EmptyState`).
#[derive(IntoElement)]
pub struct EmptyState {
    icon: IconName,
    title: Option<SharedString>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl Default for EmptyState {
    fn default() -> Self {
        Self::new()
    }
}

impl EmptyState {
    pub fn new() -> Self {
        Self {
            icon: IconName::Inbox,
            title: None,
            description: None,
            action: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let title = self
            .title
            .unwrap_or_else(|| SharedString::from(tokens.locale.empty_title));
        let orb_spec = ContinuousCornerSpec::circle(px(40.0));

        div()
            .w_full()
            .py(px(26.0))
            .px(px(20.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .w(px(40.0))
                    .h(px(40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(continuous_layer(
                        orb_spec,
                        Some(tokens.control.track_well),
                        Some((tokens.border.subtle, hairline)),
                        None,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(self.icon).size(px(18.0)).color(tokens.text.tertiary)),
                    ),
            )
            .child(
                div()
                    .text_center()
                    .text_size(tokens.typography.body)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.primary)
                    .child(title),
            )
            .when_some(self.description, |el, desc| {
                el.child(
                    div()
                        .max_w(px(320.0))
                        .text_center()
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.secondary)
                        .child(desc),
                )
            })
            .when_some(self.action, |el, act| el.child(div().pt(px(4.0)).child(act)))
    }
}

/// Hardware G⁴ loading placeholder block (`Skeleton`).
#[derive(IntoElement)]
pub struct Skeleton {
    width: Option<Pixels>,
    height: Pixels,
    circular: bool,
    radius: Option<Pixels>,
}

impl Skeleton {
    pub fn line(height: Pixels) -> Self {
        Self {
            width: None,
            height,
            circular: false,
            radius: None,
        }
    }

    pub fn block(width: Pixels, height: Pixels) -> Self {
        Self {
            width: Some(width),
            height,
            circular: false,
            radius: None,
        }
    }

    pub fn circle(diameter: Pixels) -> Self {
        Self {
            width: Some(diameter),
            height: diameter,
            circular: true,
            radius: None,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let fill = if tokens.mode.is_dark() {
            Hsla::from(rgba(0xFFFFFF12))
        } else {
            Hsla::from(rgba(0x0000000E))
        };
        let spec = if self.circular {
            ContinuousCornerSpec::circle(self.height)
        } else {
            let r = self
                .radius
                .unwrap_or_else(|| px((f32::from(self.height) * 0.35).min(8.0)));
            tokens.corner(r)
        };

        div()
            .relative()
            .h(self.height)
            .when_some(self.width, |el, w| el.w(w).flex_shrink_0())
            .when(self.width.is_none(), |el| el.w_full())
            .child(continuous_layer(spec, Some(fill), None, None))
    }
}

/// Single collapsible item inside an [`Accordion`].
pub struct AccordionItem {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub expanded: bool,
    pub body: AnyElement,
}

impl AccordionItem {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        expanded: bool,
        body: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            expanded,
            body: body.into_any_element(),
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

type AccordionToggleHandler = Rc<dyn Fn(SharedString, bool, &mut Window, &mut App)>;

/// Stacked collapsible sections housed in a clean macOS 27 L1 Hardware G⁴ card.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    on_toggle: Option<AccordionToggleHandler>,
}

impl Accordion {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = AccordionItem>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            on_toggle: None,
        }
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let mut card = l1_card(&tokens, grid)
            .w_full()
            .rounded(tokens.radius.card)
            .overflow_hidden()
            .flex()
            .flex_col();

        for (idx, item) in self.items.into_iter().enumerate() {
            if idx > 0 {
                card = card.child(div().w_full().h(hairline).bg(tokens.border.hairline));
            }
            let item_id = item.id.clone();
            let next_open = !item.expanded;
            let on_tog = self.on_toggle.clone();
            let on_tog_tri = self.on_toggle.clone();
            let item_id_tri = item.id.clone();
            let hdr_spec = tokens.corner(px(6.0));

            card = card.child(
                div()
                    .w_full()
                    .p(px(2.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(ElementId::Name(format!("{}-acc-{}", self.id, item.id).into()))
                            .relative()
                            .w_full()
                            .px(px(10.0))
                            .py(px(7.0))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .hover(|s| s)
                            .child(interactive_continuous_layer(
                                hdr_spec,
                                gpui::transparent_black(),
                                tokens.control.fill_ghost_hover,
                                false,
                                None,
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
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation();
                                            })
                                            .child(
                                                DisclosureTriangle::new(
                                                    ElementId::Name(
                                                        format!("{}-tri-{}", self.id, item.id)
                                                            .into(),
                                                    ),
                                                    item.expanded,
                                                )
                                                .on_toggle(move |next, _, w, cx| {
                                                    cx.stop_propagation();
                                                    if let Some(ref h) = on_tog_tri {
                                                        h(item_id_tri.clone(), next, w, cx);
                                                    }
                                                }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(tokens.typography.body)
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(tokens.text.primary)
                                            .child(item.title),
                                    ),
                            )
                            .when_some(item.subtitle, |el, sub| {
                                el.child(
                                    div()
                                        .relative()
                                        .flex_shrink_0()
                                        .text_size(tokens.typography.caption)
                                        .text_color(tokens.text.tertiary)
                                        .child(sub),
                                )
                            })
                            .on_click(move |_, window, cx| {
                                if let Some(ref h) = on_tog {
                                    h(item_id.clone(), next_open, window, cx);
                                }
                            }),
                    )
                    .when(item.expanded, |el| {
                        el.child(
                            div()
                                .w_full()
                                .px(px(14.0))
                                .pb(px(12.0))
                                .pt(px(2.0))
                                .child(item.body),
                        )
                    }),
            );
        }

        card
    }
}
