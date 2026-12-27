//! Apple Finder `TagDot` (7-color tag circles with selection-aware halo) and semantic `Badge`.

use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::FluentBuilder, px, rgba,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::surface::continuous_layer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinderTagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

impl FinderTagColor {
    pub fn color(self) -> Hsla {
        match self {
            Self::Red => Hsla::from(rgba(0xFF453AFF)),
            Self::Orange => Hsla::from(rgba(0xFF9F0AFF)),
            Self::Yellow => Hsla::from(rgba(0xFFD60AFF)),
            Self::Green => Hsla::from(rgba(0x30D158FF)),
            Self::Blue => Hsla::from(rgba(0x0A84FFFF)),
            Self::Purple => Hsla::from(rgba(0xBF5AF2FF)),
            Self::Gray => Hsla::from(rgba(0x8E8E93FF)),
        }
    }
}

#[derive(IntoElement)]
pub struct TagDot {
    tag: FinderTagColor,
    on_selection: bool,
}

impl TagDot {
    pub fn new(tag: FinderTagColor) -> Self {
        Self {
            tag,
            on_selection: false,
        }
    }

    /// Adds a crisp white halo ring when sitting atop a highlighted Accent selection row
    /// (so e.g. a Blue Finder tag remains unmistakably visible on a Blue selected row).
    pub fn on_selection(mut self, selected: bool) -> Self {
        self.on_selection = selected;
        self
    }
}

impl RenderOnce for TagDot {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let hairline = PhysicalPixelGrid::from_window(window).hairline();
        div()
            .w(px(9.0))
            .h(px(9.0))
            .flex_shrink_0()
            .rounded(px(999.0))
            .bg(self.tag.color())
            .border(if self.on_selection { px(1.0) } else { hairline })
            .border_color(if self.on_selection {
                Hsla::from(rgba(0xFFFFFFD9))
            } else {
                Hsla::from(rgba(0x00000020))
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Destructive,
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    capsule: bool,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Neutral,
            capsule: true,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn accent(mut self) -> Self {
        self.variant = BadgeVariant::Accent;
        self
    }

    pub fn success(mut self) -> Self {
        self.variant = BadgeVariant::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.variant = BadgeVariant::Warning;
        self
    }

    pub fn destructive(mut self) -> Self {
        self.variant = BadgeVariant::Destructive;
        self
    }

    pub fn capsule(mut self, capsule: bool) -> Self {
        self.capsule = capsule;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let audit = super::capsule_audit_box(format!("badge-{:?}-{}", self.variant, self.label), self.label.clone());
        let tokens = cx.theme_tokens();
        let hairline = PhysicalPixelGrid::from_window(window).hairline();
        let is_dark = tokens.mode.is_dark();
        let radius = if self.capsule {
            px(999.0)
        } else {
            tokens.radius.badge
        };

        let (bg, fg, border) = match self.variant {
            BadgeVariant::Neutral => (
                tokens.control.track_well,
                tokens.text.secondary,
                tokens.border.subtle,
            ),
            BadgeVariant::Accent => (
                tokens.control.accent_tinted_bg,
                tokens.control.accent_tinted_text,
                tokens.control.accent_tinted_rim,
            ),
            BadgeVariant::Success => {
                let c = if is_dark {
                    Hsla::from(rgba(0x30D158FF))
                } else {
                    Hsla::from(rgba(0x195F38FF))
                };
                (c.opacity(if is_dark { 0.20 } else { 0.12 }), c, c.opacity(0.24))
            }
            BadgeVariant::Warning => {
                let c = if is_dark {
                    Hsla::from(rgba(0xFF9F0AFF))
                } else {
                    Hsla::from(rgba(0x87400CFF))
                };
                (c.opacity(if is_dark { 0.20 } else { 0.12 }), c, c.opacity(0.24))
            }
            BadgeVariant::Destructive => {
                let c = tokens.destructive_ink();
                (c.opacity(if is_dark { 0.22 } else { 0.12 }), c, c.opacity(0.26))
            }
        };

        let badge_spec = if self.capsule {
            tokens.capsule_corner(px(18.0))
        } else {
            tokens.corner(tokens.radius.badge)
        };

        div()
            .relative()
            .px(px(7.0))
            .py(px(1.5))
            .rounded(radius)
            .text_size(tokens.typography.caption)
            .when(!matches!(self.variant, BadgeVariant::Neutral), |el| {
                el.font_weight(FontWeight::MEDIUM)
            })
            .text_color(fg)
            .child(continuous_layer(
                badge_spec,
                Some(bg),
                Some((border, hairline)),
                None,
            ))
            .when_some(audit, |b, a| b.child(a))
            .child(div().relative().child(self.label))
    }
}
