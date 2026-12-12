mod channels;
mod greyscale;
mod metrics;
mod modification;
mod quantization;

pub use channels::{ChannelScale, ChannelSeparation, ColorSpace};
pub use greyscale::to_greyscale;
pub use metrics::{mean_squared_error, psnr};
pub use modification::modify;
pub use quantization::{BitDepthReduction, MAX_REMOVED_BITS, quantize};
