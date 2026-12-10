//! This module owns the inverse DCT of `lumen-jpeg-decode/1`: one 8 by 8 block of dequantized
//! coefficients to 64 samples, by the integer rule `src/jpeg.rs` states.
//!
//! The transform is the Loeffler-Ligtenberg-Moschytz factorisation with 13-bit constants that
//! libjpeg's `jidctint.c` ("islow") uses: the same kernel runs down each column, then along each
//! row. The column pass keeps two extra bits (`PASS1_BITS`) and rounds by `2^10 >> 11`; the row
//! pass removes the constants' 13 bits, those two, and the 3 bits of the transform's 1/8 scale,
//! rounding by `2^17 >> 18`. libjpeg's shortcut for a column or row of zero AC terms gives the
//! same value as the full kernel (the rounding constant vanishes below the shift), so it is
//! left out.
//!
//! Every intermediate is an `i64`. From inputs of at most `2^31` in magnitude, every product in
//! the kernel is under `2^48` and every output under `2^51`; after the first pass's shift the
//! row inputs are under `2^40`, and the second kernel's outputs under `2^60`. No input
//! overflows.

#[cfg(test)]
mod exact;
#[cfg(test)]
mod tests;

/// Fractional bits of the constants.
const CONST_BITS: u32 = 13;
/// Extra bits the column pass keeps for the row pass.
const PASS1_BITS: u32 = 2;

/// `round(x * 2^13)` for the multipliers of the factorisation (libjpeg's `FIX_` names).
const FIX_0_298631336: i64 = 2_446;
const FIX_0_390180644: i64 = 3_196;
const FIX_0_541196100: i64 = 4_433;
const FIX_0_765366865: i64 = 6_270;
const FIX_0_899976223: i64 = 7_373;
const FIX_1_175875602: i64 = 9_633;
const FIX_1_501321110: i64 = 12_299;
const FIX_1_847759065: i64 = 15_137;
const FIX_1_961570560: i64 = 16_069;
const FIX_2_053119869: i64 = 16_819;
const FIX_2_562915447: i64 = 20_995;
const FIX_3_072711026: i64 = 25_172;

/// The inverse DCT of one block, before the level shift: `coefficients` in natural order (row
/// `v`, column `u`, at `8 * v + u`), the samples in the same order (row `y`, column `x`), each
/// clamped to -256..=255, the range IEEE 1180 measures.
///
/// Every `i32` input is accepted: no intermediate can overflow (see the module documentation).
pub(crate) fn inverse_dct(coefficients: &[i32; 64]) -> [i16; 64] {
    let mut columns = [0_i64; 64];
    for u in 0..8 {
        let input = std::array::from_fn(|v| i64::from(coefficients[8 * v + u]));
        for (y, value) in kernel(input).into_iter().enumerate() {
            columns[8 * y + u] = descale(value, CONST_BITS - PASS1_BITS);
        }
    }
    let mut samples = [0_i16; 64];
    for y in 0..8 {
        let input = std::array::from_fn(|u| columns[8 * y + u]);
        for (x, value) in kernel(input).into_iter().enumerate() {
            samples[8 * y + x] = clamp_to_i16(descale(value, CONST_BITS + PASS1_BITS + 3), 256);
        }
    }
    samples
}

/// The samples of one block: the inverse DCT plus 128, clamped to 0..=255.
pub(crate) fn block_samples(coefficients: &[i32; 64]) -> [u8; 64] {
    inverse_dct(coefficients).map(|sample| {
        // -256..=255 plus 128 lies in -128..=383; the clamp leaves 0..=255.
        u8::try_from((i32::from(sample) + 128).clamp(0, 255)).unwrap_or(u8::MAX)
    })
}

/// `value / 2^bits`, rounded half up.
fn descale(value: i64, bits: u32) -> i64 {
    (value + (1 << (bits - 1))) >> bits
}

/// `value` clamped to `-limit..limit`.
fn clamp_to_i16(value: i64, limit: i16) -> i16 {
    let clamped = value.clamp(-i64::from(limit), i64::from(limit) - 1);
    i16::try_from(clamped).unwrap_or(limit)
}

/// One 1-D pass of the factorisation, before descaling: eight inputs (the coefficients of one
/// column or row) to eight outputs scaled by `2^13` (libjpeg's even part, then odd part).
fn kernel(input: [i64; 8]) -> [i64; 8] {
    let [s0, s1, s2, s3, s4, s5, s6, s7] = input;

    // Even part: the rotation of terms 2 and 6, then the butterflies with terms 0 and 4.
    let z1 = (s2 + s6) * FIX_0_541196100;
    let even2 = z1 - s6 * FIX_1_847759065;
    let even3 = z1 + s2 * FIX_0_765366865;
    let even0 = (s0 + s4) << CONST_BITS;
    let even1 = (s0 - s4) << CONST_BITS;
    let (t10, t13) = (even0 + even3, even0 - even3);
    let (t11, t12) = (even1 + even2, even1 - even2);

    // Odd part: terms 7, 5, 3 and 1, as libjpeg names them tmp0 to tmp3.
    let (z1, z2, z3, z4) = (s7 + s1, s5 + s3, s7 + s3, s5 + s1);
    let z5 = (z3 + z4) * FIX_1_175875602;
    let z1 = -z1 * FIX_0_899976223;
    let z2 = -z2 * FIX_2_562915447;
    let z3 = -z3 * FIX_1_961570560 + z5;
    let z4 = -z4 * FIX_0_390180644 + z5;
    let odd0 = s7 * FIX_0_298631336 + z1 + z3;
    let odd1 = s5 * FIX_2_053119869 + z2 + z4;
    let odd2 = s3 * FIX_3_072711026 + z2 + z3;
    let odd3 = s1 * FIX_1_501321110 + z1 + z4;

    [t10 + odd3, t11 + odd2, t12 + odd1, t13 + odd0, t13 - odd0, t12 - odd1, t11 - odd2, t10 - odd3]
}
