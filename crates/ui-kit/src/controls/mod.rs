//! Core macOS 27 desktop controls (`20 / 24 / 28 / 36pt` AppKit scale, strictly concentric G⁴ corners).

pub mod badge;
pub mod button;
pub mod checkbox;
pub mod color_well;
pub mod combo_box;
pub mod disclosure;
pub mod popup_button;
pub mod progress;
pub mod radio;
pub mod rating;
pub mod segmented;
pub mod separator;
pub mod slider;
pub mod stepper;
pub mod switch;
pub mod text_field;
pub mod token_field;

pub use badge::{Badge, BadgeVariant, FinderTagColor, TagDot};
pub use button::{Button, ButtonVariant};
pub use checkbox::{Checkbox, CheckboxState};
pub use color_well::ColorWell;
pub use combo_box::ComboBox;
pub use disclosure::Disclosure;
pub use popup_button::{PopUpButton, PopUpOption};
pub use progress::{CapacityBar, ProgressBar, Spinner, StorageBar, StorageSegment};
pub use radio::Radio;
pub use rating::RatingControl;
pub use segmented::{SegmentItem, SegmentedControl};
pub use separator::{Separator, SeparatorOrientation};
pub use slider::Slider;
pub use stepper::Stepper;
pub use switch::Switch;
pub use text_field::TextField;
pub use token_field::TokenField;

// InputBase owns styling and accessibility. InputState owns editing and focus.
fn sync_input_focus(
    state: &gpui::Entity<gpui_base::input::InputState>,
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
