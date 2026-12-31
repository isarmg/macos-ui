//! Apple macOS 27 `ImageWell` (`Image Wells` page).
//!
//! A recessed Hardware G⁴ media drop / selection well supporting empty placeholder state
//! (crisp vector `IconName::Photo` + caption), custom preview content or swatch preview,
//! keyboard focus ring, Enter/Space selection, and optional clear (`×`) action.

use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, ExternalPaths, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, ContinuousCornerSpec, PhysicalPixelGrid};

use crate::controls::{Icon, IconName, IconWeight};
use crate::focus::apply_focus_ring;
use crate::surface::interactive_continuous_layer;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type ClearHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type FileDropHandler = Rc<dyn Fn(Vec<PathBuf>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ImageWell {
    id: ElementId,
    width: Pixels,
    height: Pixels,
    placeholder: SharedString,
    preview: Option<AnyElement>,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_clear: Option<ClearHandler>,
    on_file_drop: Option<FileDropHandler>,
}

impl ImageWell {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            width: px(160.0),
            height: px(108.0),
            placeholder: "拖放或点击选择图片".into(),
            preview: None,
            disabled: false,
            on_click: None,
            on_clear: None,
            on_file_drop: None,
        }
    }

    /// Handles real OS file drag-and-drop (`gpui::ExternalPaths`) from Explorer / Finder.
    pub fn on_file_drop(
        mut self,
        handler: impl Fn(Vec<PathBuf>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_file_drop = Some(Rc::new(handler));
        self
    }

    pub fn size(mut self, width: Pixels, height: Pixels) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Sets rendered preview content inside the well (e.g. thumbnail, artwork, or graphic).
    pub fn preview(mut self, content: impl IntoElement) -> Self {
        self.preview = Some(content.into_any_element());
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

    /// Shows a compact circular dismiss button when preview content is present, and binds
    /// Backspace/Delete while the well has keyboard focus.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ImageWell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let focus_tokens = tokens.clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let width = grid.snap(self.width);
        let height = grid.snap(self.height);
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);
        let pad = grid.snap(px(4.0));
        let inner_r = px((f32::from(radius) - f32::from(pad)).max(2.0));

        let has_preview = self.preview.is_some();
        let disabled = self.disabled;
        let bg = if disabled {
            tokens.control.input_bg_disabled
        } else {
            tokens.group_box_fill()
        };
        let hover_bg = if disabled {
            bg
        } else {
            tokens.control.fill_ghost_hover
        };

        let clear_id = ElementId::Name(format!("{}-clear", self.id).into());
        let on_clear_key = self.on_clear.clone();

        let mut well = gpui_base::Button::new(self.id)
            .disabled(disabled)
            .accessibility_label(self.placeholder.clone())
            .relative()
            .flex_shrink_0()
            .w(width)
            .h(height)
            .p(pad)
            .rounded(radius)
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .when(!disabled, |s| s.cursor_pointer().hover(|h| h))
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(interactive_continuous_layer(
                spec,
                bg,
                hover_bg,
                disabled,
                Some((tokens.control.input_border, hairline)),
                None,
            ));

        if let Some(preview) = self.preview {
            well = well.child(
                div()
                    .relative()
                    .size_full()
                    .rounded(inner_r)
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(preview),
            );
        } else {
            well = well.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .child(
                        Icon::new(IconName::Photo)
                            .size(px(24.0))
                            .weight(IconWeight::Regular)
                            .color(if disabled {
                                tokens.text.disabled
                            } else {
                                tokens.text.secondary
                            })
                            .secondary_color(if disabled {
                                tokens.text.disabled
                            } else {
                                tokens.text.tertiary
                            }),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(if disabled {
                                tokens.text.disabled
                            } else {
                                tokens.text.tertiary
                            })
                            .text_center()
                            .child(self.placeholder),
                    ),
            );
        }

        if let Some(on_click) = self.on_click {
            well = well.on_click(move |ev, window, cx| on_click(ev, window, cx));
        }

        if !disabled
            && let Some(on_drop) = self.on_file_drop
        {
            well = well
                .drag_over::<ExternalPaths>(move |style, _, _, _| style.opacity(0.86))
                .on_drop::<ExternalPaths>(move |paths, window, cx| {
                    let list = paths.paths().to_vec();
                    if !list.is_empty() {
                        on_drop(list, window, cx);
                    }
                });
        }

        if has_preview
            && !disabled
            && let Some(on_clear) = self.on_clear
        {
            let clear_bg = tokens.surface.l2_elevated;
            let clear_hover = tokens.glass.platter_hover_bg;
            let clear_rim = tokens.border.subtle;
            let x_color = tokens.text.primary;
            well = well
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "backspace" | "delete")
                        && let Some(ref handler) = on_clear_key
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        handler(window, cx);
                    }
                })
                .child(
                    gpui_base::Button::new(clear_id)
                        .focusable(false)
                        .accessibility_label("Clear image")
                        .absolute()
                        .top(px(6.0))
                        .right(px(6.0))
                        .w(px(20.0))
                        .h(px(20.0))
                        .rounded(px(10.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s)
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            on_clear(window, cx);
                        })
                        .child(interactive_continuous_layer(
                            ContinuousCornerSpec::circle(px(20.0)),
                            clear_bg,
                            clear_hover,
                            false,
                            Some((clear_rim, hairline)),
                            None,
                        ))
                        .child(
                            div()
                                .relative()
                                .child(Icon::new(IconName::Close).size(px(10.0)).color(x_color)),
                        ),
                );
        }

        well
    }
}
