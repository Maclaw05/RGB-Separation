use std::path::Path;

use image::{ExtendedColorType, ImageBuffer};

use super::parallel;

pub type Rgb = [u8; 3];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    width: usize,
    height: usize,
    pixels: Vec<Rgb>,
}

impl Bitmap {
    pub fn from_pixels(width: usize, height: usize, pixels: Vec<Rgb>) -> Result<Self, String> {
        if width == 0 || height == 0 || pixels.len() != width * height {
            return Err(format!(
                "Invalid image: {width}x{height}, pixels: {}",
                pixels.len()
            ));
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let image = image::open(path)
            .map_err(|err| format!("Cannot load image {}: {err}", path.display()))?
            .to_rgb8();
        let (width, height) = (image.width() as usize, image.height() as usize);
        Self::from_pixels(width, height, image.pixels().map(|pixel| pixel.0).collect())
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let [width, height] = self.size_u32();
        image::save_buffer(
            path,
            self.as_bytes(),
            width,
            height,
            ExtendedColorType::Rgb8,
        )
        .map_err(|err| format!("Cannot save {}: {err}", path.display()))
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn size(&self) -> [usize; 2] {
        [self.width, self.height]
    }

    pub fn pixels(&self) -> &[Rgb] {
        &self.pixels
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }

    pub fn map(&self, f: impl Fn(Rgb) -> Rgb + Sync) -> Self {
        self.with_pixels(parallel::map(&self.pixels, |&pixel| f(pixel)))
    }

    pub fn split<const N: usize>(&self, f: impl Fn(Rgb) -> [Rgb; N] + Sync) -> [Self; N] {
        let parts = parallel::map(&self.pixels, |&pixel| f(pixel));
        std::array::from_fn(|k| self.with_pixels(parts.iter().map(|part| part[k]).collect()))
    }

    pub fn thumbnail(&self, max_width: usize, max_height: usize) -> Self {
        let scale = (max_width as f64 / self.width as f64)
            .min(max_height as f64 / self.height as f64)
            .min(1.0);
        let shrink = |side: usize| ((side as f64 * scale).round() as u32).max(1);
        let (width, height) = (shrink(self.width), shrink(self.height));
        if [width, height] == self.size_u32() {
            return self.clone();
        }

        let [source_width, source_height] = self.size_u32();
        let source = ImageBuffer::<image::Rgb<u8>, &[u8]>::from_raw(
            source_width,
            source_height,
            self.as_bytes(),
        )
        .expect("the byte count matches the image dimensions");
        let small = image::imageops::thumbnail(&source, width, height);
        Self {
            width: width as usize,
            height: height as usize,
            pixels: small.pixels().map(|pixel| pixel.0).collect(),
        }
    }

    fn with_pixels(&self, pixels: Vec<Rgb>) -> Self {
        assert_eq!(pixels.len(), self.pixels.len());
        Self {
            width: self.width,
            height: self.height,
            pixels,
        }
    }

    fn size_u32(&self) -> [u32; 2] {
        [self.width, self.height]
            .map(|side| u32::try_from(side).expect("image dimensions fit in u32"))
    }
}
