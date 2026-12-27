//! Shared optical label layout for real native-shaped capsule text.
//!
//! Every visible text capsule consumes the same physical size, font face,
//! advance envelope, and line box. Actual glyph ink (not ascender-box height)
//! is centered with a bounded, device-pixel-snapped correction. Text remains
//! GPUI text, including fallback glyphs, semantics, clipping and ellipsis.
use gpui::{App, Div, Font, Hsla, ParentElement, SharedString, Styled, TextRun, Window, div, px};
use ui_platform::PlatformContext;
use ui_theme::{CapsuleMetrics, PhysicalPixelGrid};

pub(crate) fn label_font(metrics: CapsuleMetrics, cx: &App) -> Font {
    let mut font = PlatformContext::global(cx).font_stack().ui_font();
    font.weight = metrics.weight;
    font
}

pub(crate) fn centered_label(
    text: SharedString,
    metrics: CapsuleMetrics,
    fg: Hsla,
    window: &mut Window,
    cx: &App,
) -> Div {
    centered_label_layout(text, metrics, fg, window, cx).0
}

/// Return the native label and the end clearance required by its optical
/// envelope. Ordinary text uses the same nominal em/icon safety envelope.
pub(crate) fn centered_label_layout(
    text: SharedString,
    metrics: CapsuleMetrics,
    fg: Hsla,
    window: &mut Window,
    cx: &App,
) -> (Div, gpui::Pixels) {
    let grid = PhysicalPixelGrid::from_window(window);
    let font = label_font(metrics, cx);
    // A control is one line. Replace line breaks without losing the original
    // accessibility label held by the interaction base.
    let text: SharedString = if text.contains(['\r','\n']) {
        text.replace(['\r','\n'], " ").into()
    } else { text };
    let run = TextRun {
        len: text.len(), font: font.clone(), color: fg,
        background_color: None, underline: None, strikethrough: None,
    };
    let line = window.text_system().shape_line(text.clone(), metrics.text_size, &[run], None);
    let width = metrics.label_width(line.width(), grid);
    // The same ideographic advance is reported by all three backends,
    // but their fallback typographic-bounds contracts differ. Normalize
    // the nominal CJK em envelope, retaining the actual native glyphs.
    let ideograph = |ch: char| matches!(ch as u32,
        0x3041..=0x30fa | 0x3400..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0x20000..=0x2ffff);
    let pure_ideographs = text.chars().all(|ch| ch.is_whitespace() || ideograph(ch))
        && text.chars().any(ideograph);
    let mut fallback_safety: Option<(f32,f32,f32,f32)> = None;
    let mut ink_min_x = f32::INFINITY;
    let mut ink_max_x = f32::NEG_INFINITY;
    let mut ink_min_y = f32::INFINITY;
    let mut ink_max_y = f32::NEG_INFINITY;
    // GPUI typographic bounds use font-design y-up coordinates. Font IDs
    // come from the shaped line, not from a guessed primary glyph family.
    for (index, ch) in text.char_indices() {
        if ch.is_whitespace() { continue; }
        let Some(id) = line.font_id_for_index(index) else { continue; };
        let bundled = if font.family.as_ref() == "Open Sans" {
            ui_platform::portable_regular_glyph_ink(ch, metrics.text_size)
        } else { None };
        let using_bundled = bundled.is_some();
        let native = bundled.or_else(|| cx.text_system().typographic_bounds(id, metrics.text_size, ch).ok());
        let Some(bounds) = native else { continue; };
        // CosmicText can expose advances with zero origin rather than ink.
        // Keep real native fallback bounds separately for rare large
        // overhangs; ordinary CJK optical alignment uses the common em box.
        let em_box_only = !using_bundled && bounds.origin.x == px(0.0) && bounds.origin.y == px(0.0);
        let cjk = ideograph(ch);
        if !using_bundled && cjk && !em_box_only {
            let x=f32::from(line.x_for_index(index)+bounds.origin.x);
            let y=f32::from(bounds.origin.y);
            let r=x+f32::from(bounds.size.width);
            let t=y+f32::from(bounds.size.height);
            fallback_safety=Some(if let Some((l,b,rr,tt))=fallback_safety {
                (l.min(x),b.min(y),rr.max(r),tt.max(t))
            } else { (x,y,r,t) });
        }
        let bounds = if !using_bundled && cjk {
            // Canonical ideographic em box with y-up center at 0.39em;
            // actual native outlines differ, so avoid platform-driven
            // horizontal padding changes for equivalent CJK strings.
            gpui::Bounds::new(gpui::point(metrics.text_size * 0.05, metrics.text_size * -0.11),
                gpui::size(metrics.text_size * 0.90, metrics.text_size))
        } else if em_box_only {
            // An unmeasurable non-CJK fallback retains standard alignment,
            // rather than treating its advance height as outline ink.
            continue;
        } else { bounds };
        let x = f32::from(line.x_for_index(index) + bounds.origin.x);
        let y = f32::from(bounds.origin.y);
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        if w <= 0.0 || h <= 0.0 { continue; }
        ink_min_x = ink_min_x.min(x);
        ink_max_x = ink_max_x.max(x + w);
        ink_min_y = ink_min_y.min(y);
        ink_max_y = ink_max_y.max(y + h);
    }
    // Center the glyph envelope relative to the normal line's advance
    // center and baseline. Clamp only unusual complex/fallback bounds;
    // shaped text still renders normally when no usable outline exists.
    let (dx, dy) = if ink_min_x.is_finite() && ink_min_y.is_finite() {
        let x = (f32::from(line.width()) - ink_min_x - ink_max_x) * 0.5;
        let baseline_from_center = f32::from(line.ascent - line.descent) * 0.5;
        let y = (ink_min_y + ink_max_y) * 0.5 - baseline_from_center;
        // Large caller-defined text requires a proportional optical
        // correction; the previous fixed 3px cap artificially biased
        // 27-30px glyphs downward. Keep small-text limits unchanged.
        let y_limit=(f32::from(metrics.text_size)*0.25).max(3.0);
        let x_limit=(f32::from(metrics.text_size)*0.12).max(2.0);
        (grid.snap(px(x.clamp(-x_limit,x_limit))), grid.snap(px(y.clamp(-y_limit,y_limit))))
    } else { (px(0.0), px(0.0)) };
    if std::env::var("MACOS_UI_CAPSULE_AUDIT").as_deref() == Ok("1") {
        eprintln!("LABEL_INK\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
            text, f32::from(line.width()), f32::from(width),
            f32::from(dx), f32::from(dy),
            f32::from(line.ascent), f32::from(line.descent));
    }
    let (half_ink, overhang) = if ink_min_x.is_finite() && ink_min_y.is_finite() {
        let baseline = f32::from(line.ascent-line.descent)*0.5 + f32::from(dy);
        let half = (baseline-ink_min_y).abs().max((baseline-ink_max_y).abs());
        let start = (f32::from(width)-f32::from(line.width()))*0.5+f32::from(dx);
        let clip = (-(start+ink_min_x)).max(start+ink_max_x-f32::from(width)).max(0.0);
        (px(half),px(clip))
    } else { (px(0.0),px(0.0)) };
    let mut padding = if pure_ideographs {
        // All platforms reserve a full nominal em, 10% common fallback
        // metric tolerance and one physical pixel for the optical snap. Only a genuinely larger
        // native outline can grow that conservative common envelope.
        let mut half=metrics.text_size*0.55+grid.hairline()*0.5;
        let mut extra=px(0.0);
        if let Some((l,b,r,t))=fallback_safety {
            let baseline=f32::from(line.ascent-line.descent)*0.5+f32::from(dy);
            half=half.max(px((baseline-b).abs().max((baseline-t).abs())));
            let start=(f32::from(width)-f32::from(line.width()))*0.5+f32::from(dx);
            extra=px((-(start+l)).max(start+r-f32::from(width)).max(0.0));
        }
        metrics.padding_for_ink(half,extra,grid)
    } else { metrics.padding_for_ink(half_ink, overhang, grid) };
    // A deliberately tiny caller height with an unusually tall bundled
    // accent/descender pair has very little vertical ink room. Preserve
    // external height and 3:5 type; reserve one additional device pixel
    // at each end for the worst concentric shoulder (not just buttons).
    if !pure_ideographs && metrics.nominal_height<px(20.0)
        && ink_max_y-ink_min_y>f32::from(metrics.text_size)*1.05 {
        padding+=grid.hairline();
    }
    let label = div().relative().min_w_0().max_w_full().w(width).h(metrics.line_height)
        .flex().items_center().justify_center()
        .child(div().relative().min_w_0().max_w_full().w_full()
            .left(dx).top(dy).font(font).text_size(metrics.text_size)
            .line_height(metrics.line_height).text_center().truncate().child(text));
    (label,padding)
}
