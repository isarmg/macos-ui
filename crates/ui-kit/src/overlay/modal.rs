//! L2 elevated macOS 27 `Modal` / Alert Sheet backed by `gpui_base::Dialog` and `DialogHandle`.
//!
//! Inherits `gpui-base`'s focus trap, Escape/backdrop dismissal, and ARIA dialog semantics,
//! styled with macOS 27 `24pt` G⁴ continuous Liquid Glass corners, optional leading `0.2237×S`
//! G⁴ App Icon squircle, dual-corner 135°/315° specular rim, and restrained 180ms reveal motion.

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ElementId, FocusHandle, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, prelude::FluentBuilder, px, size,
};
use ui_theme::{ActiveThemeExt, MotionCurve, PhysicalPixelGrid};

use crate::surface::l2_elevated_panel;

pub use gpui_base::DialogHandle as ModalHandle;

type ConfirmHandler = Box<dyn Fn(&mut Window, &mut App) -> bool>;

#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    handle: ModalHandle,
    title: SharedString,
    description: Option<SharedString>,
    icon_glyph: Option<SharedString>,
    width: Pixels,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_confirm: Option<ConfirmHandler>,
    initial_focus: Option<FocusHandle>,
    opaque_surface: bool,
}

impl Modal {
    pub fn new(
        id: impl Into<ElementId>,
        handle: ModalHandle,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            handle,
            title: title.into(),
            description: None,
            icon_glyph: None,
            width: px(400.0),
            body: None,
            footer: None,
            on_confirm: None,
            initial_focus: None,
            opaque_surface: false,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Displays a macOS 27 `42×42px` G⁴ App Icon squircle (`0.2237×S`) beside the title & description.
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon_glyph = Some(glyph.into());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    pub fn initial_focus(mut self, focus: FocusHandle) -> Self {
        self.initial_focus = Some(focus);
        self
    }

    /// Handle an unclaimed Enter. Return true to dismiss the dialog.
    pub fn on_confirm(mut self, handler: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.on_confirm = Some(Box::new(handler));
        self
    }

    /// Use an opaque elevated panel for high-consequence confirmations.
    /// The backdrop scrim and layered shadow are preserved, but text beneath
    /// the sheet cannot show through and interfere with the confirmation copy.
    pub fn opaque_surface(mut self, opaque: bool) -> Self {
        self.opaque_surface = opaque;
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut tokens = cx.theme_tokens().clone();
        if self.opaque_surface {
            tokens.surface.l2_elevated.a = 1.0;
        }
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        // Snap padding and icon size to exact physical pixels for 0px drift at 125%/150% DPI.
        let modal_pad = grid.snap(px(12.0));
        let header_pad = grid.snap(px(4.0));
        let icon_inset = modal_pad + header_pad;
        let icon_size = grid.snap_even(px(42.0));
        let icon_spec = tokens.corner(tokens.radius.modal).inset(icon_inset);
        let icon_fill = tokens.control.accent;
        let icon_outer_rim = tokens.glass.platter_outer_rim;
        let icon_specular = tokens.text.on_accent.opacity(0.55);

        let inner = div()
            .w(grid.snap(self.width))
            .p(modal_pad)
            .flex()
            .flex_col()
            .gap(modal_pad)
            .child(
                div()
                    .px(header_pad)
                    .pt(header_pad)
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(14.0))
                    .when_some(self.icon_glyph, |row, glyph| {
                        row.child(
                            div()
                                .relative()
                                .w(icon_size)
                                .h(icon_size)
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(tokens.typography.title2)
                                .text_color(tokens.text.on_accent)
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, _| {
                                            let outer_bounds = Bounds {
                                                origin: point(
                                                    bounds.origin.x - icon_inset,
                                                    bounds.origin.y - icon_inset,
                                                ),
                                                size: size(
                                                    bounds.size.width + icon_inset * 2.0,
                                                    bounds.size.height + icon_inset * 2.0,
                                                ),
                                            };
                                            if let Some(fill_path) =
                                                icon_spec.build_fill_path(outer_bounds)
                                            {
                                                window.paint_path(fill_path, icon_fill);
                                            }
                                            if icon_outer_rim.a > 0.001
                                                && let Some(rim_path) = icon_spec
                                                    .build_stroke_path(outer_bounds, hairline)
                                            {
                                                window.paint_path(rim_path, icon_outer_rim);
                                            }
                                            if icon_specular.a > 0.001
                                                && let Some(inner_path) = icon_spec
                                                    .build_inset_stroke_path(
                                                        outer_bounds,
                                                        hairline,
                                                        hairline,
                                                    )
                                            {
                                                let a = (icon_specular.a * 0.38).min(0.65);
                                                window.paint_path(
                                                    inner_path,
                                                    icon_specular.opacity(a),
                                                );
                                            }
                                        },
                                    )
                                    .absolute()
                                    .inset_0(),
                                )
                                .child(div().relative().child(glyph)),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.subheading)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(tokens.text.primary)
                                    .child(self.title.clone()),
                            )
                            .when_some(self.description, |this, desc| {
                                this.child(
                                    div()
                                        .text_size(tokens.typography.body_sm)
                                        .text_color(tokens.text.secondary)
                                        .child(desc),
                                )
                            }),
                    ),
            )
            .when_some(self.body, |this, body| this.child(body))
            .when_some(self.footer, |this, footer| {
                this.child(
                    div()
                        .pt(px(2.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .child(footer),
                )
            });

        // Block presses only inside the sheet. The rest of the viewport is the backdrop.
        let sheet = l2_elevated_panel(&tokens, grid, tokens.radius.modal, inner).occlude();

        let animated_sheet = if tokens.motion.reduced {
            sheet.into_any_element()
        } else {
            let anim_id = ElementId::Name(format!("{}-modal-reveal", self.id).into());
            div()
                .child(sheet)
                .with_animation(
                    anim_id,
                    Animation::new(tokens.motion.gentle).with_easing(MotionCurve::eval_ease_out),
                    |el, delta| el.opacity(0.2 + 0.8 * delta),
                )
                .into_any_element()
        };

        let backdrop = div().size_full().bg(tokens.surface.modal_scrim);

        gpui_base::Dialog::new(cx)
            .handle(self.handle)
            .when_some(self.initial_focus, |dialog, focus| {
                let previous = window.use_keyed_state(
                    ElementId::Name(format!("{}-previous-focus", self.id).into()),
                    cx,
                    |_, _| None::<FocusHandle>,
                );
                dialog.on_open_change(move |open, _, window, cx| {
                    if open {
                        let current = window.focused(cx);
                        previous.update(cx, |slot, _| *slot = current);
                        window.focus(&focus, cx);
                    } else if let Some(handle) = previous.update(cx, |slot, _| slot.take()) {
                        window.focus(&handle, cx);
                    } else {
                        window.blur(cx);
                    }
                })
            })
            .accessibility_label(self.title)
            .when_some(self.on_confirm, |dialog, confirm| {
                dialog.on_ok(move |_, window, cx| confirm(window, cx))
            })
            .close_on_escape(true)
            .close_on_backdrop_press(true)
            .backdrop(backdrop)
            .popup(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(animated_sheet),
            )
    }
}
