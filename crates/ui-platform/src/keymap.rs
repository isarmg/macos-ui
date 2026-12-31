//! Logical keyboard modifiers abstracted across Windows (`Ctrl`/`Alt`) and macOS (`Cmd`/`Option`).

/// Platform-agnostic logical modifier key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogicalModifier {
    /// Primary command modifier: `Ctrl` on Windows/Linux, `Cmd` (`⌘`) on macOS.
    Primary,
    /// Secondary modifier: `Alt` on Windows/Linux, `Option` (`⌥`) on macOS.
    Secondary,
    /// Shift modifier (`Shift` / `⇧`).
    Shift,
    /// Explicit physical Control modifier across all platforms.
    Control,
}

/// Platform-agnostic shortcut descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LogicalShortcut {
    pub modifiers: &'static [LogicalModifier],
    pub key: &'static str,
}

impl LogicalShortcut {
    pub const fn new(modifiers: &'static [LogicalModifier], key: &'static str) -> Self {
        Self { modifiers, key }
    }

    pub const fn primary(key: &'static str) -> Self {
        Self::new(&[LogicalModifier::Primary], key)
    }

    pub const fn primary_shift(key: &'static str) -> Self {
        Self::new(&[LogicalModifier::Primary, LogicalModifier::Shift], key)
    }
}

fn normalize_gpui_key(key: &str) -> String {
    match key.to_ascii_lowercase().as_str() {
        "comma" => ",".into(),
        "esc" => "escape".into(),
        "return" => "enter".into(),
        " " => "space".into(),
        other => other.into(),
    }
}

/// Shared formatter for Windows/Linux style shortcuts (`ctrl-k`, `Ctrl+K`).
pub(crate) fn format_ctrl_style_keystroke(shortcut: &LogicalShortcut) -> String {
    let mut parts = Vec::with_capacity(shortcut.modifiers.len() + 1);
    for m in shortcut.modifiers {
        let tok = match m {
            LogicalModifier::Primary | LogicalModifier::Control => "ctrl",
            LogicalModifier::Secondary => "alt",
            LogicalModifier::Shift => "shift",
        };
        if !parts.contains(&tok) {
            parts.push(tok);
        }
    }
    let key = normalize_gpui_key(shortcut.key);
    parts.push(&key);
    parts.join("-")
}

pub(crate) fn format_ctrl_style_display(shortcut: &LogicalShortcut) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(shortcut.modifiers.len() + 1);
    for m in shortcut.modifiers {
        let tok = match m {
            LogicalModifier::Primary | LogicalModifier::Control => "Ctrl",
            LogicalModifier::Secondary => "Alt",
            LogicalModifier::Shift => "Shift",
        };
        if !parts.iter().any(|p| p == tok) {
            parts.push(tok.to_string());
        }
    }
    parts.push(display_key_label(shortcut.key));
    parts.join("+")
}

/// Shared formatter for macOS style shortcuts (`cmd-k`, `⌘K`).
#[allow(dead_code)]
pub(crate) fn format_macos_style_keystroke(shortcut: &LogicalShortcut) -> String {
    let mut parts = Vec::with_capacity(shortcut.modifiers.len() + 1);
    for m in shortcut.modifiers {
        let tok = match m {
            LogicalModifier::Primary => "cmd",
            LogicalModifier::Secondary => "alt",
            LogicalModifier::Shift => "shift",
            LogicalModifier::Control => "ctrl",
        };
        if !parts.contains(&tok) {
            parts.push(tok);
        }
    }
    let key = normalize_gpui_key(shortcut.key);
    parts.push(&key);
    parts.join("-")
}

#[allow(dead_code)]
pub(crate) fn format_macos_style_display(shortcut: &LogicalShortcut) -> String {
    // Apple HIG canonical modifier glyph order: Control ⌃, Option ⌥, Shift ⇧, Command ⌘.
    let mut out = String::new();
    for (modifier, glyph) in [
        (LogicalModifier::Control, "⌃"),
        (LogicalModifier::Secondary, "⌥"),
        (LogicalModifier::Shift, "⇧"),
        (LogicalModifier::Primary, "⌘"),
    ] {
        if shortcut.modifiers.contains(&modifier) {
            out.push_str(glyph);
        }
    }
    out.push_str(&display_key_label(shortcut.key));
    out
}

fn display_key_label(key: &str) -> String {
    match key.to_ascii_lowercase().as_str() {
        "comma" | "," => ",".into(),
        "escape" | "esc" => "Esc".into(),
        "enter" | "return" => "↵".into(),
        "backspace" | "delete" => "⌫".into(),
        "space" | " " => "Space".into(),
        other if other.len() == 1 => other.to_ascii_uppercase(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_primary_shortcut_for_windows_and_macos() {
        let sc = LogicalShortcut::primary_shift("k");
        assert_eq!(format_ctrl_style_keystroke(&sc), "ctrl-shift-k");
        assert_eq!(format_ctrl_style_display(&sc), "Ctrl+Shift+K");
        assert_eq!(format_macos_style_keystroke(&sc), "cmd-shift-k");
        assert_eq!(format_macos_style_display(&sc), "⇧⌘K");

        // Duplicate modifiers deduplicate cleanly on macOS as well
        let dup_mac = LogicalShortcut::new(
            &[LogicalModifier::Primary, LogicalModifier::Secondary, LogicalModifier::Primary],
            "c",
        );
        assert_eq!(format_macos_style_keystroke(&dup_mac), "cmd-alt-c");
        assert_eq!(format_macos_style_display(&dup_mac), "⌥⌘C");

        // Overlapping Primary + Control deduplicates cleanly on Windows/Linux
        let dup = LogicalShortcut::new(&[LogicalModifier::Primary, LogicalModifier::Control], "p");
        assert_eq!(format_ctrl_style_keystroke(&dup), "ctrl-p");
        assert_eq!(format_ctrl_style_display(&dup), "Ctrl+P");

        // Key aliases normalize to GPUI's canonical keystroke tokens
        assert_eq!(format_ctrl_style_keystroke(&LogicalShortcut::primary("comma")), "ctrl-,");
        assert_eq!(format_macos_style_keystroke(&LogicalShortcut::primary("comma")), "cmd-,");
        assert_eq!(format_ctrl_style_keystroke(&LogicalShortcut::primary("esc")), "ctrl-escape");
        assert_eq!(format_ctrl_style_keystroke(&LogicalShortcut::primary("return")), "ctrl-enter");
    }
}
