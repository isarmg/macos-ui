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
                view_box: view_box.max(1.0),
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
            *stroke_width = Some(width.max(0.25));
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum SvgToken {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_path(d: &str) -> Vec<SvgToken> {
    let mut out = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push(SvgToken::Cmd(b as char));
            i += 1;
            continue;
        }
        let start = i;
        if b == b'+' || b == b'-' {
            i += 1;
        }
        let mut seen_dot = false;
        let mut seen_exp = false;
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_digit() {
                i += 1;
            } else if c == b'.' && !seen_dot && !seen_exp {
                seen_dot = true;
                i += 1;
            } else if (c == b'e' || c == b'E') && !seen_exp && i > start {
                seen_exp = true;
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
            } else {
                break;
            }
        }
        if i > start
            && let Ok(v) = d[start..i].parse::<f32>()
            && v.is_finite()
        {
            out.push(SvgToken::Num(v));
        } else if i == start {
            i += 1;
        }
    }
    out
}

/// Builds a GPUI path from standard SVG `d` path commands mapped onto `(ox, oy, scale)`.
pub(crate) fn build_svg_path(
    d: &str,
    ox: f32,
    oy: f32,
    scale: f32,
    stroke_width: Option<f32>,
) -> Option<gpui::Path> {
    let tokens = tokenize_svg_path(d);
    if tokens.is_empty() {
        return None;
    }
    let mut pb = match stroke_width {
        Some(sw) => PathBuilder::stroke(px((sw * scale).max(0.75))),
        None => PathBuilder::fill(),
    };
    let map = |x: f32, y: f32| point(px(ox + x * scale), px(oy + y * scale));

    let mut idx = 0usize;
    let mut cmd = ' ';
    let mut prev_cmd = ' ';
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut last_ctrl = (0.0f32, 0.0f32);

    let next_num = |tokens: &[SvgToken], idx: &mut usize| -> Option<f32> {
        if let Some(SvgToken::Num(v)) = tokens.get(*idx) {
            *idx += 1;
            Some(*v)
        } else {
            None
        }
    };

    while idx < tokens.len() {
        if let SvgToken::Cmd(c) = tokens[idx] {
            cmd = c;
            idx += 1;
        }
        match cmd {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (next_num(&tokens, &mut idx), next_num(&tokens, &mut idx))
                else {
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
                let (Some(x), Some(y)) = (next_num(&tokens, &mut idx), next_num(&tokens, &mut idx))
                else {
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
                let Some(x) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cx = if cmd == 'h' { cx + x } else { x };
                pb.line_to(map(cx, cy));
                prev_cmd = cmd;
            }
            'V' | 'v' => {
                let Some(y) = next_num(&tokens, &mut idx) else {
                    break;
                };
                cy = if cmd == 'v' { cy + y } else { y };
                pb.line_to(map(cx, cy));
                prev_cmd = cmd;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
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
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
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
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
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
                let (Some(x), Some(y)) = (next_num(&tokens, &mut idx), next_num(&tokens, &mut idx))
                else {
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
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                    next_num(&tokens, &mut idx),
                )
                else {
                    break;
                };
                let (tx, ty) = if cmd == 'a' { (cx + x, cy + y) } else { (x, y) };
                pb.arc_to(
                    gpui::point(px(rx.abs() * scale), px(ry.abs() * scale)),
                    px(rot_deg),
                    large_arc != 0.0,
                    sweep != 0.0,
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
                idx += 1;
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

        // Regression tests: scientific notation boundary & S/T/A SVG commands
        let smooth_and_arc = build_svg_path(
            "M2 12 C2 6 6 2 12 2 S22 6 22 12 Q22 18 16 20 T4 18 A4 4 0 0 1 2 12 Z",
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
