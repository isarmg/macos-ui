//! L2 elevated macOS 27 `Modal`, Window Sheet, and Stacked Alert backed by `gpui_base::Dialog`
//! and `DialogHandle`.
//!
//! Inherits `gpui-base`'s focus trap, Escape/backdrop dismissal, and ARIA dialog semantics,
//! styled with macOS 27 `26pt` G⁴ continuous Liquid Glass corners, concentric OS 27 [`AppIcon`],
//! dual-corner 135°/315° specular rim, and restrained 180ms reveal motion.

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, FocusHandle, Focusable,
    FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, MotionCurve, PhysicalPixelGrid};

use crate::controls::{AppIcon, AppIconStyle, IconName};
use crate::surface::{continuous_layer, l2_elevated_panel};

pub use gpui_base::DialogHandle as ModalHandle;

type ConfirmHandler = Box<dyn Fn(&mut Window, &mut App) -> bool>;

enum ModalIcon {
    Glyph(SharedString),
    Symbol(IconName),
}

#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    handle: ModalHandle,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<ModalIcon>,
    icon_style: AppIconStyle,
    width: Pixels,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    stacked_footer: bool,
    sheet: bool,
    on_confirm: Option<ConfirmHandler>,
    initial_focus: Option<FocusHandle>,
    opaque_surface: bool,
    backdrop_radius: Pixels,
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
            icon: None,
            icon_style: AppIconStyle::Light,
            width: px(400.0),
            body: None,
            footer: None,
            stacked_footer: false,
            sheet: false,
            on_confirm: None,
            initial_focus: None,
            opaque_surface: false,
            backdrop_radius: px(0.0),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Apple 27 Alerts naming alias (`Change log 27.0.0`: renamed `Description` to `Message`).
    pub fn message(self, message: impl Into<SharedString>) -> Self {
        self.description(message)
    }

    /// Displays a macOS 27 `42×42px` concentric OS 27 App Icon beside the title & description.
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(ModalIcon::Glyph(glyph.into()));
        self
    }

    /// Displays a crisp vector [`IconName`] inside the concentric OS 27 [`AppIcon`].
    pub fn icon_symbol(mut self, symbol: IconName) -> Self {
        self.icon = Some(ModalIcon::Symbol(symbol));
        self
    }

    /// Sets the OS 27 [`AppIconStyle`] (`Light`, `Dark`, or `Tinted`).
    pub fn icon_style(mut self, style: AppIconStyle) -> Self {
        self.icon_style = style;
        self
    }

    /// Apple macOS 27 Window Sheet presentation: descends from the top edge of the host window
    /// rather than floating centered in the viewport.
    pub fn sheet(mut self, sheet: bool) -> Self {
        self.sheet = sheet;
        self
    }

    /// Apple macOS 27 Stacked Alert footer layout: lays out footer actions vertically at full width.
    pub fn stacked_footer(mut self, stacked: bool) -> Self {
        self.stacked_footer = stacked;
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

    /// Rounds the backdrop scrim with an Apple G⁴ continuous contour (for custom transparent G⁴
    /// frameless windows so the dark scrim never paints outside the rounded outer window corners).
    pub fn backdrop_radius(mut self, radius: Pixels) -> Self {
        self.backdrop_radius = radius;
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
        // Snap padding and icon size to exact physical pixels for 0px drift at 125%/150% DPI.
        let modal_pad = grid.snap(px(12.0));
        let header_pad = grid.snap(px(4.0));
        let icon_inset = modal_pad + header_pad;
        let icon_size = grid.snap_even(px(42.0));
        let outer_spec = tokens.corner(tokens.radius.modal);
        let stacked_footer = self.stacked_footer;
        let is_sheet = self.sheet;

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
                    .when_some(self.icon, |row, icon| {
                        let app_icon = match icon {
                            ModalIcon::Glyph(g) => AppIcon::glyph(g),
                            ModalIcon::Symbol(sym) => AppIcon::new(sym),
                        }
                        .size(icon_size)
                        .style(self.icon_style)
                        .concentric_inset(outer_spec, icon_inset);
                        row.child(app_icon)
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
                this.child(if stacked_footer {
                    div()
                        .pt(px(2.0))
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(footer)
                } else {
                    div()
                        .pt(px(2.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .child(footer)
                })
            });

        // Block presses only inside the sheet. The rest of the viewport is the backdrop.
        let panel = l2_elevated_panel(&tokens, grid, tokens.radius.modal, inner).occlude();

        let animated_sheet = if tokens.motion.reduced {
            panel.into_any_element()
        } else {
            let anim_id = ElementId::Name(format!("{}-modal-reveal", self.id).into());
            div()
                .child(panel)
                .with_animation(
                    anim_id,
                    Animation::new(tokens.motion.gentle).with_easing(MotionCurve::eval_ease_out),
                    move |el, delta| {
                        let el = el.opacity(0.2 + 0.8 * delta);
                        if is_sheet {
                            el.mt(px(-14.0 * (1.0 - delta)))
                        } else {
                            el
                        }
                    },
                )
                .into_any_element()
        };

        let backdrop = div()
            .relative()
            .size_full()
            .occlude()
            .when(self.backdrop_radius > px(0.5), |el| {
                el.child(continuous_layer(
                    tokens.corner(self.backdrop_radius),
                    Some(tokens.surface.modal_scrim),
                    None,
                    None,
                ))
            })
            .when(self.backdrop_radius <= px(0.5), |el| {
                el.bg(tokens.surface.modal_scrim)
            });

        let previous = window.use_keyed_state(
            ElementId::Name(format!("{}-previous-focus", self.id).into()),
            cx,
            |_, _| None::<FocusHandle>,
        );
        let dialog_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-dialog-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let focus_on_open = self.initial_focus.unwrap_or_else(|| dialog_focus.clone());
        let layer_id: SharedString = format!("modal-{}", self.id).into();
        let overlay_guard = window.use_keyed_state(
            ElementId::Name(format!("{}-overlay-guard", self.id).into()),
            cx,
            |_, _| None::<super::layer_stack::OverlayGuard>,
        );

        let is_open_now = self.handle.is_open();
        if is_open_now && overlay_guard.read(cx).is_none() {
            if let Some(stack) = cx.try_global::<super::layer_stack::OverlayStack>() {
                let guard = stack.acquire(layer_id.clone());
                overlay_guard.update(cx, |slot, _| *slot = Some(guard));
            }
        } else if !is_open_now && overlay_guard.read(cx).is_some() {
            overlay_guard.update(cx, |slot, _| *slot = None);
        }

        let (stack_index, is_topmost) = cx
            .try_global::<super::layer_stack::OverlayStack>()
            .map(|s| (s.index_of(&layer_id).unwrap_or(0), s.is_topmost(&layer_id)))
            .unwrap_or((0, true));

        let guard_for_change = overlay_guard.clone();
        let layer_id_for_change = layer_id.clone();
        let layer_id_for_cancel = layer_id;

        gpui_base::Dialog::new(cx)
            .handle(self.handle)
            .stacked_layer(stack_index, stack_index, is_topmost)
            .focus_handle(dialog_focus)
            .on_cancel(move |_, _, cx| {
                cx.try_global::<super::layer_stack::OverlayStack>()
                    .is_none_or(|s| s.is_topmost(&layer_id_for_cancel))
            })
            .on_open_change(move |open, _, window, cx| {
                if open {
                    if let Some(stack) = cx.try_global::<super::layer_stack::OverlayStack>() {
                        let guard = stack.acquire(layer_id_for_change.clone());
                        guard_for_change.update(cx, |slot, _| *slot = Some(guard));
                    }
                    let current = window.focused(cx);
                    previous.update(cx, |slot, _| *slot = current);
                    window.focus(&focus_on_open, cx);
                } else {
                    guard_for_change.update(cx, |slot, _| *slot = None);
                    if let Some(handle) = previous.update(cx, |slot, _| slot.take()) {
                        window.focus(&handle, cx);
                    } else {
                        window.blur(cx);
                    }
                }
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
                    .justify_center()
                    .when(is_sheet, |s| s.items_start().pt(px(28.0)))
                    .when(!is_sheet, |s| s.items_center())
                    .child(animated_sheet),
            )
    }
}

type SaveHandler = std::rc::Rc<dyn Fn(SharedString, SharedString, &mut Window, &mut App)>;
type LocationChangeHandler = std::rc::Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Apple macOS 27 `SaveDialog` template (`Dialogs` → `Save Dialog Light | Dark`).
///
/// Built atop [`Modal::sheet(true)`] with standard Save As filename field, destination folder
/// `PopUpButton`, expandable `DisclosureButton` details section, and Cancel / Save footer.
#[derive(IntoElement)]
pub struct SaveDialog {
    id: ElementId,
    handle: ModalHandle,
    filename_state: gpui::Entity<gpui_base::input::InputState>,
    locations: Vec<crate::controls::PopUpOption>,
    selected_location: SharedString,
    on_location_change: Option<LocationChangeHandler>,
    on_save: Option<SaveHandler>,
    backdrop_radius: Pixels,
}

impl SaveDialog {
    pub fn new(
        id: impl Into<ElementId>,
        handle: ModalHandle,
        filename_state: &gpui::Entity<gpui_base::input::InputState>,
        locations: impl IntoIterator<Item = crate::controls::PopUpOption>,
        selected_location: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            handle,
            filename_state: filename_state.clone(),
            locations: locations.into_iter().collect(),
            selected_location: selected_location.into(),
            on_location_change: None,
            on_save: None,
            backdrop_radius: px(0.0),
        }
    }

    pub fn on_location_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_location_change = Some(std::rc::Rc::new(handler));
        self
    }

    pub fn on_save(
        mut self,
        handler: impl Fn(SharedString, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_save = Some(std::rc::Rc::new(handler));
        self
    }

    pub fn backdrop_radius(mut self, radius: Pixels) -> Self {
        self.backdrop_radius = radius;
        self
    }
}

impl RenderOnce for SaveDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let ctrl_h = ui_theme::ControlHeight::new(25).expect("25pt valid");
        let cancel_handle = self.handle.clone();
        let save_handle = self.handle.clone();
        let loc_now = self.selected_location.clone();
        let loc_for_save = self.selected_location.clone();
        let fn_state_save = self.filename_state.clone();
        let fn_state_enter = self.filename_state.clone();
        let on_save_btn = self.on_save.clone();
        let on_save_enter = self.on_save;
        let loc_for_enter = self.selected_location.clone();

        let expanded_state = window.use_keyed_state(
            ElementId::Name(format!("{}-save-expanded", self.id).into()),
            cx,
            |_, _| false,
        );
        let expanded = *expanded_state.read(cx);
        let exp_toggle = expanded_state.clone();

        let mut popup = crate::controls::PopUpButton::new(
            ElementId::Name(format!("{}-loc-popup", self.id).into()),
            self.locations,
            loc_now,
            ctrl_h,
        );
        if let Some(cb) = self.on_location_change {
            popup = popup.on_change(move |v, w, cx| cb(v, w, cx));
        }

        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(64.0))
                            .flex_shrink_0()
                            .text_right()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("存储为："),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            crate::controls::TextField::new(
                                ElementId::Name(format!("{}-filename", self.id).into()),
                                &self.filename_state,
                                ctrl_h,
                            )
                            .clearable(true),
                        ),
                    )
                    .child(
                        crate::controls::DisclosureButton::new(
                            ElementId::Name(format!("{}-save-disc", self.id).into()),
                            expanded,
                            ctrl_h,
                        )
                        .on_toggle(move |next, _, w, cx| {
                            exp_toggle.update(cx, |e, cx| {
                                *e = next;
                                cx.notify();
                            });
                            w.refresh();
                        }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(64.0))
                            .flex_shrink_0()
                            .text_right()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("位置："),
                    )
                    .child(div().flex_1().min_w_0().child(popup)),
            )
            .when(expanded, |col| {
                let hairline = PhysicalPixelGrid::from_window(window).hairline();
                let det_spec = tokens.corner(tokens.radius.card);
                col.child(
                    div()
                        .relative()
                        .ml(px(74.0))
                        .p(px(10.0))
                        .child(continuous_layer(
                            det_spec,
                            Some(tokens.group_box_fill()),
                            Some((tokens.border.subtle, hairline)),
                            None,
                        ))
                        .child(
                            div()
                                .relative()
                                .text_size(tokens.typography.caption)
                                .text_color(tokens.text.secondary)
                                .child("扩展选项：自动保留硬件 G⁴ 矢量与 UTF-8 编码，覆盖同名文件前将提示确认。"),
                        ),
                )
            });

        let fn_focus = self.filename_state.focus_handle(cx);
        Modal::new(self.id.clone(), self.handle, "存储文档")
            .sheet(true)
            .width(px(430.0))
            .initial_focus(fn_focus)
            .backdrop_radius(self.backdrop_radius)
            .icon_symbol(IconName::Document)
            .icon_style(AppIconStyle::Light)
            .on_confirm(move |window, cx| {
                if fn_state_enter.read(cx).is_composing() {
                    return false;
                }
                if let Some(ref handler) = on_save_enter {
                    let name = fn_state_enter.read(cx).value();
                    handler(name, loc_for_enter.clone(), window, cx);
                }
                true
            })
            .body(body)
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        crate::controls::Button::new(
                            ElementId::Name(format!("{}-cancel", self.id).into()),
                            "取消",
                            ctrl_h,
                        )
                        .secondary()
                        .on_click(move |_, w, cx| cancel_handle.close(w, cx)),
                    )
                    .child(
                        crate::controls::Button::new(
                            ElementId::Name(format!("{}-confirm", self.id).into()),
                            "存储",
                            ctrl_h,
                        )
                        .primary()
                        .on_click(move |_, w, cx| {
                            if let Some(ref handler) = on_save_btn {
                                let name = fn_state_save.read(cx).value();
                                handler(name, loc_for_save.clone(), w, cx);
                            }
                            save_handle.close(w, cx);
                        }),
                    ),
            )
    }
}
