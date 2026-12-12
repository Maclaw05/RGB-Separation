mod hsv;
mod lab;
mod profiles;
mod ycbcr;

use glam::DVec3;

use super::Rgb;

pub use hsv::rgb_to_hsv;
pub use lab::{Chromaticity, ColorProfile, LabConverter, xyz_to_lab};
pub use profiles::{ILLUMINANTS, Illuminant, NamedProfile, PROFILES, find_illuminant};
pub use ycbcr::{CHROMA_ZERO, luma, rgb_to_ycbcr, ycbcr_to_rgb};

pub fn to_byte(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

pub fn to_bytes(values: DVec3) -> [u8; 3] {
    values.to_array().map(to_byte)
}

pub fn to_vec(rgb: Rgb) -> DVec3 {
    DVec3::from_array(rgb.map(f64::from))
}
