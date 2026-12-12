//! "Modify": grey squares - top left with standard weights, bottom right with 1/3 weights;
//! at the bottom, strips of 64 colors from an RGB diagonal, interpolated in RGB and (below) Lab.

use crate::proj_core::color::{LabConverter, PROFILES, luma, to_byte, to_bytes, to_vec};
use crate::proj_core::{Bitmap, Rgb};

const STRIP_COLORS: usize = 64;

const DIAGONAL_START: Rgb = [255, 0, 0];
const DIAGONAL_END: Rgb = [0, 255, 255];

pub fn modify(image: &Bitmap) -> Bitmap {
    let (width, height) = (image.width(), image.height());

    let strip_height = (height / 16).max(1);
    let lab_strip_top = height.saturating_sub(strip_height);
    let rgb_strip_top = lab_strip_top.saturating_sub(strip_height);

    let side = width.min(rgb_strip_top) / 2;
    let margin = side / 6;
    let top_left = (margin, margin);
    let bottom_right = (width - margin - side, rgb_strip_top - margin - side);
    let in_square = |(left, top): (usize, usize), x: usize, y: usize| {
        (left..left + side).contains(&x) && (top..top + side).contains(&y)
    };

    let rgb_strip = diagonal_strip();
    let lab_strip = lab_strip(rgb_strip[0], rgb_strip[STRIP_COLORS - 1]);

    let pixels = image
        .pixels()
        .iter()
        .enumerate()
        .map(|(i, &rgb)| {
            let (x, y) = (i % width, i / width);
            let color = x * STRIP_COLORS / width;
            if y >= lab_strip_top {
                lab_strip[color]
            } else if y >= rgb_strip_top {
                rgb_strip[color]
            } else if in_square(top_left, x, y) {
                [to_byte(luma(rgb)); 3]
            } else if in_square(bottom_right, x, y) {
                [to_byte(to_vec(rgb).element_sum() / 3.0); 3]
            } else {
                rgb
            }
        })
        .collect();
    Bitmap::from_pixels(width, height, pixels).expect("same size as the input image")
}

fn diagonal_strip() -> [Rgb; STRIP_COLORS] {
    let (start, end) = (to_vec(DIAGONAL_START), to_vec(DIAGONAL_END));
    std::array::from_fn(|i| to_bytes(start.lerp(end, position(i))))
}

fn lab_strip(first: Rgb, last: Rgb) -> [Rgb; STRIP_COLORS] {
    let lab = LabConverter::new(&PROFILES[0].profile).expect("the sRGB profile is valid");
    let (start, end) = (lab.rgb_to_lab(first), lab.rgb_to_lab(last));
    std::array::from_fn(|i| lab.lab_to_rgb(start.lerp(end, position(i))))
}

fn position(i: usize) -> f64 {
    i as f64 / (STRIP_COLORS - 1) as f64
}
