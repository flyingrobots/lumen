//! This module owns baseline JPEG decoding under the identity [`JPEG_DECODE_ID`]
//! (flyingrobots/lumen#197). So far it holds the arithmetic the identity names; the marker
//! parser and the entropy decoder that feed it follow in their own changes.
//!
//! The JPEG standard (ITU-T T.81) fixes the coefficients a file holds but not the pixels: it
//! leaves the inverse DCT's precision and the chroma upsampling to the decoder. Decoded pixels
//! are what the image hash names, so `lumen-jpeg-decode/1` fixes three rules, all in integers:
//!
//! - **The inverse DCT** (`jpeg/idct.rs`): the Loeffler-Ligtenberg-Moschytz factorisation with
//!   13-bit constants, the arithmetic libjpeg calls "islow". Columns first, each output rounded
//!   with `(w + 2^10) >> 11`; then rows, rounded with `(w + 2^17) >> 18`; every intermediate in
//!   64 bits, so no input overflows. A sample is the result plus 128, clamped to 0..=255. The
//!   transform meets the accuracy bounds of IEEE 1180-1990.
//! - **Chroma upsampling** (`jpeg/upsample.rs`): the triangle filter. 4:4:4 is copied. 4:2:2
//!   doubles each row: a chroma sample `a` with left neighbour `l` and right neighbour `r`
//!   becomes `(3a + l + 1) >> 2` and `(3a + r + 2) >> 2`. 4:2:0 also doubles the rows: each
//!   column first becomes `v = 3 * near + far`, with `far` the row above for the upper output row
//!   and the row below for the lower, then `(3v + v_l + 8) >> 4` and `(3v + v_r + 7) >> 4`. A
//!   missing neighbour at a plane's edge is the edge sample itself.
//! - **Colour** (`jpeg/color.rs`): JFIF's YCbCr to RGB in 16-bit fixed point, with the constants
//!   91881 (1.402), 22554 (0.34414), 46802 (0.71414) and 116130 (1.772), rounded by adding
//!   2^15 and shifting right (floor), then clamped to 0..=255.
//!
//! These are the rules libjpeg-turbo documents for its default decode (`JDCT_ISLOW`, fancy
//! upsampling); changing any of them makes a new identity.

// Until the decoder that calls them lands, the rules are reached only by their tests.
#[cfg_attr(not(test), expect(dead_code, reason = "called by the baseline decoder (#197)"))]
mod color;
#[cfg_attr(not(test), expect(dead_code, reason = "called by the baseline decoder (#197)"))]
mod idct;
#[cfg_attr(not(test), expect(dead_code, reason = "called by the baseline decoder (#197)"))]
mod upsample;

/// The identity of the decoding rules: the integer inverse DCT, the chroma upsampling rule and
/// the integer colour conversion, as the module documentation of `src/jpeg.rs` states them.
/// Changing any of them makes a new identity.
pub const JPEG_DECODE_ID: &str = "lumen-jpeg-decode/1";
