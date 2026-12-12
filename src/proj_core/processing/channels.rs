use glam::DVec3;

use crate::proj_core::color::{
    ColorProfile, LabConverter, rgb_to_hsv, rgb_to_ycbcr, to_bytes, to_vec,
};
use crate::proj_core::{Bitmap, Rgb};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorSpace {
    #[default]
    YCbCr,
    Hsv,
    Lab,
}

impl ColorSpace {
    pub const ALL: [Self; 3] = [Self::YCbCr, Self::Hsv, Self::Lab];

    pub fn name(self) -> &'static str {
        match self {
            Self::YCbCr => "YCbCr",
            Self::Hsv => "HSV",
            Self::Lab => "Lab",
        }
    }

    pub fn channel_names(self) -> [&'static str; 3] {
        match self {
            Self::YCbCr => ["Y", "Cb", "Cr"],
            Self::Hsv => ["H", "S", "V"],
            Self::Lab => ["L", "a", "b"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelScale {
    pub min: f64,
    pub max: f64,
    pub low: Rgb,
    pub high: Rgb,
}

impl ChannelScale {
    pub fn color(&self, value: f64) -> Rgb {
        let t = ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0);
        to_bytes(to_vec(self.low).lerp(to_vec(self.high), t))
    }
}

type ColorPair = (Rgb, Rgb);

const BLACK_TO_WHITE: ColorPair = ([0, 0, 0], [255, 255, 255]);
const CB_COLORS: ColorPair = ([127, 255, 0], [127, 0, 255]);
const CR_COLORS: ColorPair = ([0, 255, 127], [255, 0, 127]);
const A_COLORS: ColorPair = ([0, 255, 127], [255, 0, 127]);
const B_COLORS: ColorPair = ([0, 127, 255], [255, 127, 0]);

const AB_LIMIT: f64 = 127.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelSeparation {
    pub space: ColorSpace,
    pub profile: ColorProfile,
    pub colored: bool,
}

impl ChannelSeparation {
    pub fn scales(&self) -> [ChannelScale; 3] {
        let chroma = |colors| if self.colored { colors } else { BLACK_TO_WHITE };
        let scale = |min, max, (low, high): ColorPair| ChannelScale {
            min,
            max,
            low,
            high,
        };
        match self.space {
            ColorSpace::YCbCr => [
                scale(0.0, 255.0, BLACK_TO_WHITE),
                scale(0.0, 255.0, chroma(CB_COLORS)),
                scale(0.0, 255.0, chroma(CR_COLORS)),
            ],
            ColorSpace::Hsv => [
                scale(0.0, 360.0, BLACK_TO_WHITE),
                scale(0.0, 1.0, BLACK_TO_WHITE),
                scale(0.0, 1.0, BLACK_TO_WHITE),
            ],
            ColorSpace::Lab => [
                scale(0.0, 100.0, BLACK_TO_WHITE),
                scale(-AB_LIMIT, AB_LIMIT, chroma(A_COLORS)),
                scale(-AB_LIMIT, AB_LIMIT, chroma(B_COLORS)),
            ],
        }
    }

    pub fn apply(&self, image: &Bitmap) -> Result<[Bitmap; 3], String> {
        let [first, second, third] = self.scales();
        let paint = |values: DVec3| {
            [
                first.color(values.x),
                second.color(values.y),
                third.color(values.z),
            ]
        };
        Ok(match self.space {
            ColorSpace::YCbCr => image.split(|rgb| paint(rgb_to_ycbcr(rgb))),
            ColorSpace::Hsv => image.split(|rgb| paint(rgb_to_hsv(rgb))),
            ColorSpace::Lab => {
                let converter = LabConverter::new(&self.profile)?;
                image.split(|rgb| paint(converter.rgb_to_lab(rgb)))
            }
        })
    }
}
