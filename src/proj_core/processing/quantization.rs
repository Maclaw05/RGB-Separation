use crate::proj_core::Bitmap;
use crate::proj_core::color::{rgb_to_ycbcr, to_bytes, to_vec, ycbcr_to_rgb};

pub const MAX_REMOVED_BITS: u8 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitDepthReduction {
    pub luma_bits: u8,
    pub chroma_bits: u8,
}

impl BitDepthReduction {
    pub fn bits_per_pixel(&self) -> u32 {
        24 - u32::from(self.luma_bits) - 2 * u32::from(self.chroma_bits)
    }

    pub fn apply(&self, image: &Bitmap) -> Bitmap {
        image.map(|rgb| {
            let [y, cb, cr] = to_bytes(rgb_to_ycbcr(rgb));
            let quantized = [
                quantize(y, self.luma_bits),
                quantize(cb, self.chroma_bits),
                quantize(cr, self.chroma_bits),
            ];
            ycbcr_to_rgb(to_vec(quantized))
        })
    }
}

/// Rounds instead of truncating, so the image is not darkened and greys (128) stay grey.
pub fn quantize(value: u8, removed_bits: u8) -> u8 {
    assert!(
        removed_bits <= MAX_REMOVED_BITS,
        "at most {MAX_REMOVED_BITS} bits can be removed"
    );
    if removed_bits == 0 {
        return value;
    }
    let half_step = 1_u16 << (removed_bits - 1);
    let max_code = 255_u16 >> removed_bits;
    let code = ((u16::from(value) + half_step) >> removed_bits).min(max_code);
    (code << removed_bits) as u8
}
