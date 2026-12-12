use crate::proj_core::Bitmap;
use crate::proj_core::color::{luma, to_byte};

pub fn to_greyscale(image: &Bitmap) -> Bitmap {
    image.map(|rgb| [to_byte(luma(rgb)); 3])
}
