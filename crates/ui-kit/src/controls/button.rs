//! Apple HIG macOS 27 `Button` built atop `gpui_base::Button` with GPU continuous G⁴ corners
//! and dimensional Liquid Glass lens optics.
//!
//! Inherits `gpui-base` keyboard activation (Enter/Space), Tab focus traversal,
//! disabled handling, and AccessKit `Role::Button` semantics, styled with:
//! - macOS 27 capsule scale (`22 / 26 / 30 / 36px`)
//! - Clean flat solid / translucent Liquid Glass surfaces with crisp physical-pixel hairlines
//! - Subtle accent-tinted ambient bloom on Active Primary buttons (desaturates when Inactive)
//! - Soft keyboard-only 3.5px Focus Ring

use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    div, point, prelude::FluentBuilder, px, relative, rgba,
};
use gpui_base::Selectable;
use ui_theme::{ActiveThemeExt, ControlSize, PhysicalPixelGrid};

use crate::focus::apply_focus_ring;
use crate::surface::{interactive_continuous_layer, interactive_glass_layer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    /// macOS 27 Accent-Tinted Glass button (soft translucent accent fill + accent label).
    Tinted,
    Ghost,
    Destructive,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    leading_icon: Option<AnyElement>,
    shortcut_hint: Option<SharedString>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    selected: bool,
    open: bool,
    full_width: bool,
    radius_override: Option<Pixels>,
    quiet_danger: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading_icon: None,
            shortcut_hint: None,
            variant: ButtonVariant::Secondary,
            size: ControlSize::Sm,
            disabled: false,
            selected: false,
            open: false,
            full_width: false,
            radius_override: None,
            quiet_danger: false,
            focus_handle: None,
            on_click: None,
        }
    }

    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_icon = Some(icon.into_any_element());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self.quiet_danger = false;
        self
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self.quiet_danger = false;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.variant = ButtonVariant::Secondary;
        self.quiet_danger = false;
        self
    }

    pub fn tinted(mut self) -> Self {
        self.variant = ButtonVariant::Tinted;
        self.quiet_danger = false;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = ButtonVariant::Ghost;
        self.quiet_danger = false;
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = ButtonVariant::Destructive;
        self.quiet_danger = false;
        self
    }

    /// Secondary danger affordance. Use a filled destructive button only at the
    /// explicit confirmation point, not as the primary visual emphasis of a page.
    pub fn destructive_quiet(mut self) -> Self {
        self.variant = ButtonVariant::Destructive;
        self.quiet_danger = true;
        self
    }

    /// Bind a caller-owned focus handle, e.g. the safe Cancel action in a dialog.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus_handle = Some(focus.clone());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn shortcut_hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.shortcut_hint = Some(hint.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Overrides the default capsule radius (e.g. concentric inner radius inside a `Menu`).
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius_override = Some(radius);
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

impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    fn is_open(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let audit = super::capsule_audit_box(format!("button-{}", self.id), self.label.clone());
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let text_scale = tokens.typography.scale;
        let height = grid.snap_even(self.size.scaled_height(text_scale));
        let h_pad = grid.snap(self.size.scaled_horizontal_padding(text_scale));
        let font_sz = self.size.scaled_font_size(text_scale);
        // Unified True Single-Sided G⁴ Continuous Capsule (`β = 40°`).
        let (radius, corner_spec) = match self.radius_override {
            Some(r) => (r, tokens.corner(r)),
            None => (tokens.control_radius(self.size), tokens.capsule_corner(height)),
        };
        let is_active = tokens.activity.is_active();

        let (fg, shadows, bg_layer) = if self.disabled {
            // A neutral disabled surface, rather than fading the complete button and its text.
            // This preserves readability, while removing hover/pressed feedback.
            (
                tokens.text.disabled,
                Vec::new(),
                interactive_continuous_layer(
                    corner_spec,
                    tokens.control.input_bg_disabled,
                    tokens.control.input_bg_disabled,
                    true,
                    Some((tokens.border.subtle, hairline)),
                    None,
                ),
            )
        } else if self.quiet_danger && self.variant == ButtonVariant::Destructive {
            let ink = tokens.destructive_ink();
            (
                ink,
                Vec::new(),
                interactive_continuous_layer(
                    corner_spec,
                    gpui::transparent_black(),
                    ink.opacity(if tokens.mode.is_dark() { 0.14 } else { 0.08 }),
                    false,
                    None,
                    None,
                ),
            )
        } else {
            match self.variant {
            ButtonVariant::Primary => {
                let fg = tokens.text.on_accent;
                let fill = if self.selected || self.open { tokens.control.accent_active } else { tokens.control.accent };
                let sh = vec![BoxShadow {
                    color: gpui::Hsla::from(rgba(0x00000018)),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(1.5),
                    spread_radius: px(-0.5),
                    inset: false,
                }];
                let layer = interactive_glass_layer(
                    corner_spec,
                    tokens.control.accent_hi,
                    fill,
                    tokens.control.accent_hi.opacity(0.95),
                    tokens.control.accent_hover,
                    gpui::black().opacity(0.14),
                    tokens.glass.platter_outer_rim,
                    tokens.text.on_accent.opacity(if is_active { 0.55 } else { 0.35 }),
                    tokens.text.on_accent.opacity(0.12),
                    hairline,
                    self.disabled,
                );
                (fg, sh, layer)
            }
            ButtonVariant::Secondary => {
                let top = tokens.glass.platter_bg;
                let bot = tokens.glass.platter_bg.opacity((tokens.glass.platter_bg.a * 0.90).max(0.20));
                let hov_top = tokens.glass.platter_hover_bg;
                let hov_bot = tokens.glass.platter_hover_bg.opacity((tokens.glass.platter_hover_bg.a * 0.92).max(0.25));
                let layer = interactive_glass_layer(
                    corner_spec,
                    top,
                    bot,
                    hov_top,
                    hov_bot,
                    tokens.glass.platter_bottom_shade,
                    tokens.glass.platter_outer_rim,
                    tokens.glass.platter_specular_rim,
                    tokens.glass.platter_specular_fade,
                    hairline,
                    self.disabled,
                );
                (tokens.text.primary, tokens.glass.platter_shadow.clone(), layer)
            }
            ButtonVariant::Tinted => {
                let layer = interactive_glass_layer(
                    corner_spec,
                    tokens.control.accent_tinted_bg,
                    tokens.control.accent_tinted_bg,
                    tokens.control.accent_tinted_hover,
                    tokens.control.accent_tinted_hover,
                    gpui::transparent_black(),
                    tokens.control.accent_tinted_rim,
                    tokens.glass.platter_specular_rim.opacity(0.50),
                    tokens.glass.platter_specular_fade,
                    hairline,
                    self.disabled,
                );
                (tokens.control.accent_tinted_text, Vec::new(), layer)
            }
            ButtonVariant::Ghost => {
                let bg = if self.open || self.selected {
                    tokens.control.fill_ghost_active
                } else {
                    gpui::transparent_black()
                };
                let layer = interactive_continuous_layer(
                    corner_spec,
                    bg,
                    tokens.control.fill_ghost_hover,
                    self.disabled,
                    None,
                    None,
                );
                (tokens.text.primary, Vec::new(), layer)
            }
            ButtonVariant::Destructive => {
                let top_hi = tokens.control.destructive_hover;
                let fill = if self.selected || self.open { tokens.control.destructive_active } else { tokens.control.destructive };
                let sh = if is_active {
                    vec![BoxShadow {
                        color: gpui::Hsla::from(rgba(0x00000018)),
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(1.5),
                        spread_radius: px(-0.5),
                        inset: false,
                    }]
                } else {
                    Vec::new()
                };
                let layer = interactive_glass_layer(
                    corner_spec,
                    top_hi,
                    fill,
                    top_hi,
                    tokens.control.destructive_hover,
                    gpui::black().opacity(0.14),
                    tokens.glass.platter_outer_rim,
                    tokens.text.on_accent.opacity(0.42),
                    tokens.text.on_accent.opacity(0.08),
                    hairline,
                    self.disabled,
                );
                (tokens.text.on_accent, sh, layer)
            }
            }
        };

        let disabled_fg = tokens.text.disabled;
        let footnote_sz = tokens.typography.footnote;
        let hint_color =
            if self.disabled {
                disabled_fg
            } else if !self.quiet_danger && matches!(self.variant, ButtonVariant::Primary | ButtonVariant::Destructive) {
                tokens.text.on_accent
            } else {
                tokens.text.tertiary
            };

        let mut btn = gpui_base::Button::new(self.id)
            .disabled(self.disabled)
            .selected(self.selected || self.open)
            .accessibility_label(self.label.clone())
            .relative()
            .h(height)
            .px(h_pad)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(5.0))
            .text_color(fg)
            .text_size(font_sz)
            .line_height(relative(1.25))
            .font_weight(match self.variant {
                ButtonVariant::Primary | ButtonVariant::Tinted | ButtonVariant::Destructive => {
                    FontWeight::MEDIUM
                }
                _ => FontWeight::NORMAL,
            })
            .when(self.full_width, |s| s.w_full())
            .when(!shadows.is_empty(), |s| s.shadow(shadows))
            // Keep GPUI hover/active reactivity engaged so the continuous canvas repaints on hover.
            .when(!self.disabled, |s| s.hover(|s| s).active(|s| s.opacity(0.97)))
            .focus_visible(move |s| apply_focus_ring(s, &tokens))
            .styles(move |st| st.disabled(move |d| d.text_color(disabled_fg)))
            .child(bg_layer)
            .when_some(audit, |b, a| b.child(a))
            .when_some(self.leading_icon, |this, icon| {
                this.child(div().relative().flex_shrink_0().child(icon))
            })
            .child(div().relative().child(self.label))
            .when_some(self.shortcut_hint, |this, hint| {
                this.child(
                    div()
                        .relative()
                        .text_size(footnote_sz)
                        .text_color(hint_color)
                        .child(hint),
                )
            });

        if let Some(focus) = self.focus_handle {
            btn = btn.track_focus(&focus);
        }
        if let Some(handler) = self.on_click {
            btn = btn.on_click(move |event, window, cx| handler(event, window, cx));
        }

        btn
    }
}
