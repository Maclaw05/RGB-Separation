use glam::{DMat3, DVec3};

use super::to_bytes;
use crate::proj_core::Rgb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chromaticity {
    pub x: f64,
    pub y: f64,
}

impl Chromaticity {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn to_xyz(self) -> DVec3 {
        DVec3::new(self.x / self.y, 1.0, (1.0 - self.x - self.y) / self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorProfile {
    pub red: Chromaticity,
    pub green: Chromaticity,
    pub blue: Chromaticity,
    pub white: Chromaticity,
    pub gamma: f64,
}

impl ColorProfile {
    /// M (linear RGB -> XYZ) = P * diag(S), S = P^-1 * W: the columns of P are the primaries,
    /// scaled so that RGB white maps to the white point W.
    pub fn rgb_to_xyz(&self) -> Result<DMat3, String> {
        self.validate()?;
        let primaries =
            DMat3::from_cols(self.red.to_xyz(), self.green.to_xyz(), self.blue.to_xyz());
        if primaries.determinant().abs() < 1e-9 {
            return Err("The primaries are collinear and do not form an RGB space".into());
        }
        let scale = primaries.inverse() * self.white.to_xyz();
        Ok(primaries * DMat3::from_diagonal(scale))
    }

    fn validate(&self) -> Result<(), String> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if !positive(self.gamma) {
            return Err(format!("Gamma must be positive, but is {}", self.gamma));
        }
        let points = [
            ("red", self.red),
            ("green", self.green),
            ("blue", self.blue),
            ("white point", self.white),
        ];
        for (name, point) in points {
            if !positive(point.y) || !point.x.is_finite() {
                return Err(format!(
                    "Invalid {name} chromaticity ({}, {}): y must be positive",
                    point.x, point.y
                ));
            }
        }
        Ok(())
    }
}

pub struct LabConverter {
    to_xyz: DMat3,
    from_xyz: DMat3,
    white: DVec3,
    gamma: f64,
    linear: [f64; 256],
}

impl LabConverter {
    pub fn new(profile: &ColorProfile) -> Result<Self, String> {
        let to_xyz = profile.rgb_to_xyz()?;
        Ok(Self {
            to_xyz,
            from_xyz: to_xyz.inverse(),
            white: profile.white.to_xyz(),
            gamma: profile.gamma,
            linear: std::array::from_fn(|c| (c as f64 / 255.0).powf(profile.gamma)),
        })
    }

    pub fn rgb_to_xyz(&self, rgb: Rgb) -> DVec3 {
        self.to_xyz * DVec3::from_array(rgb.map(|c| self.linear[usize::from(c)]))
    }

    pub fn rgb_to_lab(&self, rgb: Rgb) -> DVec3 {
        xyz_to_lab(self.rgb_to_xyz(rgb), self.white)
    }

    pub fn lab_to_rgb(&self, lab: DVec3) -> Rgb {
        let linear = self.from_xyz * lab_to_xyz(lab, self.white);
        let rgb = linear.clamp(DVec3::ZERO, DVec3::ONE).powf(1.0 / self.gamma);
        to_bytes(rgb * 255.0)
    }
}

const EPSILON: f64 = 216.0 / 24389.0;
const KAPPA: f64 = 24389.0 / 27.0;

pub fn xyz_to_lab(xyz: DVec3, white: DVec3) -> DVec3 {
    let [fx, fy, fz] = (xyz / white).to_array().map(lab_f);
    DVec3::new(116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

fn lab_to_xyz(lab: DVec3, white: DVec3) -> DVec3 {
    let fy = (lab.x + 16.0) / 116.0;
    let f = DVec3::new(fy + lab.y / 500.0, fy, fy - lab.z / 200.0);
    white * DVec3::from_array(f.to_array().map(lab_f_inverse))
}

fn lab_f_inverse(f: f64) -> f64 {
    if f > 6.0 / 29.0 {
        f.powi(3)
    } else {
        (116.0 * f - 16.0) / KAPPA
    }
}

fn lab_f(t: f64) -> f64 {
    if t > EPSILON {
        t.cbrt()
    } else {
        (KAPPA * t + 16.0) / 116.0
    }
}
