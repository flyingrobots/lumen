//! This module owns the inverse DCT of `lumen-jpeg-decode/1`: one 8 by 8 block of dequantized
//! coefficients to 64 samples, by the integer rule `src/jpeg.rs` states.

#[cfg(test)]
mod exact;
#[cfg(test)]
mod tests;

/// The inverse DCT of one block, before the level shift: `coefficients` in natural order (row
/// `v`, column `u`, at `8 * v + u`), the samples in the same order (row `y`, column `x`), each
/// clamped to -256..=255, the range IEEE 1180 measures.
///
/// Every `i32` input is accepted: no intermediate can overflow (see `kernel`).
pub(crate) fn inverse_dct(coefficients: &[i32; 64]) -> [i16; 64] {
    let _ = coefficients;
    [0; 64]
}

/// The samples of one block: the inverse DCT plus 128, clamped to 0..=255.
pub(crate) fn block_samples(coefficients: &[i32; 64]) -> [u8; 64] {
    let _ = coefficients;
    [0; 64]
}
