//! Extensible SVG icon rendering (`SvgIcon`):
//! - [`SvgIcon::asset`] loads any external `.svg` registered with GPUI's `AssetSource`
//! - [`SvgIcon::from_path_data`] parses standard SVG `d="..."` commands (`M/m/L/l/H/h/V/v/C/c/Q/q/Z/z`)
//!   directly into a GPU `PathBuilder` contour, enabling custom icons in single-binary apps with zero
//!   external files or extra crate dependencies.

use gpui::{
    App, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, px, svg,
};
use ui_theme::ActiveThemeExt;

#[derive(Clone, Debug)]
enum SvgSource {
    Asset(SharedString),
    PathData {
        data: SharedString,
        view_box: f32,
        stroke_width: Option<f32>,
    },
}

/// Custom SVG icon component supplementing the built-in SF-Symbols [`super::Icon`] enum.
#[derive(IntoElement)]
pub struct SvgIcon {
    source: SvgSource,
    size: Pixels,
    color: Option<Hsla>,
}

impl SvgIcon {
    /// Renders an external `.svg` asset registered in GPUI's `AssetSource`.
    pub fn asset(path: impl Into<SharedString>) -> Self {
        Self {
            source: SvgSource::Asset(path.into()),
            size: px(16.0),
            color: None,
        }
    }

    /// Renders inline SVG path data (`d="..."`) normalized against a square `view_box` (e.g. `24.0`).
    /// Filled by default; call `.stroke_width(px)` for stroked Lucide/Heroicons paths.
    pub fn from_path_data(data: impl Into<SharedString>, view_box: f32) -> Self {
        Self {
            source: SvgSource::PathData {
                data: data.into(),
                view_box: if view_box.is_finite() {
                    view_box.max(1.0)
                } else {
                    24.0
                },
                stroke_width: None,
            },
            size: px(16.0),
            color: None,
        }
    }

    /// Renders a path-data SVG as a stroked contour with the given `view_box`-space stroke width.
    pub fn stroke_width(mut self, width: f32) -> Self {
        if let SvgSource::PathData {
            ref mut stroke_width,
            ..
        } = self.source
        {
            *stroke_width = Some(if width.is_finite() {
                width.max(0.25)
            } else {
                1.5
            });
        }
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

struct SvgCursor<'a> {
    src: &'a str,
    bytes: &'a [u8],
    i: usize,
}

impl<'a> SvgCursor<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            i: 0,
        }
    }

    fn skip_ws_comma(&mut self) {
        while self.i < self.bytes.len()
            && (self.bytes[self.i].is_ascii_whitespace() || self.bytes[self.i] == b',')
        {
            self.i += 1;
        }
    }

    fn peek_cmd(&mut self) -> Option<char> {
        self.skip_ws_comma();
        if self.i < self.bytes.len() && self.bytes[self.i].is_ascii_alphabetic() {
            Some(self.bytes[self.i] as char)
        } else {
            None
        }
    }

    fn next_cmd(&mut self) -> Option<char> {
        let c = self.peek_cmd()?;
        self.i += 1;
        Some(c)
    }

    /// Parses a single SVG arc flag (`'0'` or `'1'`) without consuming adjacent digits
    /// (supports compact SVGO/Figma/Lucide forms like `A4 4 0 012 12`).
    fn next_flag(&mut self) -> Option<bool> {
        self.skip_ws_comma();
        if self.i < self.bytes.len() {
            match self.bytes[self.i] {
                b'0' => {
                    self.i += 1;
                    Some(false)
                }
                b'1' => {
                    self.i += 1;
                    Some(true)
                }
                _ => None,
            }
        } else {
            None
        }
    }

    fn next_num(&mut self) -> Option<f32> {
        self.skip_ws_comma();
        if self.i >= self.bytes.len() {
            return None;
        }
        let start = self.i;
        let b = self.bytes[self.i];
        if b == b'+' || b == b'-' {
            self.i += 1;
        }
        let mut seen_dot = false;
        let mut seen_exp = false;
        let mut seen_digit = false;
        while self.i < self.bytes.len() {
            let c = self.bytes[self.i];
            if c.is_ascii_digit() {
                seen_digit = true;
                self.i += 1;
            } else if c == b'.' && !seen_dot && !seen_exp {
                seen_dot = true;
                self.i += 1;
            } else if (c == b'e' || c == b'E') && !seen_exp && seen_digit {
                seen_exp = true;
                self.i += 1;
                if self.i < self.bytes.len()
                    && (self.bytes[self.i] == b'+' || self.bytes[self.i] == b'-')
                {
                    self.i += 1;
                }
            } else {
                break;
            }
        }
        if !seen_digit {
            self.i = start;
            return None;
        }
        let v = self.src[start..self.i].parse::<f32>().ok()?;
        v.is_finite().then_some(v)
    }
}

/// Builds a GPUI path from standard SVG `d` path commands mapped onto `(ox, oy, scale)`.
pub(crate) fn build_svg_path(
    d: &str,
    ox: f32,
    oy: f32,
    scale: f32,
    stroke_width: Option<f32>,
) -> Option<gpui::Path> {
    if d.trim().is_empty() {
        return None;
    }
    let mut pb = match stroke_width {
        Some(sw) => PathBuilder::stroke(px((sw * scale).max(0.75))),
        None => PathBuilder::fill(),
    };
    let map = |x: f32, y: f32| point(px(ox + x * scale), px(oy + y * scale));

    let mut cur = SvgCursor::new(d);
    let mut cmd = ' ';
    let mut prev_cmd = ' ';
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut last_ctrl = (0.0f32, 0.0f32);

    loop {
        cur.skip_ws_comma();
        if cur.i >= cur.bytes.len() {
            break;
        }
        if let Some(c) = cur.next_cmd() {
            cmd = c;
        }
        match cmd {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (cur.next_num(), cur.next_num()) else {
                    break;
                };
                if cmd == 'm' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                sx = cx;
                sy = cy;
                pb.move_to(map(cx, cy));
                prev_cmd = cmd;
                cmd = if cmd == 'm' { 'l' } else { 'L' };
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (cur.next_num(), cur.next_num()) else {
                    break;
                };
                if cmd == 'l' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                pb.line_to(map(cx, cy));
                prev_cmd = cmd;
            }
            'H' | 'h' => {
                let Some(x) = cur.next_num() else {
                    break;
                };
                cx = if cmd == 'h' { cx + x } else { x };
                pb.line_to(map(cx, cy));
                prev_cmd = cmd;
            }
            'V' | 'v' => {
                let Some(y) = cur.next_num() else {
                    break;
                };
                cy = if cmd == 'v' { cy + y } else { y };
                pb.line_to(map(cx, cy));
                prev_cmd = cmd;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                ) else {
                    break;
                };
                let (c1x, c1y, c2x, c2y, tx, ty) = if cmd == 'c' {
                    (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                pb.cubic_bezier_to(map(tx, ty), map(c1x, c1y), map(c2x, c2y));
                last_ctrl = (c2x, c2y);
                cx = tx;
                cy = ty;
                prev_cmd = cmd;
            }
            'S' | 's' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) = (
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                ) else {
                    break;
                };
                let (c1x, c1y) = if matches!(prev_cmd, 'C' | 'c' | 'S' | 's') {
                    (2.0 * cx - last_ctrl.0, 2.0 * cy - last_ctrl.1)
                } else {
                    (cx, cy)
                };
                let (c2x, c2y, tx, ty) = if cmd == 's' {
                    (cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x2, y2, x, y)
                };
                pb.cubic_bezier_to(map(tx, ty), map(c1x, c1y), map(c2x, c2y));
                last_ctrl = (c2x, c2y);
                cx = tx;
                cy = ty;
                prev_cmd = cmd;
            }
            'Q' | 'q' => {
                let (Some(x1), Some(y1), Some(x), Some(y)) = (
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                ) else {
                    break;
                };
                let (c1x, c1y, tx, ty) = if cmd == 'q' {
                    (cx + x1, cy + y1, cx + x, cy + y)
                } else {
                    (x1, y1, x, y)
                };
                pb.curve_to(map(tx, ty), map(c1x, c1y));
                last_ctrl = (c1x, c1y);
                cx = tx;
                cy = ty;
                prev_cmd = cmd;
            }
            'T' | 't' => {
                let (Some(x), Some(y)) = (cur.next_num(), cur.next_num()) else {
                    break;
                };
                let (c1x, c1y) = if matches!(prev_cmd, 'Q' | 'q' | 'T' | 't') {
                    (2.0 * cx - last_ctrl.0, 2.0 * cy - last_ctrl.1)
                } else {
                    (cx, cy)
                };
                let (tx, ty) = if cmd == 't' { (cx + x, cy + y) } else { (x, y) };
                pb.curve_to(map(tx, ty), map(c1x, c1y));
                last_ctrl = (c1x, c1y);
                cx = tx;
                cy = ty;
                prev_cmd = cmd;
            }
            'A' | 'a' => {
                let (
                    Some(rx),
                    Some(ry),
                    Some(rot_deg),
                    Some(large_arc),
                    Some(sweep),
                    Some(x),
                    Some(y),
                ) = (
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_num(),
                    cur.next_flag(),
                    cur.next_flag(),
                    cur.next_num(),
                    cur.next_num(),
                )
                else {
                    break;
                };
                let (tx, ty) = if cmd == 'a' { (cx + x, cy + y) } else { (x, y) };
                pb.arc_to(
                    gpui::point(px(rx.abs() * scale), px(ry.abs() * scale)),
                    px(rot_deg),
                    large_arc,
                    sweep,
                    map(tx, ty),
                );
                cx = tx;
                cy = ty;
                prev_cmd = cmd;
            }
            'Z' | 'z' => {
                pb.close();
                cx = sx;
                cy = sy;
                prev_cmd = cmd;
                cmd = ' ';
            }
            _ => {
                cur.i += 1;
            }
        }
    }

    pb.build().ok()
}

impl RenderOnce for SvgIcon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme_tokens().text.primary);
        let sz = self.size;
        match self.source {
            SvgSource::Asset(path) => div()
                .w(sz)
                .h(sz)
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path(path).size(sz).text_color(color)),
            SvgSource::PathData {
                data,
                view_box,
                stroke_width,
            } => div().w(sz).h(sz).flex_shrink_0().child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        let side = w.min(h);
                        let scale = side / view_box;
                        let ox = f32::from(bounds.origin.x) + (w - side) * 0.5;
                        let oy = f32::from(bounds.origin.y) + (h - side) * 0.5;
                        if let Some(path) = build_svg_path(data.as_ref(), ox, oy, scale, stroke_width)
                        {
                            window.paint_path(path, color);
                        }
                    },
                )
                .size_full(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::build_svg_path;

    #[test]
    fn inline_svg_path_parser_handles_filled_and_stroked_commands() {
        let tri = build_svg_path("M12 2 L22 20 H2 Z", 0.0, 0.0, 1.0, None);
        assert!(tri.is_some());

        let curve = build_svg_path("M4 12 C4 7 8 4 12 4 Q20 4 20 12 v4 l-4 4", 0.0, 0.0, 1.0, Some(1.8));
        assert!(curve.is_some());

        assert!(build_svg_path("   ", 0.0, 0.0, 1.0, None).is_none());

        // Regression tests: scientific notation boundary, compact arc flags, & S/T/A SVG commands
        let smooth_and_arc = build_svg_path(
            "M2 12 C2 6 6 2 12 2 S22 6 22 12 Q22 18 16 20 T4 18 A4 4 0 012 12 Z",
            0.0,
            0.0,
            1.0,
            Some(1.5),
        );
        assert!(smooth_and_arc.is_some());
        let sci = build_svg_path("M1e1.5 2L10 10", 0.0, 0.0, 1.0, None);
        assert!(sci.is_some());
    }
}
