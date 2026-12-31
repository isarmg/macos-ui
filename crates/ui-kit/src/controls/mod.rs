//! Core macOS 27 desktop controls (caller-owned heights, strictly concentric G⁴ corners).

pub mod app_icon;
pub mod badge;
pub mod button;
mod capsule_label;
pub mod checkbox;
pub mod color_well;
pub mod combo_box;
pub mod date_picker;
pub mod disclosure;
pub mod feedback;
pub mod icon;
pub mod image_well;
pub mod multi_select;
pub mod number_field;
pub mod popup_button;
pub mod progress;
pub mod radio;
pub mod rating;
pub mod rich_content;
pub mod segmented;
pub mod separator;
pub mod slider;
pub mod stepper;
pub mod svg_icon;
pub mod switch;
pub mod text_field;
pub mod token_field;

pub use app_icon::{AppIcon, AppIconStyle};
pub use badge::{Badge, BadgeVariant, FinderTagColor, TagDot};
pub use button::{ArrowButton, ArrowDirection, Button, ButtonVariant, SplitButton};
pub use checkbox::{Checkbox, CheckboxState};
pub use color_well::{ColorWell, ColorWheel, format_hex_rgb};
pub use combo_box::ComboBox;
pub use date_picker::{Calendar, CalendarDate, CalendarDateRange, DatePicker, DateRangePicker, TimeOfDay, TimePicker};
pub use disclosure::{Disclosure, DisclosureButton, DisclosureTriangle};
pub use feedback::{Accordion, AccordionItem, Banner, BannerVariant, EmptyState, Skeleton};
pub use icon::{Icon, IconName, IconRenderingMode, IconWeight};
pub use image_well::ImageWell;
pub use multi_select::{MultiSelect, MultiSelectOption};
pub use number_field::{NumberField, format_number, parse_number, step_number};
pub use popup_button::{PopUpButton, PopUpOption, PullDownButton};
pub use progress::{CapacityBar, CircularProgress, ProgressBar, Spinner, StorageBar, StorageSegment};
pub use radio::Radio;
pub use rating::RatingControl;
pub use rich_content::{CodeBlock, MarkdownBlock, MarkdownView, TokenKind, parse_markdown_blocks, tokenize_code_line};
pub use segmented::{SegmentItem, SegmentedControl};
pub use separator::{Separator, SeparatorOrientation};
pub use slider::{CircularSlider, Slider};
pub use stepper::Stepper;
pub use svg_icon::SvgIcon;
pub use switch::Switch;
pub use text_field::{SecureField, TextArea, TextField, TextareaState};
pub use token_field::TokenField;

/// Apple macOS 27 official 5-tier desktop control scale (`Mini / Small / Regular / Large / XL`).
///
/// Provides uniform sizing across non-capsule controls (`Checkbox`, `Radio`, `Switch`, `Spinner`,
/// `TrafficLights`) aligned with Apple's `Apple macOS 27 UI Kit.sketch` 5-size matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlSize {
    Mini,
    Small,
    #[default]
    Regular,
    Large,
    ExtraLarge,
}

impl ControlSize {
    /// Side length for `Checkbox` (`12 / 14 / 16 / 18 / 20pt`).
    pub fn checkbox_px(self) -> gpui::Pixels {
        gpui::px(match self {
            Self::Mini => 12.0,
            Self::Small => 14.0,
            Self::Regular => 16.0,
            Self::Large => 18.0,
            Self::ExtraLarge => 20.0,
        })
    }

    /// Diameter for `Radio` (`12 / 14 / 16 / 18 / 20pt`).
    pub fn radio_px(self) -> gpui::Pixels {
        self.checkbox_px()
    }

    /// `(width, height)` for `Switch` track (`30×14 / 36×18 / 40×20 / 44×22 / 48×24pt`).
    pub fn switch_px(self) -> (gpui::Pixels, gpui::Pixels) {
        let (w, h) = match self {
            Self::Mini => (30.0, 14.0),
            Self::Small => (36.0, 18.0),
            Self::Regular => (40.0, 20.0),
            Self::Large => (44.0, 22.0),
            Self::ExtraLarge => (48.0, 24.0),
        };
        (gpui::px(w), gpui::px(h))
    }

    /// Diameter for `Spinner` (`12 / 14 / 20 / 28 / 35pt`).
    pub fn spinner_px(self) -> gpui::Pixels {
        gpui::px(match self {
            Self::Mini => 12.0,
            Self::Small => 14.0,
            Self::Regular => 20.0,
            Self::Large => 28.0,
            Self::ExtraLarge => 35.0,
        })
    }

    /// Orb diameter for `TrafficLights` (`10 / 10 / 12 / 14 / 14pt`, supporting Utility Panel).
    pub fn traffic_light_px(self) -> gpui::Pixels {
        gpui::px(match self {
            Self::Mini | Self::Small => 10.0,
            Self::Regular => 12.0,
            Self::Large | Self::ExtraLarge => 14.0,
        })
    }
}

// InputBase owns styling and accessibility. InputBaseState owns editing and focus.
fn sync_input_focus<M: gpui_base::input::InputModeKind + 'static>(
    state: &gpui::Entity<gpui_base::input::InputBaseState<M>>,
    disabled: bool,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) -> bool {
    use gpui::Focusable;
    if state.read(cx).presentation().is_disabled() != disabled {
        state.update(cx, |input, cx| input.set_disabled(disabled, cx));
    }
    let focused = state.read(cx).focus_handle(cx).is_focused(window);
    if disabled && focused {
        window.blur(cx);
    }
    focused && !disabled
}

/// Resolves the canonical `(fill_color, border_color)` pair for text/numeric/search input frames
/// across Light and Dark modes (keeping Dark-mode focused fields crisp without blue focus halos).
pub(crate) fn input_frame_colors(
    tokens: &ui_theme::ThemeTokens,
    disabled: bool,
    is_focused: bool,
    has_error: bool,
) -> (gpui::Hsla, gpui::Hsla) {
    let fill = if disabled {
        tokens.control.input_bg_disabled
    } else if tokens.mode.is_dark() && is_focused {
        gpui::Hsla::from(gpui::rgba(0xFFFFFF18))
    } else {
        tokens.control.input_bg
    };
    let border = if has_error {
        tokens.control.destructive
    } else if is_focused && !disabled {
        tokens.control.input_border_focus
    } else {
        tokens.control.input_border
    };
    (fill, border)
}

/// Cached opt-in check for `MACOS_UI_CAPSULE_AUDIT=1` so hot render paths avoid
/// per-control environment lock acquisition and string allocation.
pub(crate) fn capsule_audit_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("MACOS_UI_CAPSULE_AUDIT").as_deref() == Ok("1"))
}

/// Opt-in geometry probe for real component audit mode. The absolute canvas
/// participates in painting only, never modifies the control layout/hit area.
fn capsule_audit_box(id: String, label: gpui::SharedString, spec: ui_theme::ContinuousCornerSpec, metrics: ui_theme::CapsuleMetrics) -> Option<gpui::AnyElement> {
    use gpui::{IntoElement, Styled, canvas};
    if !capsule_audit_enabled() { return None; }
    Some(canvas(|_, _, _| (), move |bounds, (), window, _| {
        eprintln!("CAPSULE_BOX\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
            id, label.replace(['\n','\t'], " "),
            f32::from(bounds.origin.x), f32::from(bounds.origin.y),
            f32::from(bounds.size.width), f32::from(bounds.size.height),
            window.scale_factor());
        eprintln!("CAPSULE_SIZE\t{}\t{:.3}\t{:.3}\t{:.3}",id,f32::from(metrics.nominal_height),f32::from(metrics.text_size),f32::from(metrics.line_height));
        if spec.is_capsule {
            // This is the same contour spec consumed by the real GPU layer.
            // The sampled capsule comb describes the virtual parent; apply
            // the same normal offset as the paint path before measuring.
            let off = f32::from(spec.parent_inset + spec.normal_offset);
            let points = spec.sample_top_right_curvature_comb(bounds, 48).into_iter().map(|(p,n,_)| {
                let x = f32::from(p.x-bounds.origin.x) + off*n.0;
                let y = f32::from(p.y-bounds.origin.y) + off*n.1;
                format!("{x:.4},{y:.4}")
            }).collect::<Vec<_>>().join(";");
            eprintln!("CAPSULE_EDGE\t{}\t{}", id,points);
        }
    }).absolute().inset_0().into_any_element())
}
