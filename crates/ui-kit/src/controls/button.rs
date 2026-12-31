//! Apple HIG macOS 27 `Button` built atop `gpui_base::Button` with GPU continuous G⁴ corners
//! and dimensional Liquid Glass lens optics.
//!
//! Inherits `gpui-base` keyboard activation (Enter/Space), Tab focus traversal,
//! disabled handling, and AccessKit `Role::Button` semantics, styled with:
//! - caller-provided capsule height and exact 3:5 typography
//! - Clean flat solid / translucent Liquid Glass surfaces with crisp physical-pixel hairlines
//! - Subtle accent-tinted ambient bloom on Active Primary buttons (desaturates when Inactive)
//! - Soft keyboard-only 3.5px Focus Ring

use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, div, point, prelude::FluentBuilder, px, rgba,
};
use gpui_base::Selectable;
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid};

use crate::controls::{Icon, IconName, IconWeight};
use crate::focus::apply_focus_ring;
use crate::surface::{interactive_continuous_layer, interactive_glass_layer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    /// macOS 27 Accent-Tinted Glass button (soft translucent accent fill + accent label).
    Tinted,
    /// Apple 27 `Liquid Glass` translucent floating pill button with dual shadow & specular rim.
    Glass,
    Ghost,
    Destructive,
    /// Apple 27 `Bordered, Destructive=True` soft 14% red-tinted destructive button.
    DestructiveTinted,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    accessibility_label: Option<SharedString>,
    leading_icon: Option<AnyElement>,
    shortcut_hint: Option<SharedString>,
    variant: ButtonVariant,
    height: ControlHeight,
    disabled: bool,
    selected: bool,
    open: bool,
    full_width: bool,
    circular: bool,
    radius_override: Option<Pixels>,
    quiet_danger: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            accessibility_label: None,
            leading_icon: None,
            shortcut_hint: None,
            variant: ButtonVariant::Secondary,
            height,
            disabled: false,
            selected: false,
            open: false,
            full_width: false,
            circular: false,
            radius_override: None,
            quiet_danger: false,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Apple macOS 27 circular `?` Help button (`Buttons` → Help Button).
    ///
    /// Rendered as a true Euclidean circle (`ContinuousCornerSpec::circle`) with crisp
    /// GPU vector [`IconName::Help`]. Defaults to `25pt` diameter; customize via `.height(...)`.
    pub fn help(id: impl Into<ElementId>) -> Self {
        let h = ControlHeight::new(25).expect("25pt is a valid ControlHeight");
        Self {
            id: id.into(),
            label: "Help".into(),
            accessibility_label: Some("Help".into()),
            leading_icon: Some(
                Icon::new(IconName::Help)
                    .size(px(13.0))
                    .weight(IconWeight::Medium)
                    .into_any_element(),
            ),
            shortcut_hint: None,
            variant: ButtonVariant::Secondary,
            height: h,
            disabled: false,
            selected: false,
            open: false,
            full_width: false,
            circular: true,
            radius_override: None,
            quiet_danger: false,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Overrides the assistive-technology label independently of the visible button text.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Renders the button as an exact `H × H` Euclidean circle (ideal for circular icon buttons).
    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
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

    /// Apple 27 `Button - Liquid Glass` floating translucent glass pill with dual elevation shadow.
    pub fn glass(mut self) -> Self {
        self.variant = ButtonVariant::Glass;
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

    /// Apple 27 `Bordered, Destructive=True` soft 14% red-tinted destructive button.
    pub fn destructive_tinted(mut self) -> Self {
        self.variant = ButtonVariant::DestructiveTinted;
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

    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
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
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let font_sz = metrics.text_size;
        // Unified True Single-Sided G⁴ Continuous Capsule (`β = 40°`), or exact Euclidean circle
        // when `.circular(true)` / `Button::help(...)` is requested.
        let (radius, corner_spec) = if self.circular {
            (
                px(f32::from(height) * 0.5),
                ui_theme::ContinuousCornerSpec::circle(height),
            )
        } else {
            match self.radius_override {
                Some(r) => (r, tokens.corner(r)),
                None => (
                    ui_theme::RadiusScale::capsule(height),
                    tokens.capsule_corner(height),
                ),
            }
        };
        let audit = super::capsule_audit_box(format!("button-{}", self.id), self.label.clone(), corner_spec, metrics);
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
                if tokens.mode.is_dark() {
                    let resting = if self.selected || self.open {
                        tokens.control.accent_tinted_hover
                    } else {
                        tokens.control.accent_tinted_bg
                    };
                    let layer = interactive_glass_layer(
                        corner_spec,
                        resting,
                        resting,
                        tokens.control.accent_tinted_hover,
                        tokens.control.accent_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.accent_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.28),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (tokens.control.accent_tinted_text, Vec::new(), layer)
                } else {
                    let fg = tokens.text.on_accent;
                    let fill = if self.selected || self.open {
                        tokens.control.accent_active
                    } else {
                        tokens.control.accent
                    };
                    let sh = vec![BoxShadow {
                        color: gpui::Hsla::from(rgba(0x00000014)),
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(1.5),
                        spread_radius: px(-0.5),
                        inset: false,
                    }];
                    let layer = interactive_continuous_layer(
                        corner_spec,
                        fill,
                        tokens.control.accent_hover,
                        self.disabled,
                        Some((
                            tokens.control.accent_active.opacity(if is_active { 0.18 } else { 0.10 }),
                            hairline,
                        )),
                        None,
                    );
                    (fg, sh, layer)
                }
            }
            ButtonVariant::Secondary => {
                if self.selected {
                    // macOS 27 Toggle Button ON state: Accent-tinted fill & text
                    let layer = interactive_glass_layer(
                        corner_spec,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_hover,
                        tokens.control.accent_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.accent_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.55),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (
                        tokens.control.accent_tinted_text,
                        tokens.glass.platter_shadow.clone(),
                        layer,
                    )
                } else {
                    let base_bg = if self.open {
                        tokens.glass.platter_hover_bg
                    } else {
                        tokens.glass.platter_bg
                    };
                    let hov_top = tokens.glass.platter_hover_bg;
                    let layer = interactive_glass_layer(
                        corner_spec,
                        base_bg,
                        base_bg,
                        hov_top,
                        hov_top,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (tokens.text.primary, tokens.glass.platter_shadow.clone(), layer)
                }
            }
            ButtonVariant::Tinted => {
                let resting = if self.selected || self.open {
                    tokens.control.accent_tinted_hover
                } else {
                    tokens.control.accent_tinted_bg
                };
                let layer = interactive_glass_layer(
                    corner_spec,
                    resting,
                    resting,
                    tokens.control.accent_tinted_hover,
                    tokens.control.accent_tinted_hover,
                    gpui::transparent_black(),
                    tokens.control.accent_tinted_rim,
                    tokens.glass.platter_specular_rim.opacity(0.28),
                    tokens.glass.platter_specular_fade,
                    hairline,
                    self.disabled,
                );
                (tokens.control.accent_tinted_text, Vec::new(), layer)
            }
            ButtonVariant::Glass => {
                // Apple 27 `Liquid Glass - Regular - Small` dual shadow (`(0,1) r=8 12%` + `(0,0) r=2 10%`)
                let sh = vec![
                    BoxShadow {
                        color: gpui::Hsla::from(rgba(0x0000001A)),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    BoxShadow {
                        color: gpui::Hsla::from(rgba(0x0000001F)),
                        offset: point(px(0.0), px(1.5)),
                        blur_radius: px(8.0),
                        spread_radius: px(-1.0),
                        inset: false,
                    },
                ];
                if self.selected {
                    let layer = interactive_glass_layer(
                        corner_spec,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_hover,
                        tokens.control.accent_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.accent_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.60),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (tokens.control.accent_tinted_text, sh, layer)
                } else {
                    let glass_fill = if self.open {
                        tokens.glass.platter_hover_bg
                    } else if tokens.reduce_transparency {
                        tokens.glass.platter_bg
                    } else {
                        Hsla {
                            a: (tokens.glass.platter_bg.a * 0.76).max(0.52),
                            ..tokens.glass.platter_bg
                        }
                    };
                    let glass_top = Hsla {
                        a: (glass_fill.a + 0.14).min(0.96),
                        ..glass_fill
                    };
                    let glass_hover = tokens.glass.platter_hover_bg;
                    let glass_hover_top = Hsla {
                        a: (glass_hover.a + 0.10).min(0.98),
                        ..glass_hover
                    };
                    let layer = interactive_glass_layer(
                        corner_spec,
                        glass_top,
                        glass_fill,
                        glass_hover_top,
                        glass_hover,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (tokens.text.primary, sh, layer)
                }
            }
            ButtonVariant::DestructiveTinted => {
                let ink = tokens.destructive_ink();
                let resting = if self.selected || self.open {
                    tokens.control.destructive_tinted_hover
                } else {
                    tokens.control.destructive_tinted_bg
                };
                let layer = interactive_glass_layer(
                    corner_spec,
                    resting,
                    resting,
                    tokens.control.destructive_tinted_hover,
                    tokens.control.destructive_tinted_hover,
                    gpui::transparent_black(),
                    tokens.control.destructive_tinted_rim,
                    tokens.glass.platter_specular_rim.opacity(0.28),
                    tokens.glass.platter_specular_fade,
                    hairline,
                    self.disabled,
                );
                (ink, Vec::new(), layer)
            }
            ButtonVariant::Ghost => {
                let is_pressed_or_active = self.open || self.selected;
                let bg = if is_pressed_or_active {
                    tokens.control.fill_ghost_active
                } else {
                    gpui::transparent_black()
                };
                let hover_bg = if is_pressed_or_active {
                    tokens.control.fill_ghost_active
                } else {
                    tokens.control.fill_ghost_hover
                };
                let layer = interactive_continuous_layer(
                    corner_spec,
                    bg,
                    hover_bg,
                    self.disabled,
                    None,
                    None,
                );
                (tokens.text.primary, Vec::new(), layer)
            }
            ButtonVariant::Destructive => {
                if tokens.mode.is_dark() {
                    let ink = tokens.destructive_ink();
                    let resting = if self.selected || self.open {
                        tokens.control.destructive_tinted_hover
                    } else {
                        tokens.control.destructive_tinted_bg
                    };
                    let layer = interactive_glass_layer(
                        corner_spec,
                        resting,
                        resting,
                        tokens.control.destructive_tinted_hover,
                        tokens.control.destructive_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.destructive_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.28),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        self.disabled,
                    );
                    (ink, Vec::new(), layer)
                } else {
                    let fill = if self.selected || self.open {
                        tokens.control.destructive_active
                    } else {
                        tokens.control.destructive
                    };
                    let sh = if is_active {
                        vec![BoxShadow {
                            color: gpui::Hsla::from(rgba(0x00000014)),
                            offset: point(px(0.0), px(1.0)),
                            blur_radius: px(1.5),
                            spread_radius: px(-0.5),
                            inset: false,
                        }]
                    } else {
                        Vec::new()
                    };
                    let layer = interactive_continuous_layer(
                        corner_spec,
                        fill,
                        tokens.control.destructive_hover,
                        self.disabled,
                        Some((
                            tokens
                                .control
                                .destructive_active
                                .opacity(if is_active { 0.18 } else { 0.10 }),
                            hairline,
                        )),
                        None,
                    );
                    (tokens.text.on_accent, sh, layer)
                }
            }
            }
        };

        let disabled_fg = tokens.text.disabled;
        let trimmed = self.label.trim();
        let has_label = !trimmed.is_empty();
        // Single non-alphanumeric symbol glyphs (`‹`, `›`, `☰`, `◧`, `▢`) or empty-label icon
        // buttons stay compact circular (`H × H`) rather than stretching to `1.68 × H` text pills.
        let is_single_symbol = has_label
            && trimmed.chars().count() == 1
            && !trimmed.chars().next().is_some_and(char::is_alphanumeric)
            && self.leading_icon.is_none()
            && self.shortcut_hint.is_none();
        let is_icon_only =
            self.circular || (!has_label && self.shortcut_hint.is_none()) || is_single_symbol;
        let show_text_label = has_label && !(self.circular && self.leading_icon.is_some());
        let (label, h_pad) = super::capsule_label::centered_label_layout(self.label.clone(), metrics, fg, window, cx);
        let effective_pad = if is_icon_only { px(0.0) } else { h_pad };
        let hint_metrics = metrics;
        let hint_color =
            if self.disabled {
                disabled_fg
            } else if !self.quiet_danger && matches!(self.variant, ButtonVariant::Primary | ButtonVariant::Destructive) {
                if tokens.mode.is_dark() {
                    fg.opacity(0.82)
                } else {
                    tokens.text.on_accent
                }
            } else {
                tokens.text.tertiary
            };

        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| self.label.clone());
        let mut btn = gpui_base::Button::new(self.id)
            .disabled(self.disabled)
            .selected(self.selected || self.open)
            .accessibility_label(a11y_label)
            .relative()
            .h(height)
            .when(self.circular, |s| s.w(height).flex_shrink_0())
            .when(!self.circular, |s| s.min_w(metrics.minimum_width(!is_icon_only, grid)))
            .px(effective_pad)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(metrics.gap)
            .text_color(fg)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(font_sz)
            .line_height(metrics.line_height)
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
            .when(show_text_label, |this| this.child(label))
            .when_some(self.shortcut_hint, |this, hint| {
                this.child(
                    super::capsule_label::centered_label(hint, hint_metrics, hint_color, window, cx).text_color(hint_color),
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

/// Apple macOS 27 `SplitButton` (`Buttons` → Split Button).
///
/// Combines a primary/secondary/tinted action trigger on the left with a 1 physical-pixel hairline
/// separator and a trailing chevron dropdown trigger on the right, unified inside one Hardware G⁴
/// continuous capsule.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: SharedString,
    leading_icon: Option<AnyElement>,
    variant: ButtonVariant,
    height: ControlHeight,
    disabled: bool,
    menu_open: bool,
    on_click: Option<ClickHandler>,
    on_menu_click: Option<ClickHandler>,
}

impl SplitButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading_icon: None,
            variant: ButtonVariant::Secondary,
            height,
            disabled: false,
            menu_open: false,
            on_click: None,
            on_menu_click: None,
        }
    }

    pub fn leading_icon(mut self, icon: impl IntoElement) -> Self {
        self.leading_icon = Some(icon.into_any_element());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.variant = ButtonVariant::Secondary;
        self
    }

    pub fn tinted(mut self) -> Self {
        self.variant = ButtonVariant::Tinted;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn menu_open(mut self, open: bool) -> Self {
        self.menu_open = open;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn on_menu_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_menu_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let focus_tokens_a = tokens.clone();
        let focus_tokens_b = tokens.clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = ui_theme::RadiusScale::capsule(height);
        let corner_spec = tokens.capsule_corner(height);
        let is_active = tokens.activity.is_active();
        let disabled = self.disabled;

        let (fg, divider_color, shadows, bg_layer) = if disabled {
            (
                tokens.text.disabled,
                tokens.border.subtle,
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
        } else {
            match self.variant {
                ButtonVariant::Primary if tokens.mode.is_dark() => (
                    tokens.control.accent_tinted_text,
                    tokens.control.accent_tinted_rim,
                    Vec::new(),
                    interactive_glass_layer(
                        corner_spec,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_hover,
                        tokens.control.accent_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.accent_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.28),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ),
                ),
                ButtonVariant::Primary => (
                    tokens.text.on_accent,
                    tokens.text.on_accent.opacity(0.28),
                    vec![BoxShadow {
                        color: Hsla::from(rgba(0x00000014)),
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(1.5),
                        spread_radius: px(-0.5),
                        inset: false,
                    }],
                    interactive_continuous_layer(
                        corner_spec,
                        tokens.control.accent,
                        tokens.control.accent_hover,
                        false,
                        Some((
                            tokens
                                .control
                                .accent_active
                                .opacity(if is_active { 0.18 } else { 0.10 }),
                            hairline,
                        )),
                        None,
                    ),
                ),
                ButtonVariant::Tinted => (
                    tokens.control.accent_tinted_text,
                    tokens.control.accent_tinted_rim,
                    Vec::new(),
                    interactive_glass_layer(
                        corner_spec,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_bg,
                        tokens.control.accent_tinted_hover,
                        tokens.control.accent_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.accent_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.28),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ),
                ),
                ButtonVariant::DestructiveTinted => (
                    tokens.destructive_ink(),
                    tokens.control.destructive_tinted_rim,
                    Vec::new(),
                    interactive_glass_layer(
                        corner_spec,
                        tokens.control.destructive_tinted_bg,
                        tokens.control.destructive_tinted_bg,
                        tokens.control.destructive_tinted_hover,
                        tokens.control.destructive_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.destructive_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.24),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ),
                ),
                ButtonVariant::Destructive if tokens.mode.is_dark() => (
                    tokens.destructive_ink(),
                    tokens.control.destructive_tinted_rim,
                    Vec::new(),
                    interactive_glass_layer(
                        corner_spec,
                        tokens.control.destructive_tinted_bg,
                        tokens.control.destructive_tinted_bg,
                        tokens.control.destructive_tinted_hover,
                        tokens.control.destructive_tinted_hover,
                        gpui::transparent_black(),
                        tokens.control.destructive_tinted_rim,
                        tokens.glass.platter_specular_rim.opacity(0.24),
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ),
                ),
                ButtonVariant::Destructive => (
                    tokens.text.on_accent,
                    tokens.text.on_accent.opacity(0.28),
                    vec![BoxShadow {
                        color: Hsla::from(rgba(0x00000014)),
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(1.5),
                        spread_radius: px(-0.5),
                        inset: false,
                    }],
                    interactive_continuous_layer(
                        corner_spec,
                        tokens.control.destructive,
                        tokens.control.destructive_hover,
                        false,
                        Some((tokens.control.destructive.opacity(0.22), hairline)),
                        None,
                    ),
                ),
                ButtonVariant::Ghost => (
                    tokens.text.primary,
                    tokens.border.subtle,
                    Vec::new(),
                    interactive_continuous_layer(
                        corner_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        false,
                        None,
                        None,
                    ),
                ),
                ButtonVariant::Glass => {
                    let glass_fill = if tokens.reduce_transparency {
                        tokens.glass.platter_bg
                    } else {
                        Hsla {
                            a: (tokens.glass.platter_bg.a * 0.76).max(0.52),
                            ..tokens.glass.platter_bg
                        }
                    };
                    (
                        tokens.text.primary,
                        tokens.border.hairline,
                        tokens.glass.platter_shadow.clone(),
                        interactive_glass_layer(
                            corner_spec,
                            glass_fill,
                            glass_fill,
                            tokens.glass.platter_hover_bg,
                            tokens.glass.platter_hover_bg,
                            tokens.glass.platter_bottom_shade,
                            tokens.glass.platter_outer_rim,
                            tokens.glass.platter_specular_rim,
                            tokens.glass.platter_specular_fade,
                            hairline,
                            false,
                        ),
                    )
                }
                ButtonVariant::Secondary => (
                    tokens.text.primary,
                    tokens.border.hairline,
                    tokens.glass.platter_shadow.clone(),
                    interactive_glass_layer(
                        corner_spec,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_bottom_shade,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ),
                ),
            }
        };

        let seg_hover = match self.variant {
            ButtonVariant::Primary if tokens.mode.is_dark() => tokens.text.primary.opacity(0.08),
            ButtonVariant::Primary | ButtonVariant::Destructive if !tokens.mode.is_dark() => {
                tokens.text.on_accent.opacity(0.12)
            }
            ButtonVariant::Destructive | ButtonVariant::DestructiveTinted => {
                tokens.destructive_ink().opacity(0.10)
            }
            _ => tokens.control.fill_ghost_hover,
        };
        let (label_el, h_pad) =
            super::capsule_label::centered_label_layout(self.label.clone(), metrics, fg, window, cx);
        let main_id = ElementId::Name(format!("{}-main", self.id).into());
        let menu_id = ElementId::Name(format!("{}-menu", self.id).into());
        let chevron_w = grid.snap_even(px((f32::from(height) * 0.92).max(22.0)));

        let mut main_btn = gpui_base::Button::new(main_id)
            .disabled(disabled)
            .accessibility_label(self.label.clone())
            .relative()
            .h_full()
            .pl(h_pad)
            .pr(grid.snap(px(9.0)))
            .rounded_l(radius)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(metrics.gap)
            .text_color(fg)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .when(!disabled, |s| s.cursor_pointer().hover(move |h| h.bg(seg_hover)))
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens_a))
            .when_some(self.leading_icon, |this, icon| {
                this.child(div().relative().flex_shrink_0().child(icon))
            })
            .child(label_el);

        if let Some(handler) = self.on_click {
            main_btn = main_btn.on_click(move |ev, window, cx| handler(ev, window, cx));
        }

        let mut menu_btn = gpui_base::Button::new(menu_id)
            .disabled(disabled)
            .open(self.menu_open)
            .accessibility_label(format!("{} options", self.label))
            .relative()
            .w(chevron_w)
            .h_full()
            .rounded_r(radius)
            .flex()
            .items_center()
            .justify_center()
            .when(self.menu_open && !disabled, |s| s.bg(seg_hover))
            .when(!disabled, |s| s.cursor_pointer().hover(move |h| h.bg(seg_hover)))
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens_b))
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px((f32::from(metrics.icon_size) * 0.72).max(9.0)))
                    .weight(IconWeight::Medium)
                    .color(fg),
            );

        if let Some(handler) = self.on_menu_click {
            menu_btn = menu_btn.on_click(move |ev, window, cx| handler(ev, window, cx));
        }

        div()
            .relative()
            .h(height)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .when(!shadows.is_empty(), |s| s.shadow(shadows))
            .child(bg_layer)
            .child(main_btn)
            .child(
                div()
                    .relative()
                    .w(hairline)
                    .h(grid.snap(height * 0.56))
                    .flex_shrink_0()
                    .bg(divider_color),
            )
            .child(menu_btn)
    }
}

/// Direction for Apple macOS 27 [`ArrowButton`] (`Buttons` → `Arrow Buttons`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowDirection {
    Left,
    Right,
    Up,
    Down,
}

impl ArrowDirection {
    fn icon(self) -> IconName {
        match self {
            Self::Left => IconName::ChevronLeft,
            Self::Right => IconName::ChevronRight,
            Self::Up => IconName::ChevronUp,
            Self::Down => IconName::ChevronDown,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Left => "Previous",
            Self::Right => "Next",
            Self::Up => "Up",
            Self::Down => "Down",
        }
    }
}

/// Apple macOS 27 `ArrowButton` (`Buttons` → `Arrow Buttons`): compact circular or rounded-G⁴
/// directional step button for navigation, calendar pagers, and carousel controls.
#[derive(IntoElement)]
pub struct ArrowButton {
    id: ElementId,
    direction: ArrowDirection,
    height: ControlHeight,
    circular: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl ArrowButton {
    pub fn new(
        id: impl Into<ElementId>,
        direction: ArrowDirection,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            direction,
            height,
            circular: true,
            disabled: false,
            on_click: None,
        }
    }

    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for ArrowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let metrics = CapsuleMetrics::resolve(self.height, PhysicalPixelGrid::from_window(window));
        let fg = if self.disabled {
            tokens.text.disabled
        } else {
            tokens.text.primary
        };
        let mut btn = Button::new(self.id, "", self.height)
            .accessibility_label(self.direction.label())
            .secondary()
            .circular(self.circular)
            .disabled(self.disabled)
            .leading_icon(
                Icon::new(self.direction.icon())
                    .size(px((f32::from(metrics.icon_size) * 0.78).max(10.0)))
                    .weight(IconWeight::Medium)
                    .color(fg),
            );
        if !self.circular {
            btn = btn.radius(self.height.radius(&tokens.radius));
        }
        if let Some(handler) = self.on_click {
            btn = btn.on_click(move |ev, window, cx| handler(ev, window, cx));
        }
        btn
    }
}
