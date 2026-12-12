use crate::proj_core::Bitmap;

pub fn mean_squared_error(original: &Bitmap, processed: &Bitmap) -> f64 {
    assert_eq!(
        original.size(),
        processed.size(),
        "images must have the same size"
    );
    let sum: u64 = original
        .as_bytes()
        .iter()
        .zip(processed.as_bytes())
        .map(|(&a, &b)| u64::from(a.abs_diff(b)).pow(2))
        .sum();
    sum as f64 / original.as_bytes().len() as f64
}

pub fn psnr(original: &Bitmap, processed: &Bitmap) -> Option<f64> {
    let mse = mean_squared_error(original, processed);
    (mse > 0.0).then(|| 10.0 * (255.0_f64.powi(2) / mse).log10())
}
