//! Physical-pixel alignment utilities for non-integer Windows DPI scaling (100% / 125% / 150%).
//!
//! At 125% (1.25x) or 150% (1.5x) scaling, a logical `1.0px` border maps to `1.25` or `1.5`
//! physical device pixels, causing blurry anti-aliased gray seams or uneven border thickness.
//! `PhysicalPixelGrid::hairline()` yields an exact 1-physical-pixel logical width (`1.0 / scale`),
//! while `snap()` rounds logical dimensions onto exact physical pixel boundaries.

use gpui::{Pixels, Window, px};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicalPixelGrid {
    scale_factor: f32,
}

impl PhysicalPixelGrid {
    pub fn new(scale_factor: f32) -> Self {
        Self {
            scale_factor: if scale_factor.is_finite() && scale_factor > 0.0 {
                scale_factor
            } else {
                1.0
            },
        }
    }

    pub fn from_window(window: &Window) -> Self {
        Self::new(window.scale_factor())
    }

    pub fn scale_factor(self) -> f32 {
        self.scale_factor
    }

    pub fn scale_percent(self) -> u32 {
        (self.scale_factor * 100.0).round() as u32
    }

    /// Exact 1 physical device pixel expressed in logical pixels.
    ///
    /// - 100% (`1.00`): `1.0000 px`
    /// - 125% (`1.25`): `0.8000 px`
    /// - 150% (`1.50`): `0.6667 px`
    /// - 200% (`2.00`): `0.5000 px`
    pub fn hairline(self) -> Pixels {
        px(1.0 / self.scale_factor)
    }

    /// Exact `n` physical device pixels expressed in logical pixels.
    pub fn physical_px(self, count: u32) -> Pixels {
        px(count as f32 / self.scale_factor)
    }

    /// Snaps a logical measurement to the nearest physical device pixel boundary.
    pub fn snap(self, logical: Pixels) -> Pixels {
        let v: f32 = logical.into();
        px((v * self.scale_factor).round() / self.scale_factor)
    }

    /// Snaps a logical container height to the nearest **even** physical device pixel count.
    ///
    /// Critical for nested concentric capsules (`SegmentedControl`, `Switch`, `ColorWell`, `TabBar`)
    /// at non-integer Windows DPI scaling (125% / 150%): an even outer physical height combined
    /// with an integer physical inset `t` guarantees `inner = outer - 2*t` is also even and yields
    /// identical `top == bottom == left == right` physical pixel gaps (zero 1px subpixel drift!).
    pub fn snap_even(self, logical: Pixels) -> Pixels {
        let v: f32 = logical.into();
        let even_phys = ((v * self.scale_factor) * 0.5).round() * 2.0;
        px(even_phys.max(2.0) / self.scale_factor)
    }

    /// Ceil to an even physical-pixel envelope; positive content never clips.
    /// Uses f64 with tiny ULP tolerance so re-snapping an already-snapped value stays idempotent at 175% DPI.
    pub fn snap_even_ceil(self, logical: Pixels) -> Pixels {
        let v = f32::from(logical) as f64;
        let s = self.scale_factor as f64;
        let half_phys = ((v * s * 0.5) - 1e-4).ceil().max(0.0);
        px(((half_phys * 2.0) / s) as f32)
    }

    /// Snaps upwards so borders/containers never round down below the requested size.
    /// Uses f64 with tiny ULP tolerance so re-snapping an already-snapped value stays idempotent at 175% DPI.
    pub fn snap_ceil(self, logical: Pixels) -> Pixels {
        let v = f32::from(logical) as f64;
        let s = self.scale_factor as f64;
        let phys = (v * s - 1e-4).ceil();
        px((phys / s) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hairline_maps_to_exact_one_physical_pixel_at_fractional_dpi() {
        for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            let grid = PhysicalPixelGrid::new(scale);
            let logical: f32 = grid.hairline().into();
            let physical = logical * scale;
            assert!(
                (physical - 1.0).abs() < 1e-4,
                "scale={scale} produced physical={physical}"
            );
        }
    }

    #[test]
    fn snap_aligns_fractional_values_to_integer_device_pixels() {
        let grid_125 = PhysicalPixelGrid::new(1.25);
        let snapped: f32 = grid_125.snap(px(1.0)).into();
        // 1.0 * 1.25 = 1.25 -> rounds to 1 physical pixel = 0.8 logical px.
        assert!((snapped - 0.8).abs() < 1e-4);

        let grid_150 = PhysicalPixelGrid::new(1.5);
        let snapped_2: f32 = grid_150.snap(px(1.0)).into();
        // 1.0 * 1.5 = 1.5 -> rounds to 2 physical pixels = 1.3333 logical px.
        assert!((snapped_2 * 1.5 - 2.0).abs() < 1e-4);
    }

    #[test]
    fn snap_even_guarantees_identical_four_side_gaps_at_125_and_150_dpi() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let grid = PhysicalPixelGrid::new(scale);
            for (h_logical, inset_logical) in [(24.0, 2.0), (20.0, 2.0), (17.0, 2.0), (24.0, 4.0)] {
                let h_out: f32 = grid.snap_even(px(h_logical)).into();
                let inset: f32 = grid.snap(px(inset_logical)).into();
                let h_out_p = (h_out * scale).round() as i32;
                let inset_p = (inset * scale).round() as i32;
                let h_in_p = h_out_p - 2 * inset_p;
                assert_eq!(h_out_p % 2, 0, "outer height must be even physical px at scale={scale}");
                assert_eq!(h_in_p % 2, 0, "inner height must be even physical px at scale={scale}");
                assert_eq!(
                    (h_out_p - h_in_p) / 2,
                    inset_p,
                    "top/bottom gap must equal left/right inset at scale={scale}"
                );
            }
        }
    }

    #[test]
    fn snap_ceil_and_snap_even_ceil_are_idempotent_at_175_dpi() {
        for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            let grid = PhysicalPixelGrid::new(scale);
            for k in 1..=160u32 {
                let p = grid.physical_px(k);
                assert_eq!(grid.snap_ceil(p), p, "snap_ceil drifted at scale={scale}, k={k}");
                if k % 2 == 0 {
                    assert_eq!(
                        grid.snap_even_ceil(p),
                        p,
                        "snap_even_ceil drifted at scale={scale}, k={k}"
                    );
                }
            }
        }
    }
}
