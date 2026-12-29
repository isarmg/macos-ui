//! GPUI global theme state and synchronization into `gpui_base::Theme`.

use gpui::{App, Global};
use ui_platform::PlatformContext;

use crate::metrics::{TextScale, TypographyScale};
use crate::palette::{resolve_tokens, resolve_tokens_with_contrast};
use crate::tokens::{
    AccentColor, AppearanceMode, DesignLanguage, GlassClarity, ThemeTokens, UiLocale,
    WindowActivity,
};

/// Global reactive theme holder stored in GPUI `App`.
#[derive(Clone)]
pub struct ThemeState {
    pub tokens: ThemeTokens,
    pub follow_system: bool,
    pub simulated_inactive: bool,
    real_window_active: bool,
    /// Preserves the user's preferred backdrop translucency & frost across Reduce Transparency toggles.
    user_backdrop_translucent: bool,
    user_glass_frost: f32,
    accessibility_reduce_transparency: bool,
    clarity_opaque: bool,
}

impl Global for ThemeState {}

impl ThemeState {
    pub fn init(cx: &mut App) {
        let platform = PlatformContext::global(cx);
        let reduced_motion = platform.prefers_reduced_motion();
        let tokens = resolve_tokens(AppearanceMode::Light, WindowActivity::Active, false, reduced_motion);
        let initial_frost = tokens.glass_frost;

        let state = Self {
            tokens,
            follow_system: true,
            simulated_inactive: false,
            real_window_active: true,
            user_backdrop_translucent: false,
            user_glass_frost: initial_frost,
            accessibility_reduce_transparency: false,
            clarity_opaque: false,
        };
        project_to_gpui_base(&state.tokens, cx);
        cx.set_global(state);
    }

    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn set_appearance(&mut self, mode: AppearanceMode, follow_system: bool, cx: &mut App) {
        self.follow_system = follow_system;
        self.recompute(mode, self.effective_activity(), self.user_backdrop_translucent, cx);
    }

    pub fn sync_system_appearance(&mut self, appearance: gpui::WindowAppearance, cx: &mut App) {
        if self.follow_system {
            let mode = AppearanceMode::from_gpui(appearance);
            self.recompute(mode, self.effective_activity(), self.user_backdrop_translucent, cx);
        }
    }

    pub fn set_window_active(&mut self, active: bool, cx: &mut App) {
        self.real_window_active = active;
        let activity = self.effective_activity();
        self.recompute(self.tokens.mode, activity, self.user_backdrop_translucent, cx);
    }

    pub fn set_simulated_inactive(&mut self, simulated_inactive: bool, cx: &mut App) {
        self.simulated_inactive = simulated_inactive;
        let activity = self.effective_activity();
        self.recompute(self.tokens.mode, activity, self.user_backdrop_translucent, cx);
    }

    pub fn set_backdrop_translucent(&mut self, translucent: bool, cx: &mut App) {
        self.user_backdrop_translucent = translucent;
        self.recompute(self.tokens.mode, self.effective_activity(), translucent, cx);
    }

    pub fn set_design_language(&mut self, language: DesignLanguage, cx: &mut App) {
        self.recompute_all(
            language,
            self.tokens.accent_color,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            self.tokens.reduce_transparency,
            cx,
        );
    }

    pub fn set_accent_color(&mut self, accent: AccentColor, cx: &mut App) {
        self.recompute_all(
            self.tokens.language,
            accent,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            self.tokens.reduce_transparency,
            cx,
        );
    }

    pub fn set_glass_clarity(&mut self, clarity: GlassClarity, cx: &mut App) {
        self.clarity_opaque = clarity.is_opaque();
        if !self.clarity_opaque {
            self.user_glass_frost = clarity.frost();
        }
        let effective_reduce = self.accessibility_reduce_transparency || self.clarity_opaque;
        self.recompute_all(
            self.tokens.language,
            self.tokens.accent_color,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            effective_reduce,
            cx,
        );
    }

    pub fn set_glass_frost(&mut self, frost: f32, cx: &mut App) {
        let sanitized = if frost.is_finite() {
            frost.clamp(0.0, 1.0)
        } else {
            0.45
        };
        self.user_glass_frost = sanitized;
        // Setting an explicit frost value exits `GlassClarity::Opaque` while still honoring
        // the system/user accessibility `reduce_transparency` preference.
        self.clarity_opaque = false;
        let effective_reduce = self.accessibility_reduce_transparency || self.clarity_opaque;
        self.recompute_all(
            self.tokens.language,
            self.tokens.accent_color,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            effective_reduce,
            cx,
        );
    }

    /// Returns whether the explicit accessibility "Reduce Transparency" override is enabled
    /// (independent of the `GlassClarity::Opaque` preset).
    pub fn accessibility_reduce_transparency(&self) -> bool {
        self.accessibility_reduce_transparency
    }

    /// Toggles Apple Accessibility "Reduce Transparency" (forces all Liquid Glass surfaces opaque)
    /// while preserving the user's underlying `glass_frost` and `backdrop_translucent` preferences.
    pub fn set_reduce_transparency(&mut self, reduce: bool, cx: &mut App) {
        self.accessibility_reduce_transparency = reduce;
        if !reduce {
            // Turning off Reduce Transparency also exits `GlassClarity::Opaque` so controls
            // bound to `tokens.reduce_transparency` can never get permanently locked out.
            self.clarity_opaque = false;
        }
        let effective_reduce = self.accessibility_reduce_transparency || self.clarity_opaque;
        self.recompute_all(
            self.tokens.language,
            self.tokens.accent_color,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            effective_reduce,
            cx,
        );
    }

    /// Toggles Apple Accessibility "Increase Contrast" (opaque borders, elevated secondary/tertiary ink,
    /// and Switch AX `I`/`○` track labels, calibrated to Apple 27 `Color Contrast`).
    pub fn set_increased_contrast(&mut self, increased: bool, cx: &mut App) {
        let effective_reduce = self.accessibility_reduce_transparency || self.clarity_opaque;
        self.recompute_with_contrast(
            self.tokens.language,
            self.tokens.accent_color,
            self.tokens.mode,
            self.effective_activity(),
            self.user_backdrop_translucent,
            self.user_glass_frost,
            effective_reduce,
            increased,
            cx,
        );
    }

    /// Updates Apple HIG Dynamic Type text scale across all controls and typography tokens.
    pub fn set_text_scale(&mut self, scale: TextScale, cx: &mut App) {
        self.tokens.typography = TypographyScale::for_scale(scale);
        project_to_gpui_base(&self.tokens, cx);
    }

    /// Switches the global UI localization bundle (`UiLocale::zh_cn()`, `UiLocale::en_us()`, or custom).
    pub fn set_locale(&mut self, locale: UiLocale, cx: &mut App) {
        self.tokens.locale = locale;
        project_to_gpui_base(&self.tokens, cx);
    }

    /// Sets an arbitrary custom brand accent color (`0xRRGGBB`).
    pub fn set_custom_accent(&mut self, rgb_hex: u32, cx: &mut App) {
        self.set_accent_color(AccentColor::custom_hex(rgb_hex), cx);
    }

    pub fn effective_activity(&self) -> WindowActivity {
        if self.simulated_inactive || !self.real_window_active {
            WindowActivity::Inactive
        } else {
            WindowActivity::Active
        }
    }

    fn recompute(
        &mut self,
        mode: AppearanceMode,
        activity: WindowActivity,
        backdrop_translucent: bool,
        cx: &mut App,
    ) {
        let effective_reduce = self.accessibility_reduce_transparency || self.clarity_opaque;
        self.recompute_all(
            self.tokens.language,
            self.tokens.accent_color,
            mode,
            activity,
            backdrop_translucent,
            self.user_glass_frost,
            effective_reduce,
            cx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn recompute_all(
        &mut self,
        language: DesignLanguage,
        accent: AccentColor,
        mode: AppearanceMode,
        activity: WindowActivity,
        backdrop_translucent: bool,
        frost: f32,
        reduce_transparency: bool,
        cx: &mut App,
    ) {
        self.recompute_with_contrast(
            language,
            accent,
            mode,
            activity,
            backdrop_translucent,
            frost,
            reduce_transparency,
            self.tokens.increased_contrast,
            cx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn recompute_with_contrast(
        &mut self,
        language: DesignLanguage,
        accent: AccentColor,
        mode: AppearanceMode,
        activity: WindowActivity,
        backdrop_translucent: bool,
        frost: f32,
        reduce_transparency: bool,
        increased_contrast: bool,
        cx: &mut App,
    ) {
        let reduced = self.tokens.motion.reduced;
        let text_scale = self.tokens.typography.scale;
        let locale = self.tokens.locale.clone();
        self.tokens = resolve_tokens_with_contrast(
            language,
            accent,
            mode,
            activity,
            backdrop_translucent,
            frost,
            reduce_transparency,
            increased_contrast,
            reduced,
        );
        self.tokens.typography = TypographyScale::for_scale(text_scale);
        self.tokens.locale = locale;
        project_to_gpui_base(&self.tokens, cx);
    }
}

/// Projects our Apple HIG tokens into `gpui_base::Theme` so headless primitives
/// (`gpui_base::Input` selection/caret, `Scrollbar`, `ResizablePanel`) inherit our palette seamlessly.
pub fn project_to_gpui_base(tokens: &ThemeTokens, cx: &mut App) {
    let platform = PlatformContext::global(cx);
    let fonts = platform.font_stack();

    let base_theme = gpui_base::Theme::global_mut(cx);
    base_theme.appearance = match tokens.mode {
        AppearanceMode::Light => gpui_base::ThemeAppearance::Light,
        AppearanceMode::Dark => gpui_base::ThemeAppearance::Dark,
    };

    let c = &mut base_theme.tokens.colors;
    c.background = tokens.surface.l1_content;
    c.foreground = tokens.text.primary;
    c.surface = tokens.surface.l2_elevated;
    c.surface_foreground = tokens.text.primary;
    c.primary = tokens.control.accent;
    c.primary_foreground = tokens.text.on_accent;
    c.secondary = tokens.control.fill_secondary;
    c.secondary_foreground = tokens.text.primary;
    c.muted = tokens.surface.l1_subtle;
    c.muted_foreground = tokens.text.secondary;
    c.accent = tokens.control.sidebar_selection_bg;
    c.accent_foreground = tokens.control.sidebar_selection_text;
    c.destructive = tokens.control.destructive;
    c.destructive_foreground = tokens.text.on_accent;
    c.border = tokens.border.hairline;
    c.input = tokens.control.input_border;
    c.ring = tokens.control.focus_ring_color;
    c.selection = tokens.control.input_selection;

    base_theme.tokens.typography.sans = fonts.ui_sans;
    base_theme.tokens.typography.mono = fonts.mono;
    base_theme.tokens.radius.sm = tokens.radius.control_xs;
    base_theme.tokens.radius.md = tokens.radius.control;
    base_theme.tokens.radius.lg = tokens.radius.popover;
    base_theme.tokens.radius.xl = tokens.radius.modal;
}

/// Convenience extension trait for ergonomic token access in `ui-kit` render methods.
pub trait ActiveThemeExt {
    fn theme_tokens(&self) -> &ThemeTokens;
    fn theme_state(&self) -> &ThemeState;
}

impl ActiveThemeExt for App {
    fn theme_tokens(&self) -> &ThemeTokens {
        &ThemeState::global(self).tokens
    }

    fn theme_state(&self) -> &ThemeState {
        ThemeState::global(self)
    }
}
