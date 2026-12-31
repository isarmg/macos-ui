//! Windows 11 native platform backend.
//!
//! Targets Windows 11 (22H2+ official DWM APIs) exclusively:
//! - `DWMWA_SYSTEMBACKDROP_TYPE` (`DWMSBT_MAINWINDOW` Mica, `DWMSBT_TABBEDWINDOW` Mica Alt,
//!   `DWMSBT_TRANSIENTWINDOW` Desktop Acrylic)
//! - `DWMWA_USE_IMMERSIVE_DARK_MODE` for dark window chrome & system menus
//! - `DWMWA_WINDOW_CORNER_PREFERENCE` (`DWMWCP_ROUND`) for crisp concentric window corners
//! - `DWMWA_BORDER_COLOR` tuned per appearance & activation state
//! - Custom transparent titlebar + trailing 3×46px controls with `WindowControlArea::Max`
//!   enabling native Windows 11 Snap Layouts
//! - Unified Apple HIG typography (`SF Pro Text` / `SF Pro Display` / `PingFang SC` / `SF Mono`)

use std::ffi::c_void;
use std::mem::size_of;

use gpui::{App, TitlebarOptions, Window, WindowBackgroundAppearance, px};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE, DWMNCRP_DISABLED,
    DWMNCRP_USEWINDOWSTYLE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DEFAULT, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    DWMSBT_TABBEDWINDOW, DWMSBT_TRANSIENTWINDOW, DwmSetWindowAttribute,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::WindowsAndMessaging::{
    IsZoomed, SPI_GETCLIENTAREAANIMATION, SW_MAXIMIZE, SW_RESTORE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ShowWindowAsync, SystemParametersInfoW,
};
use windows::core::{BOOL, w};

use crate::keymap::{LogicalShortcut, format_ctrl_style_display, format_ctrl_style_keystroke};
use crate::menu::{AppMenuModel, MenuHostMode};
use crate::scroll::ScrollProfile;
use crate::traits::{
    MaterialResolution, PlatformAdapter, TitlebarInsets, WindowControlsPlacement, WindowMaterial,
};
use crate::typography::FontStack;

pub struct Windows11Backend;

impl PlatformAdapter for Windows11Backend {
    fn id(&self) -> &'static str {
        "windows-11"
    }

    fn display_name(&self) -> &'static str {
        #[cfg(target_arch = "aarch64")]
        {
            "Windows 11 (ARM64)"
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            "Windows 11 (x64)"
        }
    }

    fn titlebar_options(&self, title: Option<&str>) -> TitlebarOptions {
        TitlebarOptions {
            title: title.map(|t| t.to_string().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }
    }

    fn titlebar_insets(&self, is_maximized: bool, _is_fullscreen: bool) -> TitlebarInsets {
        // Standard Win11 custom caption area: 3 buttons × 46px = 138px on trailing edge.
        // Slightly compact height (36px) aligns with Apple HIG desktop density while keeping
        // Win11 Snap Layouts hover target generous and accurate.
        TitlebarInsets {
            height: if is_maximized { px(34.0) } else { px(36.0) },
            leading: px(10.0),
            trailing: px(138.0),
            placement: WindowControlsPlacement::TrailingCustom,
            render_custom_window_controls: true,
        }
    }

    fn preferred_window_background(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Transparent
    }

    fn supports_client_rounded_frame(&self) -> bool {
        true
    }

    fn apply_window_material(
        &self,
        window: &mut Window,
        material: WindowMaterial,
        is_dark: bool,
        is_active: bool,
    ) -> MaterialResolution {
        let transparency_enabled = is_win11_transparency_enabled();
        let effective_material = if transparency_enabled {
            material
        } else {
            WindowMaterial::Opaque
        };
        let mut gpui_appearance = match effective_material {
            WindowMaterial::MicaOrVibrancy => WindowBackgroundAppearance::MicaBackdrop,
            WindowMaterial::MicaAltOrSidebar => WindowBackgroundAppearance::MicaAltBackdrop,
            // On Win11 22H2+, pair `MicaBackdrop` (transparent D3D11 clear without legacy Win10 SWCA)
            // with `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` below to avoid dual Acrylic.
            WindowMaterial::AcrylicOrTransient => WindowBackgroundAppearance::MicaBackdrop,
            WindowMaterial::Opaque => WindowBackgroundAppearance::Opaque,
        };

        // Reset any stale legacy SetWindowCompositionAttribute accent state (e.g. when switching
        // out of `Transparent` custom frame into Mica/MicaAlt/Acrylic) before applying DWM backdrop.
        if effective_material != WindowMaterial::Opaque {
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        }
        window.set_background_appearance(gpui_appearance);

        let applied = extract_hwnd(window).is_some_and(|hwnd| {
            apply_dwm_attributes(hwnd, effective_material, is_dark, is_active).is_ok()
        });
        let translucent_active = effective_material != WindowMaterial::Opaque && applied;
        if !applied && effective_material != WindowMaterial::Opaque {
            gpui_appearance = WindowBackgroundAppearance::Opaque;
            window.set_background_appearance(gpui_appearance);
        }

        MaterialResolution {
            requested: material,
            translucent_active,
            gpui_appearance,
        }
    }

    fn apply_transparent_custom_frame(
        &self,
        window: &mut Window,
        is_dark: bool,
        _is_active: bool,
    ) -> bool {
        let Some(hwnd) = extract_hwnd(window) else {
            return false;
        };
        let dark_flag = BOOL::from(is_dark);
        let backdrop_none: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_NONE;
        let no_round: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_DONOTROUND;
        let default_round: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_DEFAULT;
        let border_none: u32 = DWMWA_COLOR_NONE;
        let ncrp_disabled: u32 = DWMNCRP_DISABLED.0 as u32;
        let ncrp_default: u32 = DWMNCRP_USEWINDOWSTYLE.0 as u32;
        let ok = unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_flag as *const BOOL).cast::<c_void>(),
                size_of::<BOOL>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&backdrop_none as *const DWM_SYSTEMBACKDROP_TYPE).cast::<c_void>(),
                size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            );
            let r_corner = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&no_round as *const DWM_WINDOW_CORNER_PREFERENCE).cast::<c_void>(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
            let r_border = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&border_none as *const u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            );
            if r_corner.is_ok() && r_border.is_ok() {
                let r_ncrp = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_NCRENDERING_POLICY,
                    (&ncrp_disabled as *const u32).cast::<c_void>(),
                    size_of::<u32>() as u32,
                );
                if r_ncrp.is_ok() {
                    true
                } else {
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_NCRENDERING_POLICY,
                        (&ncrp_default as *const u32).cast::<c_void>(),
                        size_of::<u32>() as u32,
                    );
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE,
                        (&default_round as *const DWM_WINDOW_CORNER_PREFERENCE).cast::<c_void>(),
                        size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
                    );
                    false
                }
            } else {
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    (&default_round as *const DWM_WINDOW_CORNER_PREFERENCE).cast::<c_void>(),
                    size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
                );
                false
            }
        };
        if ok {
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
        }
        ok
    }

    fn toggle_maximize(&self, window: &mut Window) {
        if window.is_fullscreen() {
            window.toggle_fullscreen();
            return;
        }
        if let Some(hwnd) = extract_hwnd(window) {
            unsafe {
                let cmd = if IsZoomed(hwnd).as_bool() {
                    SW_RESTORE
                } else {
                    SW_MAXIMIZE
                };
                let _ = ShowWindowAsync(hwnd, cmd);
            }
        } else {
            window.zoom_window();
        }
    }

    fn format_gpui_keystroke(&self, shortcut: &LogicalShortcut) -> String {
        format_ctrl_style_keystroke(shortcut)
    }

    fn format_display_shortcut(&self, shortcut: &LogicalShortcut) -> String {
        format_ctrl_style_display(shortcut)
    }

    fn menu_host_mode(&self) -> MenuHostMode {
        MenuHostMode::InWindowTrigger
    }

    fn install_app_menus(&self, _model: &AppMenuModel, _cx: &mut App) {
        // Windows 11 renders the declarative menu tree inside the compact titlebar trigger
        // popover rather than a legacy Win32 menu bar.
    }

    fn font_stack(&self) -> FontStack {
        FontStack::portable_unified()
    }

    fn scroll_profile(&self) -> ScrollProfile {
        ScrollProfile {
            wheel_lines_per_notch: 3.0,
            wheel_line_height_px: 20.0,
            smooth_trackpad_pixel_delta: true,
            rubber_band_overscroll: false,
        }
    }

    fn prefers_reduced_motion(&self) -> bool {
        let mut animations_enabled = BOOL(1);
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some((&mut animations_enabled as *mut BOOL).cast::<c_void>()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .is_ok()
        };
        ok && !animations_enabled.as_bool()
    }
}

fn extract_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut c_void)),
        _ => None,
    }
}

fn apply_dwm_attributes(
    hwnd: HWND,
    material: WindowMaterial,
    is_dark: bool,
    is_active: bool,
) -> windows::core::Result<()> {
    // 1. Restore default DWM non-client rendering policy & sync immersive dark mode.
    let ncrp_default: u32 = DWMNCRP_USEWINDOWSTYLE.0 as u32;
    let dark_flag = BOOL::from(is_dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            (&ncrp_default as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_flag as *const BOOL).cast::<c_void>(),
            size_of::<BOOL>() as u32,
        );
    }

    // 2. Enforce Win11 standard rounded corners (`DWMWCP_ROUND`, 8px radius).
    let corner_pref: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner_pref as *const DWM_WINDOW_CORNER_PREFERENCE).cast::<c_void>(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
    }

    // 3. Apply Windows 11 system backdrop material.
    // Only the backdrop result determines transparency. The other attributes are cosmetic.
    let backdrop_type: DWM_SYSTEMBACKDROP_TYPE = match material {
        WindowMaterial::MicaOrVibrancy => DWMSBT_MAINWINDOW,
        WindowMaterial::MicaAltOrSidebar => DWMSBT_TABBEDWINDOW,
        WindowMaterial::AcrylicOrTransient => DWMSBT_TRANSIENTWINDOW,
        WindowMaterial::Opaque => DWMSBT_NONE,
    };
    let backdrop_result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&backdrop_type as *const DWM_SYSTEMBACKDROP_TYPE).cast::<c_void>(),
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        )
    };

    // 4. Fine-tune 1px outer window hairline border color (COLORREF is 0x00BBGGRR)
    // using true achromatic Apple macOS neutral grays per active/inactive state.
    let border_colorref: u32 = match (is_dark, is_active) {
        (true, true) => 0x003C3C3C,   // Subtle dark-mode active neutral rim
        (true, false) => 0x002B2B2B,  // Quieter inactive dark rim
        (false, true) => 0x00CCCCCC,  // Crisp light-mode neutral hairline
        (false, false) => 0x00DDDDDD, // Softened inactive light rim
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border_colorref as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
    }
    backdrop_result
}

/// Checks Windows 11 Personalization -> "Transparency effects" (`EnableTransparency` DWORD).
fn is_win11_transparency_enabled() -> bool {
    let mut value: u32 = 1;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast::<c_void>()),
            Some(&mut size),
        )
    };
    if status == ERROR_SUCCESS {
        value != 0
    } else {
        true
    }
}
