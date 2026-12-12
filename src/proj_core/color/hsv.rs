use glam::DVec3;

use crate::proj_core::Rgb;

/// RGB -> (H, S, V): H in degrees in [0, 360), S and V in [0, 1].
pub fn rgb_to_hsv(rgb: Rgb) -> DVec3 {
    let [r, g, b] = rgb.map(|c| f64::from(c) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let sector = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    DVec3::new(60.0 * sector, saturation, max)
}
