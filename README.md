# RGB-Separation

An image tool that splits RGB images into YCbCr, HSV or Lab channels, written in Rust with `egui`.

<p align="center">
  <img src="docs/app.png" alt="An image, its version with reduced bit depth and its Y, Cb and Cr channels">
</p>

## Features

- Loading PNG and JPEG images and saving the results
- Channel separation into YCbCr, HSV and CIE Lab, with chroma channels shown in color or greyscale
- Lab color profiles (sRGB, Adobe RGB, Wide Gamut RGB) or a custom one with editable primaries, white point and gamma
- Bit depth reduction in YCbCr, separately for luma and chroma, with PSNR relative to the input image
- Greyscale conversion
- A "Modify" option that adds grey squares with standard and equal weights, and color strips interpolated in RGB and Lab
- Multithreaded per-pixel processing on the CPU

## Running

Requires [Rust](https://rustup.rs) 1.96 or newer.

```bash
cargo run --release
```

## Data

`data/images` contains sample images. `spheres.png` is loaded at startup; other files can be opened from the settings panel.
