//! Apple macOS 27 `OverlayScrollbar` (`Scrollbars` page).
//!
//! Wraps `gpui_base::Scrollbar` with macOS-calibrated overlay pill proportions:
//! - Resting slim `6pt` rounded capsule thumb auto-hiding when idle (`Scrolling` default)
//! - Hover-widening `8pt` capsule thumb with subtle frosted track & hairline divider
//! - Supports vertical, horizontal, or dual-axis scrolling over any `ScrollHandle` / `ListState`.

use gpui::{App, ElementId, Hsla, IntoElement, RenderOnce, Window, px, rgba};
use gpui_base::{Scrollbar, ScrollbarAxis, ScrollbarHandle, ScrollbarMode, ScrollbarPlacement};
use ui_theme::ActiveThemeExt;

pub use gpui_base::{
    ScrollbarAxis as OverlayScrollbarAxis, ScrollbarMode as OverlayScrollbarMode,
    ScrollbarPlacement as OverlayScrollbarPlacement,
};

#[derive(IntoElement)]
pub struct OverlayScrollbar<H: ScrollbarHandle + Clone> {
    id: Option<ElementId>,
    handle: H,
    axis: ScrollbarAxis,
    mode: ScrollbarMode,
    placement: ScrollbarPlacement,
}

impl<H: ScrollbarHandle + Clone> OverlayScrollbar<H> {
    #[track_caller]
    pub fn vertical(handle: &H) -> Self {
        Self {
            id: Some(ElementId::CodeLocation(*std::panic::Location::caller())),
            handle: handle.clone(),
            axis: ScrollbarAxis::Vertical,
            mode: ScrollbarMode::Scrolling,
            placement: ScrollbarPlacement::BottomRight,
        }
    }

    #[track_caller]
    pub fn horizontal(handle: &H) -> Self {
        Self {
            id: Some(ElementId::CodeLocation(*std::panic::Location::caller())),
            handle: handle.clone(),
            axis: ScrollbarAxis::Horizontal,
            mode: ScrollbarMode::Scrolling,
            placement: ScrollbarPlacement::BottomRight,
        }
    }

    #[track_caller]
    pub fn both(handle: &H) -> Self {
        Self {
            id: Some(ElementId::CodeLocation(*std::panic::Location::caller())),
            handle: handle.clone(),
            axis: ScrollbarAxis::Both,
            mode: ScrollbarMode::Scrolling,
            placement: ScrollbarPlacement::BottomRight,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = placement;
        self
    }
}

impl<H: ScrollbarHandle + Clone> RenderOnce for OverlayScrollbar<H> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let is_dark = tokens.mode.is_dark();

        let (thumb, thumb_hover, thumb_active, track_hover, track_border) = if is_dark {
            (
                Hsla::from(rgba(0xFFFFFF4D)),
                Hsla::from(rgba(0xFFFFFF73)),
                Hsla::from(rgba(0xFFFFFF99)),
                Hsla::from(rgba(0xFFFFFF12)),
                Hsla::from(rgba(0xFFFFFF1A)),
            )
        } else {
            (
                Hsla::from(rgba(0x00000040)),
                Hsla::from(rgba(0x00000066)),
                Hsla::from(rgba(0x0000008C)),
                Hsla::from(rgba(0x0000000A)),
                Hsla::from(rgba(0x00000014)),
            )
        };

        let mut bar = Scrollbar::new(&self.handle)
            .axis(self.axis)
            .mode(self.mode)
            .placement(self.placement)
            .styles(move |styles| {
                styles
                    .track(|t| {
                        t.bg(gpui::transparent_black())
                            .border_color(gpui::transparent_black())
                            .width(px(14.0))
                    })
                    .track_hover(|t| t.bg(track_hover).border_color(track_border).width(px(14.0)))
                    .track_active(|t| t.bg(track_hover).border_color(track_border).width(px(14.0)))
                    .thumb(|t| {
                        t.bg(thumb)
                            .width(px(6.0))
                            .inset(px(3.0))
                            .radius(px(999.0))
                            .min_length(px(36.0))
                    })
                    .thumb_hover(|t| {
                        t.bg(thumb_hover)
                            .width(px(8.0))
                            .inset(px(3.0))
                            .radius(px(999.0))
                            .min_length(px(36.0))
                    })
                    .thumb_active(|t| {
                        t.bg(thumb_active)
                            .width(px(8.0))
                            .inset(px(3.0))
                            .radius(px(999.0))
                            .min_length(px(36.0))
                    })
            });

        if let Some(id) = self.id {
            bar = bar.id(id);
        }

        bar
    }
}
