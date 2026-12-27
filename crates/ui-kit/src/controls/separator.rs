//! Physical-pixel 1px hairline `Separator` aligned to `window.scale_factor()`.

use gpui::{App, IntoElement, RenderOnce, Styled, Window, div};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(IntoElement)]
pub struct Separator {
    orientation: SeparatorOrientation,
}

impl Default for Separator {
    fn default() -> Self {
        Self::horizontal()
    }
}

impl Separator {
    pub fn horizontal() -> Self {
        Self {
            orientation: SeparatorOrientation::Horizontal,
        }
    }

    pub fn vertical() -> Self {
        Self {
            orientation: SeparatorOrientation::Vertical,
        }
    }
}

impl RenderOnce for Separator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        let hairline = PhysicalPixelGrid::from_window(window).hairline();

        match self.orientation {
            SeparatorOrientation::Horizontal => div()
                .w_full()
                .h(hairline)
                .flex_shrink_0()
                .bg(tokens.border.hairline),
            SeparatorOrientation::Vertical => div()
                .h_full()
                .w(hairline)
                .flex_shrink_0()
                .bg(tokens.border.hairline),
        }
    }
}
