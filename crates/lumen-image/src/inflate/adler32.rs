//! This module owns the Adler-32 checksum of RFC 1950 section 8.

/// The largest prime below 2^16.
const MODULUS: u32 = 65_521;

/// The most bytes summed before reducing: the largest `n` with
/// `255 n (n + 1) / 2 + (n + 1) (MODULUS - 1) < 2^32`, so neither sum can overflow (zlib's
/// `NMAX`). The assertion below checks it at compile time.
const RUN: usize = 5_552;

// `RUN` holds `NMAX`'s defining inequality, worked in 64 bits: from the largest state a
// reduction leaves (both sums 65 520), `RUN` bytes of 255 bring B to at most
// 255 n (n + 1) / 2 + (n + 1) (MODULUS - 1) for n = `RUN`. Any longer run can overflow on such
// input, so it fails to compile here; a test cannot see every one (a run of 6 000 passes the
// tests' inputs but not this).
const _: () = {
    let n = RUN as u64;
    let worst_high = 255 * n * (n + 1) / 2 + (n + 1) * (MODULUS as u64 - 1);
    assert!(worst_high <= u32::MAX as u64, "RUN is longer than NMAX: the sums can overflow");
};

/// The Adler-32 of `bytes`: the high half is the sum of the running sums, the low half one
/// plus the sum of the bytes, both modulo 65 521.
pub(super) fn adler32(bytes: &[u8]) -> u32 {
    let (mut low, mut high) = (1_u32, 0_u32);
    for run in bytes.chunks(RUN) {
        for &byte in run {
            low += u32::from(byte);
            high += low;
        }
        low %= MODULUS;
        high %= MODULUS;
    }
    high << 16 | low
}
