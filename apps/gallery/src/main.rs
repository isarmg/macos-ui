#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Apple macOS 27 Full Component Gallery (`apps/gallery`).
//!
//! Shares the exact latest user-approved window & surface architecture with `apps/demo`:
//! - Embedded Apple typography (`SF Pro` / `PingFang SC` / `SF Mono`)
//! - Transparent frameless pure Hardware G⁴ (`1.8243R`, `α = 0.0`) outer window contour (zero
//!   Win11 square corners, zero outer DWM drop shadow)
//! - Concentric full-height Floating Liquid Glass Sidebar (`outer_spec.inset(8px)`) over a
//!   unified flat Apple macOS 27 canvas (zero gradients, zero hard right-edge splice)
//! - Full interactive showcase of every `ui-kit` component, sub-variant, vector icon, and OS 27
//!   multi-layer App Icon.

mod app;
mod capsule_audit;

use gpui::{AppContext, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size};
use ui_platform::PlatformContext;

include!(concat!(env!("OUT_DIR"), "/embedded_fonts.rs"));

fn main() {
    gpui_kit::application().run(|cx| {
        ui_kit::init_with_fonts(cx, embedded_apple_fonts());
        app::GalleryApp::install_menus(cx);

        let platform = PlatformContext::global(cx);
        let audit = std::env::args().any(|arg| arg == "--capsule-audit");
        let compact = audit || std::env::args().any(|arg| arg == "--compare-window");
        let logical_size = if compact {
            size(px(960.0), px(620.0))
        } else {
            size(px(1160.0), px(760.0))
        };
        let bounds = Bounds::centered(None, logical_size, cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(platform.titlebar_options(Some("macOS 27 Component Gallery"))),
            window_min_size: Some(size(px(860.0), px(560.0))),
            window_background: platform.preferred_window_background(),
            window_decorations: platform
                .supports_client_rounded_frame()
                .then_some(WindowDecorations::Client),
            ..Default::default()
        };

        if audit {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| capsule_audit::CapsuleAudit::new(window, cx))
            })
            .detach();
        } else {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| app::GalleryApp::new(window, cx))
            })
            .detach();
        }
        cx.activate(true);
    });
}
