//! This module owns colour conversion under `lumen-jpeg-decode/1`: JFIF's YCbCr to RGB, in the
//! 16-bit fixed point `src/jpeg.rs` states.

#[cfg(test)]
mod tests;

/// The RGB of one JFIF YCbCr sample, each channel clamped to 0..=255.
pub(crate) fn ycbcr_to_rgb(y: u8, cb: u8, cr: u8) -> [u8; 3] {
    let _ = (y, cb, cr);
    [0; 3]
}
