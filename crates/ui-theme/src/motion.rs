//! Restrained desktop micro-motion timings (120–180ms) and easing curves.

use std::time::Duration;

/// Apple-like restrained cubic-bezier curves (snappy start, calm settle, zero bouncy overshoot).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionCurve {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl MotionCurve {
    /// Standard Apple ease-out (`cubic-bezier(0.22, 1.0, 0.36, 1.0)`).
    pub const EASE_OUT: Self = Self {
        x1: 0.22,
        y1: 1.0,
        x2: 0.36,
        y2: 1.0,
    };

    /// Subtle symmetric ease for opacity/tint transitions.
    pub const EASE_IN_OUT: Self = Self {
        x1: 0.4,
        y1: 0.0,
        x2: 0.2,
        y2: 1.0,
    };

    /// Evaluates an analytical ease-out approximation for GPUI `Animation::with_easing`.
    pub fn eval_ease_out(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionTokens {
    /// 120ms — button hover/active feedback, focus ring fade.
    pub fast: Duration,
    /// 150ms — SegmentedControl thumb glide, Popover entrance.
    pub standard: Duration,
    /// 180ms — Modal sheet scale/fade, sidebar panel reveal.
    pub gentle: Duration,
    pub curve: MotionCurve,
    pub reduced: bool,
}

impl MotionTokens {
    pub fn new(reduced: bool) -> Self {
        if reduced {
            Self {
                fast: Duration::ZERO,
                standard: Duration::ZERO,
                gentle: Duration::ZERO,
                curve: MotionCurve::EASE_OUT,
                reduced: true,
            }
        } else {
            Self {
                fast: Duration::from_millis(120),
                standard: Duration::from_millis(150),
                gentle: Duration::from_millis(180),
                curve: MotionCurve::EASE_OUT,
                reduced: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_stay_within_120_to_180_ms_and_collapse_when_reduced() {
        let normal = MotionTokens::new(false);
        assert_eq!(normal.fast, Duration::from_millis(120));
        assert_eq!(normal.standard, Duration::from_millis(150));
        assert_eq!(normal.gentle, Duration::from_millis(180));

        let reduced = MotionTokens::new(true);
        assert_eq!(reduced.fast, Duration::ZERO);
        assert_eq!(reduced.standard, Duration::ZERO);
        assert_eq!(reduced.gentle, Duration::ZERO);
    }
}
