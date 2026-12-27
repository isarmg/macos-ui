//! OS-idiomatic trackpad and scroll-wheel physics configuration.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollProfile {
    /// Discrete mouse-wheel lines per detent notch.
    pub wheel_lines_per_notch: f32,
    /// Line height in logical pixels used to translate wheel lines to delta.
    pub wheel_line_height_px: f32,
    /// Preserve smooth sub-pixel deltas from precision touchpads.
    pub smooth_trackpad_pixel_delta: bool,
    /// macOS-style elastic rubber-band overscroll (disabled on Windows to respect OS norms).
    pub rubber_band_overscroll: bool,
}
