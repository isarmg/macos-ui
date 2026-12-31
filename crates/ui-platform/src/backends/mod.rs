//! OS backend dispatcher — the sole `#[cfg(target_os = ...)]` dispatch point in the workspace.

use std::sync::Arc;

use crate::traits::PlatformAdapter;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
mod fallback;

// Always compile macos, linux, and fallback models under tests so cross-platform invariants are
// verified even when running `cargo test` on a single host OS.
#[cfg(all(test, not(target_os = "macos")))]
#[allow(dead_code)]
mod macos;

#[cfg(all(test, not(target_os = "linux")))]
#[allow(dead_code)]
mod linux;

#[cfg(all(test, any(target_os = "windows", target_os = "macos", target_os = "linux")))]
#[allow(dead_code)]
mod fallback;

pub(crate) fn current_backend() -> Arc<dyn PlatformAdapter> {
    #[cfg(target_os = "windows")]
    {
        Arc::new(windows::Windows11Backend)
    }

    #[cfg(target_os = "macos")]
    {
        Arc::new(macos::MacosBackend)
    }

    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::LinuxBackend)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Arc::new(fallback::FallbackBackend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::LogicalShortcut;
    use crate::menu::MenuHostMode;
    use crate::traits::WindowControlsPlacement;

    #[test]
    fn macos_backend_contract_uses_leading_traffic_lights_and_cmd() {
        let mac = macos::MacosBackend;
        let insets = mac.titlebar_insets(false, false);
        assert_eq!(insets.placement, WindowControlsPlacement::LeadingCustom);
        assert!(insets.render_custom_window_controls);
        assert!(mac.supports_client_rounded_frame());
        assert_eq!(
            mac.preferred_window_background(),
            gpui::WindowBackgroundAppearance::Transparent
        );
        assert_eq!(mac.menu_host_mode(), MenuHostMode::NativeTopBar);
        assert_eq!(
            mac.format_display_shortcut(&LogicalShortcut::primary("k")),
            "⌘K"
        );
    }

    #[test]
    fn current_backend_exposes_valid_font_stack_and_insets() {
        let backend = current_backend();
        let stack = backend.font_stack();
        assert_eq!(stack, crate::typography::FontStack::portable_unified());
        assert_eq!(stack.ui_sans.as_ref(), "Open Sans");
        assert_eq!(stack.ui_display.as_ref(), "Open Sans");
        assert_eq!(stack.mono.as_ref(), "Noto Sans Mono");
        assert_eq!(stack.ui_sans_fallbacks.first().map(String::as_str), Some("Noto Sans CJK SC"));
        assert!(stack.ui_sans_fallbacks.iter().any(|f| f == "PingFang SC"));
        let mac_stack = macos::MacosBackend.font_stack();
        assert_eq!(stack, mac_stack);
        let insets = backend.titlebar_insets(false, false);
        assert!(f32::from(insets.height) >= 32.0);
    }
}
