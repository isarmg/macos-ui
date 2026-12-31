//! Apple macOS 27 floating `ToastBanner` (Notification Center style, `18pt` G⁴ Liquid Glass),
//! actionable buttons (`ToastAction`), and collapsible `NotificationStack`.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid};

use crate::controls::{AppIcon, AppIconStyle, Button, Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer, liquid_glass_layer};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Action button rendered along the bottom of an Apple macOS 27 [`ToastBanner`] notification.
pub struct ToastAction {
    pub label: SharedString,
    pub primary: bool,
    pub on_click: ActionHandler,
}

impl ToastAction {
    pub fn new(
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            primary: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}

#[derive(IntoElement)]
pub struct ToastBanner {
    id: ElementId,
    title: SharedString,
    body: SharedString,
    timestamp: Option<SharedString>,
    badge_glyph: Option<SharedString>,
    badge_icon: IconName,
    icon_style: AppIconStyle,
    actions: Vec<ToastAction>,
    on_dismiss: Option<DismissHandler>,
}

impl ToastBanner {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: body.into(),
            timestamp: None,
            badge_glyph: None,
            badge_icon: IconName::Sparkles,
            icon_style: AppIconStyle::Light,
            actions: Vec::new(),
            on_dismiss: None,
        }
    }

    pub fn timestamp(mut self, ts: impl Into<SharedString>) -> Self {
        self.timestamp = Some(ts.into());
        self
    }

    pub fn badge_glyph(mut self, glyph: impl Into<SharedString>) -> Self {
        self.badge_glyph = Some(glyph.into());
        self
    }

    /// Sets the leading OS 27 [`AppIcon`] vector symbol.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.badge_icon = icon;
        self.badge_glyph = None;
        self
    }

    /// Sets the OS 27 [`AppIconStyle`] (`Light`, `Dark`, or `Tinted`).
    pub fn icon_style(mut self, style: AppIconStyle) -> Self {
        self.icon_style = style;
        self
    }

    /// Appends an Apple macOS 27 notification action button (e.g. "查看", "回复").
    pub fn action(mut self, action: ToastAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToastBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        // Snap pad and icon size to exact integer physical pixels so top == bottom == left == 45°
        // normal distance at 100% / 125% / 150% / 200% DPI with zero fractional rounding drift.
        let pad = grid.snap(px(10.0));
        let icon_size = grid.snap_even(px(36.0));
        let radius = tokens.radius.toast;
        let spec = tokens.corner(radius);
        let hover_bg = tokens.control.fill_ghost_hover;
        let x_color = tokens.text.tertiary;
        let has_actions = !self.actions.is_empty();

        let leading_icon = match self.badge_glyph {
            Some(glyph) => AppIcon::glyph(glyph),
            None => AppIcon::new(self.badge_icon),
        }
        .size(icon_size)
        .style(self.icon_style)
        .concentric_inset(spec, pad);

        let dismiss_id = ElementId::Name(format!("{}-dismiss", self.id).into());
        let mut header_row = div()
            .relative()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap(pad)
            .child(leading_icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .text_size(tokens.typography.body_sm)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(self.title),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(tokens.typography.caption1)
                                    .text_color(tokens.text.tertiary)
                                    .child(
                                        self.timestamp
                                            .unwrap_or_else(|| SharedString::from(tokens.locale.just_now)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.secondary)
                            .child(self.body),
                    ),
            );

        if let Some(on_dismiss) = self.on_dismiss {
            header_row = header_row.child(
                gpui_base::Button::new(dismiss_id)
                    .accessibility_label("Dismiss notification")
                    .relative()
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .rounded(px(10.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s)
                    .child(interactive_continuous_layer(
                        ContinuousCornerSpec::circle(px(20.0)),
                        gpui::transparent_black(),
                        hover_bg,
                        false,
                        None,
                        None,
                    ))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_dismiss(window, cx);
                    })
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::Close).size(px(10.0)).color(x_color)),
                    ),
            );
        }

        let mut content = div()
            .relative()
            .w_full()
            .p(pad)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(header_row);

        if has_actions {
            let btn_h = ControlHeight::new(20).expect("20pt valid ControlHeight");
            let mut actions_row = div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(6.0));
            for (idx, act) in self.actions.into_iter().enumerate() {
                let act_id = ElementId::Name(format!("{}-act-{}", self.id, idx).into());
                let cb = act.on_click;
                let btn = Button::new(act_id, act.label, btn_h);
                let btn = if act.primary {
                    btn.tinted()
                } else {
                    btn.secondary()
                };
                actions_row = actions_row.child(
                    div()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(btn.on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            cb(w, cx);
                        })),
                );
            }
            content = content.child(actions_row);
        }

        let toast_fill = if tokens.reduce_transparency {
            Hsla {
                a: 1.0,
                ..tokens.surface.l2_elevated
            }
        } else {
            let min_a = if tokens.mode.is_dark() { 0.95 } else { 0.965 };
            Hsla {
                a: tokens.surface.l2_elevated.a.max(min_a),
                ..tokens.surface.l2_elevated
            }
        };
        let shadow_radius = px(f32::from(radius) * 1.15);

        div()
            .relative()
            .w_full()
            .rounded(shadow_radius)
            .occlude()
            .shadow(tokens.surface.l2_shadow.clone())
            .child(liquid_glass_layer(
                spec,
                toast_fill,
                tokens.glass.platter_top_sheen,
                tokens.surface.l2_outer_hairline,
                tokens.surface.l2_inner_highlight,
                tokens.glass.platter_specular_fade,
                hairline,
            ))
            .child(content)
    }
}

/// Apple macOS 27 Notification Center stacked group (`Notifications` → stacked cards).
///
/// When collapsed with `> 1` notifications, renders the leading notification above a crisp
/// receding depth card and an interactive count pill; clicking toggles expanded/collapsed state.
#[derive(IntoElement)]
pub struct NotificationStack {
    id: ElementId,
    banners: Vec<ToastBanner>,
}

impl NotificationStack {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            banners: Vec::new(),
        }
    }

    pub fn banner(mut self, banner: ToastBanner) -> Self {
        self.banners.push(banner);
        self
    }

    pub fn banners(mut self, banners: impl IntoIterator<Item = ToastBanner>) -> Self {
        self.banners.extend(banners);
        self
    }
}

impl RenderOnce for NotificationStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.banners.len();
        if count == 0 {
            return div().into_any_element();
        }
        if count == 1 {
            return div()
                .w_full()
                .child(self.banners.into_iter().next().unwrap())
                .into_any_element();
        }

        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let expanded_state = window.use_keyed_state(
            ElementId::Name(format!("{}-stack-expanded", self.id).into()),
            cx,
            |_, _| false,
        );
        let expanded = *expanded_state.read(cx);
        let toggle_state = expanded_state.clone();

        if expanded {
            let collapse_id = ElementId::Name(format!("{}-stack-collapse", self.id).into());
            let mut col = div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(4.0))
                        .child(
                            div()
                                .text_size(tokens.typography.caption)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tokens.text.secondary)
                                .child(format!("{} 条通知", count)),
                        )
                        .child(
                            Button::new(
                                collapse_id,
                                "收起",
                                ControlHeight::new(20).expect("20pt valid"),
                            )
                            .secondary()
                            .on_click(move |_, window, cx| {
                                toggle_state.update(cx, |e, cx| {
                                    *e = false;
                                    cx.notify();
                                });
                                window.refresh();
                            }),
                        ),
                );
            for banner in self.banners {
                col = col.child(banner);
            }
            return col.into_any_element();
        }

        let first = self.banners.into_iter().next().unwrap();
        let spec = tokens.corner(tokens.radius.toast);
        let peek_fill = if tokens.mode.is_dark() {
            Hsla {
                a: 0.78,
                ..tokens.surface.l2_elevated
            }
        } else {
            Hsla {
                a: 0.86,
                ..tokens.surface.l2_elevated
            }
        };
        let expand_id = ElementId::Name(format!("{}-stack-expand", self.id).into());
        let more_count = count - 1;

        div()
            .id(expand_id)
            .relative()
            .w_full()
            .pb(px(16.0))
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                toggle_state.update(cx, |e, cx| {
                    *e = true;
                    cx.notify();
                });
                window.refresh();
            })
            // Receding stacked card peek layer underneath
            .child(
                div()
                    .absolute()
                    .left(px(10.0))
                    .right(px(10.0))
                    .bottom(px(6.0))
                    .h(px(22.0))
                    .child(liquid_glass_layer(
                        spec,
                        peek_fill,
                        tokens.glass.platter_top_sheen,
                        tokens.surface.l2_outer_hairline,
                        tokens.surface.l2_inner_highlight,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    )),
            )
            .child(first)
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .bottom(px(0.0))
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(9.0))
                    .text_size(tokens.typography.caption1)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text.secondary)
                    .child(continuous_layer(
                        tokens.capsule_corner(px(18.0)),
                        Some(tokens.surface.l1_subtle),
                        Some((tokens.border.subtle, hairline)),
                        None,
                    ))
                    .child(div().relative().child(format!("另有 {} 条通知 · 点击展开", more_count))),
            )
            .into_any_element()
    }
}
