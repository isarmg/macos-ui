//! Portable UI typography and optional application-supplied font registration.
//! The bundled default is open source; an explicit Apple font stack remains available.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use gpui::{App, Font, FontFallbacks, SharedString};

const OPEN_SANS_REGULAR_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/portable/OpenSans-Regular.ttf");

/// Semantic font stack consumed by `ui-theme`, `ui-kit`, and `WindowShell`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontStack {
    /// Primary Latin UI text family.
    pub ui_sans: SharedString,
    /// Primary Latin UI display family.
    pub ui_display: SharedString,
    /// Ordered Apple-first fallback chain (`SF Pro` -> `PingFang SC` -> `Hiragino Sans GB` -> OS safety fallbacks).
    pub ui_sans_fallbacks: Vec<String>,
    /// Primary monospace family.
    pub mono: SharedString,
    /// Ordered monospace fallbacks.
    pub mono_fallbacks: Vec<String>,
}

impl FontStack {
    /// Default cross-platform family; Latin and monospace files are built into ui-platform.
    /// Prefer Noto Sans CJK SC where installed, then native CJK glyph coverage.
    pub fn portable_unified() -> Self {
        Self {
            ui_sans: "Open Sans".into(),
            ui_display: "Open Sans".into(),
            ui_sans_fallbacks: vec![
                "Noto Sans CJK SC".into(),
                "Noto Sans SC".into(),
                "PingFang SC".into(),
                "Microsoft YaHei UI".into(),
                "Hiragino Sans GB".into(),
                "Noto Sans".into(),
                "Segoe UI".into(),
                "Arial".into(),
                "DejaVu Sans".into(),
            ],
            mono: "Noto Sans Mono".into(),
            mono_fallbacks: vec![
                "Noto Sans CJK SC".into(),
                "Noto Sans SC".into(),
                "PingFang SC".into(),
                "Microsoft YaHei UI".into(),
                "Menlo".into(),
                "Consolas".into(),
                "DejaVu Sans Mono".into(),
            ],
        }
    }

    /// Optional Apple-style stack for applications that have permission to use these fonts.
    ///
    /// Prioritizes genuine Apple typefaces (`SF Pro Text`, `SF Pro Display`, `SF Pro`, `PingFang SC`,
    /// `Hiragino Sans GB`, `SF Mono`) loaded either from the OS or from bundled `assets/fonts/`,
    /// retaining minimal OS sans-serif safety fallbacks only so glyphs never render as tofu boxes
    /// on hosts where Apple fonts have not yet been installed or bundled.
    pub fn apple_unified() -> Self {
        Self {
            ui_sans: "SF Pro Text".into(),
            ui_display: "SF Pro Display".into(),
            ui_sans_fallbacks: vec![
                "SF Pro".into(),
                "PingFang SC".into(),
                "Hiragino Sans GB".into(),
                ".SystemUIFont".into(),
                // Safety net if Apple fonts are neither installed nor placed in assets/fonts/
                "Segoe UI Variable Text".into(),
                "Noto Sans SC".into(),
                "Microsoft YaHei UI".into(),
                "Noto Sans CJK SC".into(),
            ],
            mono: "SF Mono".into(),
            mono_fallbacks: vec![
                "PingFang SC".into(),
                "Menlo".into(),
                "Cascadia Mono".into(),
                "Consolas".into(),
                "Noto Sans SC".into(),
                "Microsoft YaHei UI".into(),
                "Noto Sans CJK SC".into(),
            ],
        }
    }

    pub fn gpui_ui_fallbacks(&self) -> FontFallbacks {
        FontFallbacks::from_fonts(self.ui_sans_fallbacks.clone())
    }

    pub fn gpui_mono_fallbacks(&self) -> FontFallbacks {
        FontFallbacks::from_fonts(self.mono_fallbacks.clone())
    }

    /// Ready-to-use GPUI `Font` for standard UI text.
    pub fn ui_font(&self) -> Font {
        Font {
            family: self.ui_sans.clone(),
            fallbacks: Some(self.gpui_ui_fallbacks()),
            ..Default::default()
        }
    }

    /// Ready-to-use GPUI `Font` for display titles.
    pub fn display_font(&self) -> Font {
        let mut fallbacks = Vec::with_capacity(self.ui_sans_fallbacks.len() + 1);
        fallbacks.push(self.ui_sans.to_string());
        fallbacks.extend(self.ui_sans_fallbacks.iter().cloned());
        Font {
            family: self.ui_display.clone(),
            fallbacks: Some(FontFallbacks::from_fonts(fallbacks)),
            ..Default::default()
        }
    }

    /// Ready-to-use GPUI `Font` for tabular readouts, shortcuts, and code.
    pub fn mono_font(&self) -> Font {
        Font {
            family: self.mono.clone(),
            fallbacks: Some(self.gpui_mono_fallbacks()),
            ..Default::default()
        }
    }
}

/// Registers the same redistributable font files on every platform, without system installs.
/// See assets/fonts/portable for the Apache-2.0 and OFL-1.1 license texts.
pub fn register_portable_fonts(cx: &App) -> usize {
    const FONTS: &[&[u8]] = &[
        OPEN_SANS_REGULAR_BYTES,
        include_bytes!("../../../assets/fonts/portable/OpenSans-Semibold.ttf"),
        include_bytes!("../../../assets/fonts/portable/OpenSans-Bold.ttf"),
        include_bytes!("../../../assets/fonts/portable/OpenSans-Italic.ttf"),
        include_bytes!("../../../assets/fonts/portable/NotoSansMono-Regular.ttf"),
    ];
    register_embedded_fonts(FONTS.iter().copied().map(Cow::Borrowed).collect(), cx)
}

/// Registers embedded font bytes (e.g. `include_bytes!`) directly into GPUI's `TextSystem`.
/// Falls back to per-font registration if a batch fails so one corrupt font never drops the rest.
pub fn register_embedded_fonts(fonts: Vec<Cow<'static, [u8]>>, cx: &App) -> usize {
    let count = fonts.len();
    if count == 0 {
        return 0;
    }
    if cx.text_system().add_fonts(fonts.clone()).is_ok() {
        return count;
    }
    let mut loaded = 0usize;
    for font in fonts {
        if cx.text_system().add_fonts(vec![font]).is_ok() {
            loaded += 1;
        }
    }
    loaded
}

/// Scans a directory for `.otf`, `.ttf`, and `.ttc` Apple font files and registers them with GPUI.
pub fn load_apple_fonts_from_dir(dir: &Path, cx: &App) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };

    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "otf" | "ttf" | "ttc"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut loaded = 0usize;
    for path in files {
        if let Ok(bytes) = std::fs::read(&path)
            && cx.text_system().add_fonts(vec![Cow::Owned(bytes)]).is_ok()
        {
            loaded += 1;
        }
    }
    loaded
}

/// Discovers and registers Apple fonts from standard `assets/fonts` locations (beside the
/// executable or in the current working directory) so Windows/Linux builds render native
/// `SF Pro Text`, `SF Pro Display`, `SF Mono`, and `PingFang SC` without OS-level installation.
pub fn register_apple_fonts(cx: &App) -> usize {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut push_unique = |candidate: PathBuf| {
        if !candidate.is_dir() {
            return;
        }
        let key = std::fs::canonicalize(&candidate).unwrap_or(candidate);
        if !dirs.contains(&key) {
            dirs.push(key);
        }
    };
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        push_unique(parent.join("assets").join("fonts"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        push_unique(cwd.join("assets").join("fonts"));
    }

    let mut total = 0usize;
    for dir in dirs {
        total += load_apple_fonts_from_dir(&dir, cx);
    }
    total
}

/// Exact y-up Open Sans Regular glyph outline from the same redistributable
/// font registered with GPUI. The Linux CosmicText backend reports advance
/// metrics as "typographic_bounds", so those cannot be used as actual ink.
///
/// The parsed `ttf_parser::Face` is cached once per process so per-character
/// capsule layout never re-parses the TTF binary during render frames.
pub fn portable_regular_glyph_ink(ch: char, size: gpui::Pixels) -> Option<gpui::Bounds<gpui::Pixels>> {
    static FACE: OnceLock<Option<ttf_parser::Face<'static>>> = OnceLock::new();
    let face = FACE
        .get_or_init(|| ttf_parser::Face::parse(OPEN_SANS_REGULAR_BYTES, 0).ok())
        .as_ref()?;
    let glyph = face.glyph_index(ch)?;
    let rect = face.glyph_bounding_box(glyph)?;
    let scale = f32::from(size) / face.units_per_em() as f32;
    Some(gpui::Bounds::new(
        gpui::point(gpui::px(rect.x_min as f32 * scale), gpui::px(rect.y_min as f32 * scale)),
        gpui::size(gpui::px((rect.x_max as f32 - rect.x_min as f32) * scale),
                   gpui::px((rect.y_max as f32 - rect.y_min as f32) * scale)),
    ))
}

#[cfg(test)]
mod outline_tests {
    use super::*;
    #[test]
    fn bundled_outline_metrics_distinguish_descenders_from_digits() {
        let a = portable_regular_glyph_ink('A', gpui::px(13.0)).unwrap();
        let g = portable_regular_glyph_ink('g', gpui::px(13.0)).unwrap();
        let digit = portable_regular_glyph_ink('9', gpui::px(13.0)).unwrap();
        assert!(a.size.width > gpui::px(0.0));
        assert!(g.origin.y < digit.origin.y);
        assert!(portable_regular_glyph_ink('中', gpui::px(13.0)).is_none());
    }
}
