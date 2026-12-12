//! JPEG YCbCr (BT.601, full range): components in 0-255, greys have Cb = Cr = 128.

use glam::DVec3;

use super::{to_bytes, to_vec};
use crate::proj_core::Rgb;

const KR: f64 = 0.299;
const KG: f64 = 0.587;
const KB: f64 = 0.114;

pub const CHROMA_ZERO: f64 = 128.0;

pub fn luma(rgb: Rgb) -> f64 {
    DVec3::new(KR, KG, KB).dot(to_vec(rgb))
}

pub fn rgb_to_ycbcr(rgb: Rgb) -> DVec3 {
    let [r, _, b] = rgb.map(f64::from);
    let y = luma(rgb);
    let cb = CHROMA_ZERO + (b - y) / (2.0 * (1.0 - KB));
    let cr = CHROMA_ZERO + (r - y) / (2.0 * (1.0 - KR));
    DVec3::new(y, cb, cr)
}

pub fn ycbcr_to_rgb(ycbcr: DVec3) -> Rgb {
    let (y, cb, cr) = (ycbcr.x, ycbcr.y - CHROMA_ZERO, ycbcr.z - CHROMA_ZERO);
    let r = y + 2.0 * (1.0 - KR) * cr;
    let b = y + 2.0 * (1.0 - KB) * cb;
    let g = (y - KR * r - KB * b) / KG;
    to_bytes(DVec3::new(r, g, b))
}
