use super::{Chromaticity, ColorProfile};

#[derive(Clone, Copy, Debug)]
pub struct Illuminant {
    pub name: &'static str,
    pub white: Chromaticity,
}

const A: Chromaticity = Chromaticity::new(0.44757, 0.40745);
const B: Chromaticity = Chromaticity::new(0.34842, 0.35161);
const C: Chromaticity = Chromaticity::new(0.31006, 0.31616);
const D50: Chromaticity = Chromaticity::new(0.34567, 0.35850);
const D55: Chromaticity = Chromaticity::new(0.33242, 0.34743);
const D65: Chromaticity = Chromaticity::new(0.31271, 0.32902);
const D75: Chromaticity = Chromaticity::new(0.29902, 0.31485);
const K9300: Chromaticity = Chromaticity::new(0.28480, 0.29320);
const E: Chromaticity = Chromaticity::new(1.0 / 3.0, 1.0 / 3.0);
const F2: Chromaticity = Chromaticity::new(0.37208, 0.37529);
const F7: Chromaticity = Chromaticity::new(0.31292, 0.32933);
const F11: Chromaticity = Chromaticity::new(0.38052, 0.37713);

pub const ILLUMINANTS: [Illuminant; 12] = [
    Illuminant {
        name: "A",
        white: A,
    },
    Illuminant {
        name: "B",
        white: B,
    },
    Illuminant {
        name: "C",
        white: C,
    },
    Illuminant {
        name: "D50",
        white: D50,
    },
    Illuminant {
        name: "D55",
        white: D55,
    },
    Illuminant {
        name: "D65",
        white: D65,
    },
    Illuminant {
        name: "D75",
        white: D75,
    },
    Illuminant {
        name: "9300K",
        white: K9300,
    },
    Illuminant {
        name: "E",
        white: E,
    },
    Illuminant {
        name: "F2",
        white: F2,
    },
    Illuminant {
        name: "F7",
        white: F7,
    },
    Illuminant {
        name: "F11",
        white: F11,
    },
];

const WHITE_TOLERANCE: f64 = 5e-6;

pub fn find_illuminant(white: Chromaticity) -> Option<&'static Illuminant> {
    ILLUMINANTS.iter().find(|illuminant| {
        (illuminant.white.x - white.x).abs() < WHITE_TOLERANCE
            && (illuminant.white.y - white.y).abs() < WHITE_TOLERANCE
    })
}

#[derive(Clone, Copy, Debug)]
pub struct NamedProfile {
    pub name: &'static str,
    pub profile: ColorProfile,
}

const fn profile(
    name: &'static str,
    [red, green, blue]: [(f64, f64); 3],
    white: Chromaticity,
    gamma: f64,
) -> NamedProfile {
    NamedProfile {
        name,
        profile: ColorProfile {
            red: Chromaticity::new(red.0, red.1),
            green: Chromaticity::new(green.0, green.1),
            blue: Chromaticity::new(blue.0, blue.1),
            white,
            gamma,
        },
    }
}

/// The first one (sRGB) is the default.
pub const PROFILES: [NamedProfile; 3] = [
    profile("sRGB", [(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)], D65, 2.2),
    profile(
        "Adobe RGB (1998)",
        [(0.64, 0.33), (0.21, 0.71), (0.15, 0.06)],
        D65,
        2.2,
    ),
    profile(
        "Wide Gamut RGB",
        [(0.735, 0.265), (0.115, 0.826), (0.157, 0.018)],
        D50,
        2.2,
    ),
];
