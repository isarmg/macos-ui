#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Single-page Component Gallery acceptance workbench (`apps/gallery`).
//!
//! Validates:
//! - Windows 11 custom transparent titlebar, trailing controls & Snap Layouts
//! - Windows 11 DWM Mica / Mica Alt / Acrylic / Opaque backdrop switching
//! - Light / Dark / System appearance + real & simulated Window Inactive state
//! - 100% / 125% / 150% DPI physical-pixel 1px hairline & concentric corner alignment
//! - CJK + English sans-serif fallback, Chinese IME candidate box anchoring & Focus Ring
//! - All 8 core tone-setting components (Titlebar, Sidebar, Button, SegmentedControl,
//!   TextField, ListItem, Popover, Modal)

mod app;
mod capsule_audit;

use gpui::{AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use ui_platform::PlatformContext;

fn main() {
    gpui_kit::application().run(|cx| {
        ui_kit::init(cx);
        app::GalleryApp::install_menus(cx);

        let platform = PlatformContext::global(cx);
        let audit = std::env::args().any(|arg| arg == "--capsule-audit");
        let compact = audit || std::env::args().any(|arg| arg == "--compare-window");
        let logical_size = if compact { size(px(960.0), px(620.0)) } else { size(px(1160.0), px(760.0)) };
        let bounds = Bounds::centered(None, logical_size, cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(platform.titlebar_options(Some("macOS HIG Gallery — GPUI"))),
            window_min_size: Some(size(px(860.0), px(560.0))),
            ..Default::default()
        };

        if audit {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| capsule_audit::CapsuleAudit::new(window, cx))
            }).detach();
        } else {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| app::GalleryApp::new(window, cx))
            }).detach();
        }
        cx.activate(true);
    });
}
