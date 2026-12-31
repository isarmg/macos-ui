//! Rich content widgets for developer tools, AI assistants, and documentation surfaces:
//! - [`CodeBlock`]: monospace code panel with Apple Xcode Light/Dark syntax highlighting,
//!   line numbers, language label, and one-click clipboard copy
//! - [`MarkdownView`]: zero-dependency structured Markdown renderer supporting headings,
//!   paragraphs, bold & inline code spans, bullet/numbered lists, blockquotes, horizontal rules,
//!   and fenced code blocks delegated to [`CodeBlock`].

use std::time::Duration;

use gpui::{
    App, ClipboardItem, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
    rgba,
};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::controls::{Icon, IconName};
use crate::surface::{continuous_layer, interactive_continuous_layer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    StringLit,
    Comment,
    Number,
    TypeName,
}

const KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "for", "in", "if", "else",
    "match", "return", "use", "mod", "const", "static", "async", "await", "where", "true",
    "false", "self", "Self", "def", "class", "import", "from", "function", "export", "default",
    "type", "interface", "null", "None", "Some", "Ok", "Err",
];

/// Lightweight zero-dependency single-line tokenizer covering Rust, JS/TS, Python, JSON, and Shell.
pub fn tokenize_code_line(line: &str) -> Vec<(TokenKind, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        let ch = chars[i];
        // Line comment (`//` or `#` anywhere outside strings)
        if (ch == '/' && i + 1 < n && chars[i + 1] == '/') || ch == '#' {
            let text: String = chars[i..].iter().collect();
            out.push((TokenKind::Comment, text));
            break;
        }
        // Double-quoted string literal
        if ch == '"' {
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push((TokenKind::StringLit, chars[start..i].iter().collect()));
            continue;
        }
        // Single-quoted char/string literal vs Rust lifetime (`'a`, `'static`)
        if ch == '\'' {
            // Rust char literal (`'x'` or `'\n'`)
            let is_char_lit = (i + 2 < n && chars[i + 2] == '\'')
                || (i + 3 < n && chars[i + 1] == '\\' && chars[i + 3] == '\'');
            if !is_char_lit && i + 1 < n && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_') {
                // Check if this is an identifier followed by lifetime syntax (`'a>`, `'a `, `'a,`, `'a)`)
                let mut k = i + 1;
                while k < n && (chars[k].is_ascii_alphanumeric() || chars[k] == '_') {
                    k += 1;
                }
                if k == n || chars[k] != '\'' {
                    out.push((TokenKind::TypeName, chars[i..k].iter().collect()));
                    i = k;
                    continue;
                }
            }
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if chars[i] == '\'' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push((TokenKind::StringLit, chars[start..i].iter().collect()));
            continue;
        }
        // Number literal
        if ch.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < n
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            out.push((TokenKind::Number, chars[start..i].iter().collect()));
            continue;
        }
        // Identifier / keyword / type
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += 1;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = if KEYWORDS.contains(&word.as_str()) {
                TokenKind::Keyword
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                TokenKind::TypeName
            } else {
                TokenKind::Plain
            };
            out.push((kind, word));
            continue;
        }
        // Punctuation / whitespace batch
        let start = i;
        i += 1;
        while i < n
            && !chars[i].is_ascii_alphanumeric()
            && chars[i] != '_'
            && chars[i] != '"'
            && chars[i] != '\''
            && chars[i] != '#'
            && !(chars[i] == '/' && i + 1 < n && chars[i + 1] == '/')
        {
            i += 1;
        }
        out.push((TokenKind::Plain, chars[start..i].iter().collect()));
    }
    out
}

fn token_color(kind: TokenKind, is_dark: bool, plain: Hsla) -> Hsla {
    match (kind, is_dark) {
        (TokenKind::Plain, _) => plain,
        (TokenKind::Keyword, true) => Hsla::from(rgba(0xFC5FA3FF)),
        (TokenKind::Keyword, false) => Hsla::from(rgba(0xAD3DA4FF)),
        (TokenKind::StringLit, true) => Hsla::from(rgba(0xFC6A5DFF)),
        (TokenKind::StringLit, false) => Hsla::from(rgba(0xD12F1BFF)),
        (TokenKind::Comment, true) => Hsla::from(rgba(0x6C7986FF)),
        (TokenKind::Comment, false) => Hsla::from(rgba(0x707F8CFF)),
        (TokenKind::Number, true) => Hsla::from(rgba(0xD0BF69FF)),
        (TokenKind::Number, false) => Hsla::from(rgba(0x272AD8FF)),
        (TokenKind::TypeName, true) => Hsla::from(rgba(0x5DD8FFFF)),
        (TokenKind::TypeName, false) => Hsla::from(rgba(0x3E8087FF)),
    }
}

/// Syntax-highlighted monospace `CodeBlock` with line numbers and one-click clipboard copy.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    show_line_numbers: bool,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: None,
            show_line_numbers: true,
        }
    }

    pub fn language(mut self, lang: impl Into<SharedString>) -> Self {
        self.language = Some(lang.into());
        self
    }

    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();
        let mono = PlatformContext::global(cx).font_stack().mono_font();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);
        let copy_spec = tokens.corner(px(6.0));

        let copied_state = window.use_keyed_state(
            ElementId::Name(format!("{}-copied", self.id).into()),
            cx,
            |_, _| (false, 0u64, self.code.clone()),
        );
        if copied_state.read(cx).2 != self.code {
            let next_code = self.code.clone();
            copied_state.update(cx, |s, _| {
                s.0 = false;
                s.1 = s.1.wrapping_add(1);
                s.2 = next_code;
            });
        }
        let is_copied = copied_state.read(cx).0;
        let copy_code = self.code.clone();
        let copied_btn = copied_state;

        let header = div()
            .w_full()
            .px(px(12.0))
            .py(px(6.0))
            .border_b(hairline)
            .border_color(tokens.border.subtle)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(tokens.typography.caption1)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text.tertiary)
                    .child(self.language.unwrap_or_else(|| SharedString::from("code"))),
            )
            .child(
                div()
                    .id(ElementId::Name(format!("{}-copy-btn", self.id).into()))
                    .relative()
                    .px(px(7.0))
                    .py(px(2.5))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .hover(|s| s)
                    .child(interactive_continuous_layer(
                        copy_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        false,
                        None,
                        None,
                    ))
                    .child(
                        div().relative().child(
                            Icon::new(if is_copied {
                                IconName::Check
                            } else {
                                IconName::Copy
                            })
                            .size(px(11.0))
                            .color(if is_copied {
                                tokens.control.accent_tinted_text
                            } else {
                                tokens.text.secondary
                            }),
                        ),
                    )
                    .child(
                        div()
                            .relative()
                            .text_size(tokens.typography.caption1)
                            .text_color(if is_copied {
                                tokens.control.accent_tinted_text
                            } else {
                                tokens.text.secondary
                            })
                            .child(if is_copied {
                                tokens.locale.copied
                            } else {
                                tokens.locale.copy
                            }),
                    )
                    .on_click(move |_, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy_code.to_string()));
                        let copy_gen = copied_btn.update(cx, |s, cx| {
                            s.0 = true;
                            s.1 = s.1.wrapping_add(1);
                            cx.notify();
                            s.1
                        });
                        let reset_state = copied_btn.clone();
                        window
                            .spawn(cx, async move |cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(1600))
                                    .await;
                                let _ = cx.update(|_, cx| {
                                    reset_state.update(cx, |s, cx| {
                                        if s.1 == copy_gen && s.0 {
                                            s.0 = false;
                                            cx.notify();
                                        }
                                    });
                                });
                            })
                            .detach();
                    }),
            );

        let mut lines_col = div()
            .id(ElementId::Name(format!("{}-lines", self.id).into()))
            .w_full()
            .overflow_x_scroll()
            .px(px(12.0))
            .py(px(9.0))
            .font(mono)
            .text_size(px(12.0))
            .line_height(px(18.0))
            .flex()
            .flex_col()
            .gap(px(1.0));

        let line_count = self.code.lines().count().max(1);
        let digits = line_count.to_string().len().max(2);
        let gutter_w = px((digits as f32) * 7.5 + 12.0);
        for (idx, line) in self.code.lines().enumerate() {
            let mut row = div().w_full().flex().flex_row().items_baseline();
            if self.show_line_numbers {
                row = row.child(
                    div()
                        .w(gutter_w)
                        .pr(px(10.0))
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_right()
                        .text_color(tokens.text.disabled)
                        .child(format!("{}", idx + 1)),
                );
            }
            let mut code_line = div().flex_1().min_w_0().flex().flex_row();
            let toks = tokenize_code_line(line);
            if toks.is_empty() {
                code_line = code_line.child(" ");
            } else {
                for (kind, text) in toks {
                    code_line = code_line.child(
                        div()
                            .whitespace_nowrap()
                            .text_color(token_color(kind, is_dark, tokens.text.primary))
                            .child(text),
                    );
                }
            }
            lines_col = lines_col.child(row.child(code_line));
        }

        let code_bg = if is_dark {
            Hsla::from(rgba(0x18181AFF))
        } else {
            tokens.surface.l1_subtle
        };

        div()
            .relative()
            .w_full()
            .rounded(radius)
            .overflow_hidden()
            .child(continuous_layer(
                spec,
                Some(code_bg),
                Some((tokens.border.hairline, hairline)),
                None,
            ))
            .child(div().relative().w_full().flex().flex_col().child(header).child(lines_col))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading(u8, String),
    Paragraph(String),
    ListItem(String),
    OrderedListItem(String, String),
    Blockquote(String),
    HorizontalRule,
    CodeFence { lang: Option<String>, code: String },
}

fn parse_ordered_list_prefix(line: &str) -> Option<(String, String)> {
    let dot = line.find(". ")?;
    if dot == 0 || dot > 4 {
        return None;
    }
    let num = &line[..dot];
    if num.chars().all(|c| c.is_ascii_digit()) {
        Some((format!("{num}."), line[dot + 2..].trim().to_string()))
    } else {
        None
    }
}

/// Parses a subset of CommonMark / GFM into structured [`MarkdownBlock`] nodes.
pub fn parse_markdown_blocks(input: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let mut in_fence = false;
    let mut fence_lang: Option<String> = None;
    let mut fence_lines: Vec<String> = Vec::new();

    for raw_line in input.lines() {
        let trimmed = raw_line.trim();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_fence {
                blocks.push(MarkdownBlock::CodeFence {
                    lang: fence_lang.take(),
                    code: fence_lines.join("\n"),
                });
                fence_lines.clear();
                in_fence = false;
            } else {
                in_fence = true;
                let lang = rest.trim();
                fence_lang = if lang.is_empty() {
                    None
                } else {
                    Some(lang.to_string())
                };
            }
            continue;
        }
        if in_fence {
            fence_lines.push(raw_line.to_string());
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            blocks.push(MarkdownBlock::HorizontalRule);
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            blocks.push(MarkdownBlock::Heading(3, h.trim().to_string()));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            blocks.push(MarkdownBlock::Heading(2, h.trim().to_string()));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            blocks.push(MarkdownBlock::Heading(1, h.trim().to_string()));
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            blocks.push(MarkdownBlock::Blockquote(q.trim().to_string()));
        } else if let Some(li) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            blocks.push(MarkdownBlock::ListItem(li.trim().to_string()));
        } else if let Some((marker, text)) = parse_ordered_list_prefix(trimmed) {
            blocks.push(MarkdownBlock::OrderedListItem(marker, text));
        } else {
            blocks.push(MarkdownBlock::Paragraph(trimmed.to_string()));
        }
    }
    if in_fence && !fence_lines.is_empty() {
        blocks.push(MarkdownBlock::CodeFence {
            lang: fence_lang,
            code: fence_lines.join("\n"),
        });
    }
    blocks
}

fn render_inline_markdown(
    text: &str,
    tokens: &ui_theme::ThemeTokens,
    mono: &gpui::Font,
) -> gpui::Div {
    let mut row = div().flex().flex_row().flex_wrap().items_baseline();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after_tick) = rest.strip_prefix('`')
            && let Some(end) = after_tick.find('`')
        {
            let code_span = &after_tick[..end];
            row = row.child(
                div()
                    .mx(px(1.5))
                    .px(px(4.0))
                    .py(px(0.5))
                    .rounded(px(4.0))
                    .bg(tokens.control.track_well)
                    .font(mono.clone())
                    .text_size(px(12.0))
                    .text_color(tokens.control.accent_tinted_text)
                    .child(code_span.to_string()),
            );
            rest = &after_tick[end + 1..];
            continue;
        }
        if let Some(after_bold) = rest.strip_prefix("**")
            && let Some(end) = after_bold.find("**")
        {
            let bold_span = &after_bold[..end];
            row = row.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.primary)
                    .child(bold_span.to_string()),
            );
            rest = &after_bold[end + 2..];
            continue;
        }
        let next_tick = rest.find('`').unwrap_or(rest.len());
        let next_bold = rest.find("**").unwrap_or(rest.len());
        let next = next_tick.min(next_bold);
        let split_at = if next == 0 {
            rest.chars().next().map(|c| c.len_utf8()).unwrap_or(rest.len())
        } else {
            next
        };
        let chunk = &rest[..split_at];
        row = row.child(chunk.to_string());
        rest = &rest[split_at..];
    }
    row
}

/// Zero-dependency structured Markdown renderer (`MarkdownView`).
#[derive(IntoElement)]
pub struct MarkdownView {
    id: ElementId,
    source: SharedString,
}

impl MarkdownView {
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
        }
    }
}

impl RenderOnce for MarkdownView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let hairline = PhysicalPixelGrid::from_window(window).hairline();
        let mono = PlatformContext::global(cx).font_stack().mono_font();
        let blocks = parse_markdown_blocks(self.source.as_ref());

        let mut col = div().w_full().flex().flex_col().gap(px(7.0));
        for (idx, block) in blocks.into_iter().enumerate() {
            match block {
                MarkdownBlock::Heading(level, text) => {
                    let sz = match level {
                        1 => tokens.typography.title2,
                        2 => tokens.typography.title3,
                        _ => tokens.typography.subheading,
                    };
                    col = col.child(
                        render_inline_markdown(&text, &tokens, &mono)
                            .pt(px(if idx == 0 { 0.0 } else { 4.0 }))
                            .text_size(sz)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens.text.primary),
                    );
                }
                MarkdownBlock::Paragraph(text) => {
                    col = col.child(
                        render_inline_markdown(&text, &tokens, &mono)
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary),
                    );
                }
                MarkdownBlock::ListItem(text) => {
                    col = col.child(
                        div()
                            .pl(px(6.0))
                            .flex()
                            .flex_row()
                            .items_baseline()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.control.accent_tinted_text)
                                    .child("•"),
                            )
                            .child(
                                render_inline_markdown(&text, &tokens, &mono)
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary),
                            ),
                    );
                }
                MarkdownBlock::OrderedListItem(marker, text) => {
                    col = col.child(
                        div()
                            .pl(px(6.0))
                            .flex()
                            .flex_row()
                            .items_baseline()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(tokens.typography.body_sm)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(tokens.control.accent_tinted_text)
                                    .child(marker),
                            )
                            .child(
                                render_inline_markdown(&text, &tokens, &mono)
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary),
                            ),
                    );
                }
                MarkdownBlock::Blockquote(text) => {
                    col = col.child(
                        render_inline_markdown(&text, &tokens, &mono)
                            .pl(px(10.0))
                            .py(px(3.0))
                            .border_l_2()
                            .border_color(tokens.control.accent_tinted_rim)
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary),
                    );
                }
                MarkdownBlock::HorizontalRule => {
                    col = col.child(div().w_full().h(hairline).my(px(2.0)).bg(tokens.border.hairline));
                }
                MarkdownBlock::CodeFence { lang, code } => {
                    let mut cb = CodeBlock::new(
                        ElementId::Name(format!("{}-md-code-{}", self.id, idx).into()),
                        code,
                    );
                    if let Some(l) = lang {
                        cb = cb.language(l);
                    }
                    col = col.child(cb);
                }
            }
        }
        col
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_tokenizer_distinguishes_keywords_strings_numbers_and_comments() {
        let toks = tokenize_code_line("let count: usize = 42; // hello");
        assert!(toks.iter().any(|(k, t)| *k == TokenKind::Keyword && t == "let"));
        assert!(toks.iter().any(|(k, t)| *k == TokenKind::Number && t == "42"));
        assert!(toks.iter().any(|(k, _)| *k == TokenKind::Comment));

        let str_toks = tokenize_code_line("let name = \"macOS 27\";");
        assert!(str_toks
            .iter()
            .any(|(k, t)| *k == TokenKind::StringLit && t == "\"macOS 27\""));

        // Regression tests: indented `#` comment and Rust lifetimes `'a`
        let py_toks = tokenize_code_line("    x = 1 # comment");
        assert!(py_toks.iter().any(|(k, _)| *k == TokenKind::Comment));
        let lt_toks = tokenize_code_line("fn foo<'a>(s: &'a str) -> char { 'x' }");
        assert!(lt_toks.iter().any(|(k, t)| *k == TokenKind::TypeName && t == "'a"));
        assert!(lt_toks.iter().any(|(k, t)| *k == TokenKind::StringLit && t == "'x'"));
    }

    #[test]
    fn markdown_parser_extracts_headings_lists_quotes_and_fences() {
        let md = "# Title\n\n> Quote\n\n- Item A\n1. Step One\n\n```rust\nfn main() {}\n```\n---";
        let blocks = parse_markdown_blocks(md);
        assert_eq!(blocks.len(), 6);
        assert_eq!(blocks[0], MarkdownBlock::Heading(1, "Title".into()));
        assert_eq!(blocks[1], MarkdownBlock::Blockquote("Quote".into()));
        assert_eq!(blocks[2], MarkdownBlock::ListItem("Item A".into()));
        assert_eq!(
            blocks[3],
            MarkdownBlock::OrderedListItem("1.".into(), "Step One".into())
        );
        assert_eq!(
            blocks[4],
            MarkdownBlock::CodeFence {
                lang: Some("rust".into()),
                code: "fn main() {}".into()
            }
        );
        assert_eq!(blocks[5], MarkdownBlock::HorizontalRule);
    }
}
