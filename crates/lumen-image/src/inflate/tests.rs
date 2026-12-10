//! Size class: small. Unit tests of the pieces no stream isolates: the Adler-32 sums at their
//! overflow limit and the canonical Huffman code of RFC 1951's worked example.
//!
//! Oracles: published values (RFC 1951 section 3.2.2; the Adler-32 worked example), and Adler-32
//! straight from its definition in RFC 1950 section 8, reduced at every byte in 64 bits.

use super::adler32::adler32;
use super::bits::BitReader;
use super::error::Alphabet;
use super::huffman::Huffman;

/// Adler-32 from its definition: no deferred reduction, so nothing can overflow.
fn adler32_by_definition(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u64, 0_u64);
    for &byte in bytes {
        a = (a + u64::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    u32::try_from(b * 65_536 + a).unwrap()
}

/// Bits in reading order packed least significant first, as RFC 1951 section 3.1.1 packs them.
fn pack(bits: &[u8]) -> Vec<u8> {
    bits.chunks(8).map(|byte| byte.iter().enumerate().map(|(i, &bit)| bit << i).sum()).collect()
}

#[test]
fn adler32_of_no_bytes_is_one() {
    // RFC 1950 section 8: A starts at 1 and B at 0.
    assert_eq!(adler32(b""), 1);
}

#[test]
fn adler32_matches_the_published_worked_example() {
    // The worked example of the Adler-32 article: "Wikipedia" gives A = 920 = 0x398 and
    // B = 4582 = 0x11e6.
    assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
}

#[test]
fn adler32_of_abc_is_the_value_worked_by_hand() {
    // A = 1 + 97 + 98 + 99 = 295 = 0x127; B = 98 + 196 + 295 = 589 = 0x24d.
    assert_eq!(adler32(b"abc"), 0x024d_0127);
}

/// The largest state a reduction leaves is A = B = 65 520, and the most that 5 552 further bytes
/// can add is 5 552 bytes of 255: the case zlib's `NMAX` is sized for. The first 5 552 bytes
/// below leave exactly that state (their sum is 256 * 255 + 239 = 65 519, and the position of
/// the 239 was chosen so that B is 65 520 too); the test checks that before relying on it.
#[test]
fn adler32_does_not_overflow_from_the_largest_state_with_the_largest_run() {
    let mut bytes = vec![0_u8; 5_552];
    bytes[..256].fill(255);
    bytes[1_339] = 239;
    assert_eq!(adler32_by_definition(&bytes), 0xfff0_fff0, "the first run leaves 65 520 twice");
    bytes.extend_from_slice(&[255; 5_552]);

    // 0xc62e9b8a is also what CPython 3.9.6's zlib.adler32 gives for these bytes.
    assert_eq!(adler32_by_definition(&bytes), 0xc62e_9b8a);
    assert_eq!(adler32(&bytes), 0xc62e_9b8a);
}

/// The case above, one byte longer, which a run of 5 553 cannot survive: 5 553 bytes that leave
/// A = B = 65 520 (256 bytes of 255, a 1 at byte 261 and a 238 at byte 5 473, zeros elsewhere:
/// 256 * 255 + 239 = 65 519), then 5 553 bytes of 255. Summing 5 553 bytes before a
/// reduction would start the second run from that state, and B passes 2^32 at the last byte
/// (65 520 + 5 553 * 65 520 + 255 * 5 553 * 5 554 / 2 = 4 296 171 735), so the sums must be
/// reduced within every 5 552 bytes for the checksum to come out right.
///
/// This catches a run of exactly 5 553 only. A longer run reduces at other points and misses
/// this input's worst state: a review simulated every run from 5 554 to 8 213 bytes against the
/// tests here and all 2 660 passed, 6 000 among them, though 6 000 overflows on worst-case
/// input. So `adler32.rs` asserts `NMAX`'s inequality at compile time, and every run longer
/// than 5 552 fails to build.
///
/// Oracle: `CPython` 3.9.6's `zlib.adler32` (zlib 1.2.12) of the same bytes:
/// `d = bytearray(5553); d[:256] = b"\xff" * 256; d[261] = 1; d[5473] = 238;`
/// `hex(zlib.adler32(bytes(d) + b"\xff" * 5553))` gives `'0x62c69c89'`.
#[test]
fn adler32_does_not_overflow_from_the_largest_state_one_byte_past_the_run() {
    let mut bytes = vec![0_u8; 5_553];
    bytes[..256].fill(255);
    bytes[261] = 1;
    bytes[5_473] = 238;
    assert_eq!(
        adler32_by_definition(&bytes),
        0xfff0_fff0,
        "the first 5 553 bytes leave 65 520 twice"
    );
    bytes.extend_from_slice(&[255; 5_553]);

    assert_eq!(adler32(&bytes), 0x62c6_9c89);
}

#[test]
fn adler32_agrees_with_its_definition_at_every_length_around_the_run() {
    let bytes: Vec<u8> = (0..11_200_u32).map(|i| u8::try_from(i * 7 % 256).unwrap()).collect();
    for length in [1, 5_551, 5_552, 5_553, 11_103, 11_104, 11_105, 11_200] {
        let prefix = &bytes[..length];
        assert_eq!(adler32(prefix), adler32_by_definition(prefix), "length {length}");
    }
}

/// RFC 1951 section 3.2.2: the alphabet ABCDEFGH with code lengths (3, 3, 3, 3, 3, 2, 4, 4) has
/// the codes A 010, B 011, C 100, D 101, E 110, F 00, G 1110, H 1111.
#[test]
fn the_rfc_1951_example_lengths_give_the_rfc_1951_example_codes() {
    let code = Huffman::new(Alphabet::LiteralLength, &[3, 3, 3, 3, 3, 2, 4, 4]);
    let Ok(code) = code else { panic!("the example code is complete") };
    #[rustfmt::skip]
    let wire = pack(&[
        0, 1, 0,  0, 1, 1,  1, 0, 0,  1, 0, 1,  1, 1, 0,  0, 0,  1, 1, 1, 0,  1, 1, 1, 1,
    ]);
    let chunks = [wire.as_slice()];
    let mut input = BitReader::new(&chunks);

    let decoded: Vec<u16> = (0..8).map(|_| code.decode(&mut input).unwrap()).collect();

    assert_eq!(decoded, [0, 1, 2, 3, 4, 5, 6, 7], "A to H, in the order their codes were sent");
}
