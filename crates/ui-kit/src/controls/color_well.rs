//! Apple macOS 27 `ColorWell` (`NSColorWell`) and continuous GPU `ColorWheel` (`Color Picker (Wheel)`).
//!
//! Features:
//! - Interactive Liquid Glass capsule bezel highlighting in Accent color while open
//! - 12-color Apple macOS 27 adaptive system swatch palette
//! - Continuous polar GPU HSV **`ColorWheel`** + lightness slider + live `#RRGGBB` readout.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, ElementId, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels, Point, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, hsla, point,
    prelude::FluentBuilder, px, rgba,
};
use gpui_base::Selectable;
use ui_theme::{
    ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid,
    RadiusScale,
};

use crate::controls::{SegmentItem, SegmentedControl, Slider};
use crate::focus::apply_focus_ring;
use crate::overlay::{Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_glass_layer};

fn swatch_checkmark_color(swatch: Hsla) -> Hsla {
    let rgb = gpui::Rgba::from(swatch);
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * lin(rgb.r) + 0.7152 * lin(rgb.g) + 0.722 * 0.0 + 0.0722 * lin(rgb.b);
    if lum > 0.45 {
        Hsla::from(rgba(0x161B24F5))
    } else {
        gpui::white()
    }
}

/// Formats an [`Hsla`] color into uppercase `#RRGGBB`.
pub fn format_hex_rgb(color: Hsla) -> SharedString {
    let rgb = gpui::Rgba::from(color);
    let r = (rgb.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgb.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgb.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", r, g, b).into()
}

/// Computes `(hue_0_1, sat_0_1)` from pointer coordinates inside a circular color wheel.
pub(crate) fn wheel_polar_hs(mouse: Point<Pixels>, bounds: Bounds<Pixels>) -> (f32, f32) {
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let r = (w.min(h) * 0.5).max(1.0);
    let cx = f32::from(bounds.origin.x) + w * 0.5;
    let cy = f32::from(bounds.origin.y) + h * 0.5;
    let dx = f32::from(mouse.x) - cx;
    let dy = f32::from(mouse.y) - cy;
    let hue = (dy.atan2(dx).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::TAU;
    let sat = ((dx * dx + dy * dy).sqrt() / r).clamp(0.0, 1.0);
    (hue, sat)
}

type ColorChangeHandler = Rc<dyn Fn(Hsla, SharedString, &mut Window, &mut App)>;

/// Standalone Apple macOS 27 continuous GPU circular `ColorWheel` (`Color Picker (Wheel)`).
#[derive(IntoElement)]
pub struct ColorWheel {
    id: ElementId,
    color: Hsla,
    diameter: Pixels,
    on_change: Option<ColorChangeHandler>,
}

impl ColorWheel {
    pub fn new(id: impl Into<ElementId>, color: Hsla) -> Self {
        Self {
            id: id.into(),
            color,
            diameter: px(144.0),
            on_change: None,
        }
    }

    pub fn diameter(mut self, diameter: Pixels) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(Hsla, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorWheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let diameter = grid.snap_even(self.diameter.max(px(88.0)));
        let color = self.color;
        let lightness = color.l.clamp(0.18, 0.82);

        let wheel_bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_writer = wheel_bounds.clone();
        let dragging = window.use_keyed_state(
            ElementId::Name(format!("{}-wheel-drag", self.id).into()),
            cx,
            |_, _| false,
        );
        let is_dragging = *dragging.read(cx);
        let drag_down = dragging.clone();
        let drag_move = dragging.clone();
        let drag_up = dragging;
        let cb_down = self.on_change.clone();
        let cb_move = self.on_change;
        let rim_color = tokens.border.subtle;

        div()
            .id(self.id)
            .relative()
            .w(diameter)
            .h(diameter)
            .rounded(diameter * 0.5)
            .cursor_pointer()
            .child(
                canvas(
                    move |bounds, _, _| {
                        bounds_writer.set(Some(bounds));
                    },
                    move |bounds, (), window, _| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        let cx_p = f32::from(bounds.origin.x) + w * 0.5;
                        let cy_p = f32::from(bounds.origin.y) + h * 0.5;
                        let r_max = (w.min(h) * 0.5).max(1.0);

                        // Paint smooth radial HSL spectrum disk (36 hue sectors × 5 saturation rings)
                        let sectors = 36usize;
                        let rings = 5usize;
                        for ring in 0..rings {
                            let r0 = r_max * (ring as f32 / rings as f32);
                            let r1 = r_max * ((ring + 1) as f32 / rings as f32);
                            let sat = ((ring as f32 + 0.5) / rings as f32).clamp(0.0, 1.0);
                            for sec in 0..sectors {
                                let a0 = (sec as f32 / sectors as f32) * std::f32::consts::TAU;
                                let a1 =
                                    ((sec + 1) as f32 / sectors as f32) * std::f32::consts::TAU;
                                let hue = (sec as f32 + 0.5) / sectors as f32;
                                let tile_col = hsla(hue, sat, lightness, 1.0);
                                let mut pb = PathBuilder::fill();
                                pb.move_to(point(px(cx_p + r0 * a0.cos()), px(cy_p + r0 * a0.sin())));
                                pb.line_to(point(px(cx_p + r1 * a0.cos()), px(cy_p + r1 * a0.sin())));
                                pb.line_to(point(px(cx_p + r1 * a1.cos()), px(cy_p + r1 * a1.sin())));
                                pb.line_to(point(px(cx_p + r0 * a1.cos()), px(cy_p + r0 * a1.sin())));
                                pb.close();
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, tile_col);
                                }
                            }
                        }

                        // Crisp 1px circular containment rim
                        let mut rim = PathBuilder::stroke(hairline);
                        let k = r_max * 0.552_284_8;
                        rim.move_to(point(px(cx_p), px(cy_p - r_max)));
                        rim.cubic_bezier_to(
                            point(px(cx_p + r_max), px(cy_p)),
                            point(px(cx_p + k), px(cy_p - r_max)),
                            point(px(cx_p + r_max), px(cy_p - k)),
                        );
                        rim.cubic_bezier_to(
                            point(px(cx_p), px(cy_p + r_max)),
                            point(px(cx_p + r_max), px(cy_p + k)),
                            point(px(cx_p + k), px(cy_p + r_max)),
                        );
                        rim.cubic_bezier_to(
                            point(px(cx_p - r_max), px(cy_p)),
                            point(px(cx_p - k), px(cy_p + r_max)),
                            point(px(cx_p - r_max), px(cy_p + k)),
                        );
                        rim.cubic_bezier_to(
                            point(px(cx_p), px(cy_p - r_max)),
                            point(px(cx_p - r_max), px(cy_p - k)),
                            point(px(cx_p - k), px(cy_p - r_max)),
                        );
                        rim.close();
                        if let Ok(path) = rim.build() {
                            window.paint_path(path, rim_color);
                        }

                        // Active selection reticle at (hue, sat)
                        let sel_angle = color.h * std::f32::consts::TAU;
                        let sel_r = color.s.clamp(0.0, 1.0) * (r_max - 5.0);
                        let sx = cx_p + sel_r * sel_angle.cos();
                        let sy = cy_p + sel_r * sel_angle.sin();
                        let ret_r = 5.5_f32;
                        let rk = ret_r * 0.552_284_8;
                        let mut fill_ret = PathBuilder::fill();
                        fill_ret.move_to(point(px(sx), px(sy - ret_r)));
                        fill_ret.cubic_bezier_to(
                            point(px(sx + ret_r), px(sy)),
                            point(px(sx + rk), px(sy - ret_r)),
                            point(px(sx + ret_r), px(sy - rk)),
                        );
                        fill_ret.cubic_bezier_to(
                            point(px(sx), px(sy + ret_r)),
                            point(px(sx + ret_r), px(sy + rk)),
                            point(px(sx + rk), px(sy + ret_r)),
                        );
                        fill_ret.cubic_bezier_to(
                            point(px(sx - ret_r), px(sy)),
                            point(px(sx - rk), px(sy + ret_r)),
                            point(px(sx - ret_r), px(sy + rk)),
                        );
                        fill_ret.cubic_bezier_to(
                            point(px(sx), px(sy - ret_r)),
                            point(px(sx - ret_r), px(sy - rk)),
                            point(px(sx - rk), px(sy - ret_r)),
                        );
                        fill_ret.close();
                        if let Ok(path) = fill_ret.build() {
                            window.paint_path(path, color);
                        }
                        let mut ring_ret = PathBuilder::stroke(px(2.0));
                        ring_ret.move_to(point(px(sx), px(sy - ret_r)));
                        ring_ret.cubic_bezier_to(
                            point(px(sx + ret_r), px(sy)),
                            point(px(sx + rk), px(sy - ret_r)),
                            point(px(sx + ret_r), px(sy - rk)),
                        );
                        ring_ret.cubic_bezier_to(
                            point(px(sx), px(sy + ret_r)),
                            point(px(sx + ret_r), px(sy + rk)),
                            point(px(sx + rk), px(sy + ret_r)),
                        );
                        ring_ret.cubic_bezier_to(
                            point(px(sx - ret_r), px(sy)),
                            point(px(sx - rk), px(sy + ret_r)),
                            point(px(sx - ret_r), px(sy + rk)),
                        );
                        ring_ret.cubic_bezier_to(
                            point(px(sx), px(sy - ret_r)),
                            point(px(sx - ret_r), px(sy - rk)),
                            point(px(sx - rk), px(sy - ret_r)),
                        );
                        ring_ret.close();
                        if let Ok(path) = ring_ret.build() {
                            window.paint_path(path, gpui::white());
                        }

                        if !is_dragging {
                            return;
                        }
                        let dm = drag_move.clone();
                        let cb = cb_move.clone();
                        window.on_mouse_event(
                            move |event: &MouseMoveEvent, phase, window, cx| {
                                if phase != DispatchPhase::Bubble || !*dm.read(cx) {
                                    return;
                                }
                                if event.pressed_button != Some(MouseButton::Left) {
                                    dm.update(cx, |d, cx| {
                                        *d = false;
                                        cx.notify();
                                    });
                                    window.refresh();
                                    return;
                                }
                                if let Some(handler) = cb.as_ref() {
                                    let (hue, sat) = wheel_polar_hs(event.position, bounds);
                                    let next = hsla(hue, sat, lightness, 1.0);
                                    handler(next, format_hex_rgb(next), window, cx);
                                }
                            },
                        );
                        let du = drag_up.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                                return;
                            }
                            let changed = du.update(cx, |d, cx| {
                                if *d {
                                    *d = false;
                                    cx.notify();
                                    true
                                } else {
                                    false
                                }
                            });
                            if changed {
                                window.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                cx.stop_propagation();
                drag_down.update(cx, |d, cx| {
                    if !*d {
                        *d = true;
                        cx.notify();
                    }
                });
                window.refresh();
                if let (Some(bounds), Some(handler)) = (wheel_bounds.get(), cb_down.as_ref()) {
                    let (hue, sat) = wheel_polar_hs(event.position, bounds);
                    let next = hsla(hue, sat, lightness, 1.0);
                    handler(next, format_hex_rgb(next), window, cx);
                }
            })
    }
}

/// Official Apple 27 12-accent system swatches (Light & Dark adaptive from `Color Contrast`).
const APPLE_27_SWATCHES_LIGHT: &[(u32, &str)] = &[
    (0x0088FFFF, "#0088FF"), // Blue
    (0x6155F5FF, "#6155F5"), // Indigo
    (0xCB30E0FF, "#CB30E0"), // Purple
    (0xFF2D55FF, "#FF2D55"), // Pink
    (0xFF383CFF, "#FF383C"), // Red
    (0xFF8D28FF, "#FF8D28"), // Orange
    (0xFFCC00FF, "#FFCC00"), // Yellow
    (0x34C759FF, "#34C759"), // Green
    (0x00C8B3FF, "#00C8B3"), // Mint
    (0x00C3D0FF, "#00C3D0"), // Teal
    (0x00C0E8FF, "#00C0E8"), // Cyan
    (0xAC7F5EFF, "#AC7F5E"), // Brown
];

const APPLE_27_SWATCHES_DARK: &[(u32, &str)] = &[
    (0x0091FFFF, "#0091FF"), // Blue
    (0x6D7CFFFF, "#6D7CFF"), // Indigo
    (0xDB34F2FF, "#DB34F2"), // Purple
    (0xFF375FFF, "#FF375F"), // Pink
    (0xFF4245FF, "#FF4245"), // Red
    (0xFF9230FF, "#FF9230"), // Orange
    (0xFFD600FF, "#FFD600"), // Yellow
    (0x30D158FF, "#30D158"), // Green
    (0x00DAC3FF, "#00DAC3"), // Mint
    (0x00D2E0FF, "#00D2E0"), // Teal
    (0x3CD3FEFF, "#3CD3FE"), // Cyan
    (0xB78A66FF, "#B78A66"), // Brown
];

#[derive(IntoElement)]
pub struct ColorWell {
    id: ElementId,
    height: ControlHeight,
    color: Hsla,
    hex_label: Option<SharedString>,
    show_wheel: bool,
    on_change: Option<ColorChangeHandler>,
}

impl ColorWell {
    pub fn new(id: impl Into<ElementId>, color: Hsla, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            height,
            color,
            hex_label: None,
            show_wheel: true,
            on_change: None,
        }
    }

    pub fn hex_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hex_label = Some(label.into());
        self
    }

    /// Enables or hides the continuous HSV `ColorWheel` tab inside the color picker popover.
    pub fn show_wheel(mut self, show: bool) -> Self {
        self.show_wheel = show;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(Hsla, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorWell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let inset = grid.snap(metrics.height * 0.16);
        let swatch_h = px(f32::from(height) - 2.0 * f32::from(inset));
        let radius = RadiusScale::capsule(height);
        let spec = tokens.capsule_corner(height);
        let swatch_spec = tokens.concentric_capsule_corner(height, inset);
        let selected_hex = self.hex_label.clone();
        let show_wheel = self.show_wheel;

        let tab_state = window.use_keyed_state(
            ElementId::Name(format!("{}-picker-tab", self.id).into()),
            cx,
            |_, _| SharedString::from("swatches"),
        );

        let top = tokens.glass.platter_bg;
        let bot = Hsla {
            a: (top.a * 0.90).max(0.20),
            ..top
        };
        let hov_top = tokens.glass.platter_hover_bg;
        let hov_bot = Hsla {
            a: (hov_top.a * 0.92).max(0.25),
            ..hov_top
        };

        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let focus_tokens = tokens.clone();
        let label_normal = self.hex_label.clone().map(|hex| {
            super::capsule_label::centered_label_layout(
                hex,
                metrics,
                tokens.text.secondary,
                window,
                cx,
            )
        });
        let open_fg = if tokens.mode.is_dark() {
            tokens.control.accent_tinted_text
        } else {
            tokens.text.on_accent
        };
        let label_open = self.hex_label.clone().map(|hex| {
            super::capsule_label::centered_label_layout(
                hex,
                metrics,
                open_fg,
                window,
                cx,
            )
        });
        let min_w = metrics.minimum_width(true, grid);
        let swatch_color = self.color;

        let on_change = self.on_change;
        let pop_id = self.id.clone();

        Popover::new(self.id)
            .anchor(PopoverAnchor::BottomLeft)
            .arrow(true)
            .trigger_with(move |is_open, _window, _cx| {
                let (bg_layer, label_opt, label_fg) = if is_open {
                    if tokens.mode.is_dark() {
                        (
                            interactive_glass_layer(
                                spec,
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
                            label_open,
                            open_fg,
                        )
                    } else {
                        (
                            interactive_glass_layer(
                                spec,
                                tokens.control.accent_hi,
                                tokens.control.accent,
                                tokens.control.accent_hi,
                                tokens.control.accent_hover,
                                gpui::black().opacity(0.14),
                                tokens.glass.platter_outer_rim,
                                tokens.text.on_accent.opacity(0.50),
                                tokens.text.on_accent.opacity(0.12),
                                hairline,
                                false,
                            ),
                            label_open,
                            open_fg,
                        )
                    }
                } else {
                    (
                        interactive_glass_layer(
                            spec,
                            top,
                            bot,
                            hov_top,
                            hov_bot,
                            tokens.glass.platter_bottom_shade,
                            tokens.glass.platter_outer_rim,
                            tokens.glass.platter_specular_rim,
                            tokens.glass.platter_specular_fade,
                            hairline,
                            false,
                        ),
                        label_normal,
                        tokens.text.secondary,
                    )
                };

                gpui_base::Button::new(trigger_id)
                    .open(is_open)
                    .accessibility_label("Color Well")
                    .relative()
                    .h(height)
                    .p(inset)
                    .rounded(radius)
                    .shadow(tokens.glass.platter_shadow.clone())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .hover(|s| s)
                    .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    .child(bg_layer)
                    .child(
                        div()
                            .relative()
                            .w(metrics.height * 1.04)
                            .h(swatch_h)
                            .rounded(px(f32::from(swatch_h) * 0.5))
                            .child(continuous_layer(
                                swatch_spec,
                                Some(swatch_color),
                                Some((Hsla::from(rgba(0x0000002C)), hairline)),
                                None,
                            )),
                    )
                    .when_some(label_opt, |el, (label, pad)| {
                        el.pr(pad).min_w(min_w).text_color(label_fg).child(label)
                    })
            })
            .content(move |_, window, cx| {
                let pop_entity = cx.entity().clone();
                let t = cx.theme_tokens().clone();
                let hl = PhysicalPixelGrid::from_window(window).hairline();
                let active_tab = tab_state.read(cx).clone();
                let tab_for_seg = tab_state.clone();
                let seg_h = ControlHeight::new(20).expect("20pt valid height");

                let mut panel = div()
                    .w(px(196.0))
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(9.0));

                if show_wheel {
                    panel = panel.child(
                        SegmentedControl::new(
                            ElementId::Name(format!("{}-picker-mode", pop_id).into()),
                            [
                                SegmentItem::new("swatches", "色板"),
                                SegmentItem::new("wheel", "色轮"),
                            ],
                            active_tab.clone(),
                            seg_h,
                        )
                        .on_change(move |next, window, cx| {
                            tab_for_seg.update(cx, |s, cx| {
                                *s = next.clone();
                                cx.notify();
                            });
                            window.refresh();
                        }),
                    );
                } else {
                    panel = panel.child(
                        div()
                            .text_size(t.typography.caption)
                            .text_color(t.text.secondary)
                            .child("macOS 系统色板"),
                    );
                }

                if show_wheel && active_tab.as_ref() == "wheel" {
                    let wheel_cb = on_change.clone();
                    let light_cb = on_change.clone();
                    let current_l = swatch_color.l.clamp(0.18, 0.82);
                    let norm_l = ((current_l - 0.18) / (0.82 - 0.18)).clamp(0.0, 1.0);
                    let hex_now = format_hex_rgb(swatch_color);

                    panel = panel
                        .child(
                            div().w_full().flex().justify_center().child({
                                let mut wheel = ColorWheel::new(
                                    ElementId::Name(format!("{}-wheel", pop_id).into()),
                                    swatch_color,
                                )
                                .diameter(px(140.0));
                                if let Some(h) = wheel_cb {
                                    wheel = wheel.on_change(move |c, hex, w, cx| h(c, hex, w, cx));
                                }
                                wheel
                            }),
                        )
                        .child({
                            let mut sl = Slider::new(
                                ElementId::Name(format!("{}-wheel-lightness", pop_id).into()),
                                norm_l,
                            )
                            .label("亮度")
                            .readout(hex_now);
                            if let Some(h) = light_cb {
                                sl = sl.on_change(move |v, w, cx| {
                                    let l = 0.18 + v * (0.82 - 0.18);
                                    let next = hsla(swatch_color.h, swatch_color.s, l, 1.0);
                                    h(next, format_hex_rgb(next), w, cx);
                                });
                            }
                            sl
                        });
                    return panel;
                }

                let swatches = if t.mode.is_dark() {
                    APPLE_27_SWATCHES_DARK
                } else {
                    APPLE_27_SWATCHES_LIGHT
                };
                let cur_rgb = gpui::Rgba::from(swatch_color);
                let mut swatches_row = div().flex().flex_row().flex_wrap().gap(px(8.0));
                for (idx, &(hex_u32, hex_str)) in swatches.iter().enumerate() {
                    let sw_color = Hsla::from(rgba(hex_u32));
                    let light_hex = APPLE_27_SWATCHES_LIGHT[idx].1;
                    let dark_hex = APPLE_27_SWATCHES_DARK[idx].1;
                    let is_active_swatch = if let Some(h) = selected_hex.as_deref() {
                        h.eq_ignore_ascii_case(light_hex) || h.eq_ignore_ascii_case(dark_hex)
                    } else {
                        let sw_rgb = gpui::Rgba::from(sw_color);
                        (cur_rgb.r - sw_rgb.r).abs() < 0.04
                            && (cur_rgb.g - sw_rgb.g).abs() < 0.04
                            && (cur_rgb.b - sw_rgb.b).abs() < 0.04
                    };
                    let handler = on_change.clone();
                    let pop_close = pop_entity.clone();
                    let sw_id = ElementId::Name(format!("{}-sw-{}", pop_id, idx).into());

                    let sw_d = PhysicalPixelGrid::from_window(window).snap_even(px(20.0));
                    swatches_row = swatches_row.child(
                        div()
                            .id(sw_id)
                            .relative()
                            .w(sw_d)
                            .h(sw_d)
                            .rounded(sw_d * 0.5)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .child(continuous_layer(
                                ContinuousCornerSpec::circle(sw_d),
                                Some(sw_color),
                                Some((Hsla::from(rgba(0x00000028)), hl)),
                                None,
                            ))
                            .when(is_active_swatch, |el| {
                                el.child(
                                    div().relative().child(
                                        canvas(
                                            |_, _, _| (),
                                            move |bounds, (), window, _| {
                                                let ox = f32::from(bounds.origin.x);
                                                let oy = f32::from(bounds.origin.y);
                                                let w = f32::from(bounds.size.width);
                                                let h = f32::from(bounds.size.height);
                                                let check_color = swatch_checkmark_color(sw_color);
                                                crate::controls::icon::paint_rounded_checkmark(
                                                    window,
                                                    (ox + w * 0.20, oy + h * 0.54),
                                                    (ox + w * 0.43, oy + h * 0.75),
                                                    (ox + w * 0.82, oy + h * 0.27),
                                                    1.7,
                                                    check_color,
                                                );
                                            },
                                        )
                                        .w(px(10.0))
                                        .h(px(10.0)),
                                    ),
                                )
                            })
                            .on_click(move |_, window, cx| {
                                pop_close.update(cx, |s, cx| s.dismiss(window, cx));
                                if let Some(ref h) = handler {
                                    h(sw_color, SharedString::from(hex_str), window, cx);
                                }
                            }),
                    );
                }

                panel = panel.child(swatches_row);
                panel
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    #[test]
    fn hex_formatter_and_wheel_polar_mapping_are_accurate() {
        assert_eq!(format_hex_rgb(Hsla::from(rgba(0x0088FFFF))).as_ref(), "#0088FF");
        let b = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(100.0), px(100.0)),
        };
        let (h_center, s_center) = wheel_polar_hs(point(px(50.0), px(50.0)), b);
        assert!(s_center < 0.01 && h_center.is_finite());
        let (h_right, s_right) = wheel_polar_hs(point(px(100.0), px(50.0)), b);
        assert!(h_right < 0.02 || h_right > 0.98);
        assert!((s_right - 1.0).abs() < 0.02);
    }
}
