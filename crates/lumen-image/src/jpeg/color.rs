//! This module owns colour conversion under `lumen-jpeg-decode/1`: JFIF's YCbCr to RGB, in the
//! 16-bit fixed point `src/jpeg.rs` states (libjpeg's `jdcolor.c` arithmetic).

#[cfg(test)]
mod tests;

/// `round(x * 2^16)` for JFIF's coefficients 1.402, 0.34414, 0.71414 and 1.772.
const CR_TO_R: i32 = 91_881;
const CB_TO_G: i32 = 22_554;
const CR_TO_G: i32 = 46_802;
const CB_TO_B: i32 = 116_130;
/// One half at 16 fractional bits: the rounding constant before the floor shift.
const HALF: i32 = 1 << 15;

/// The RGB of one JFIF YCbCr sample, each channel clamped to 0..=255.
pub(crate) fn ycbcr_to_rgb(y: u8, cb: u8, cr: u8) -> [u8; 3] {
    // Every product is under 2^24, so nothing overflows an i32.
    let (luma, blue, red) = (i32::from(y), i32::from(cb) - 128, i32::from(cr) - 128);
    let r = luma + ((CR_TO_R * red + HALF) >> 16);
    let g = luma + ((-CB_TO_G * blue - CR_TO_G * red + HALF) >> 16);
    let b = luma + ((CB_TO_B * blue + HALF) >> 16);
    [r, g, b].map(|channel| u8::try_from(channel.clamp(0, 255)).unwrap_or(u8::MAX))
}
