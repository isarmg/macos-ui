//! Apple HIG `ListItem` with Active-blue / Inactive-gray selection transitions.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_continuous_layer};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ListItem {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    badge: Option<SharedString>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl ListItem {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            badge: None,
            selected: false,
            on_click: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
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

impl RenderOnce for ListItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let selected = self.selected;

        let title_color = if selected {
            tokens.control.selection_text
        } else {
            tokens.text.primary
        };
        let subtitle_color = if selected {
            tokens.control.selection_text.opacity(0.82)
        } else {
            tokens.text.secondary
        };
        let is_dark = tokens.mode.is_dark();
        let badge_bg = if selected {
            if is_dark {
                tokens.control.accent_tinted_bg
            } else {
                tokens.control.selection_text.opacity(0.18)
            }
        } else {
            tokens.surface.l1_subtle
        };
        let badge_fg = if selected {
            tokens.control.selection_text
        } else {
            tokens.text.secondary
        };
        let hover_bg = if selected {
            tokens.control.selection_bg
        } else {
            tokens.control.selection_hover_bg
        };

        let corner_spec = tokens.corner(tokens.radius.control);
        let bg = if selected {
            tokens.control.selection_bg
        } else {
            gpui::transparent_black()
        };
        let selected_border = if selected && is_dark {
            Some((tokens.control.accent_tinted_rim, grid.hairline()))
        } else {
            None
        };

        let focus_tokens = tokens.clone();
        let mut row = gpui_base::Button::new(self.id)
            .selected(selected)
            .accessibility_label(self.title.clone())
            .relative()
            .w_full()
            .flex_shrink_0()
            .px(px(9.0))
            .py(px(5.5))
            .rounded(tokens.radius.control)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .hover(|s| s)
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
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
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .truncate()
                            .text_size(tokens.typography.body)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(title_color)
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |this, subtitle| {
                        this.child(
                            div()
                                .truncate()
                                .text_size(tokens.typography.body_sm)
                                .text_color(subtitle_color)
                                .child(subtitle),
                        )
                    }),
            )
            .when_some(self.badge, |this, badge| {
                let badge_border = if selected {
                    if is_dark {
                        tokens.control.accent_tinted_rim
                    } else {
                        tokens.control.selection_text.opacity(0.24)
                    }
                } else {
                    tokens.border.subtle
                };
                this.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(tokens.radius.badge)
                        .text_size(tokens.typography.caption)
                        .text_color(badge_fg)
                        .child(continuous_layer(
                            tokens.corner(tokens.radius.badge),
                            Some(badge_bg),
                            Some((badge_border, grid.hairline())),
                            None,
                        ))
                        .child(div().relative().child(badge)),
                )
            });

        if let Some(handler) = self.on_click {
            row = row.on_click(move |event, window, cx| handler(event, window, cx));
        }

        row
    }
}
