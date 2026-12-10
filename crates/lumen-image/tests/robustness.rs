//! Size class: small. Damaged streams are refused with a typed error and never a panic: every
//! truncation of the corpus's short streams (and a sweep of the long ones), every other value of
//! each header byte, and every single-bit flip of the short streams.
//!
//! Oracles: RFC 1950. A proper prefix of a valid stream lacks at least its last trailer byte,
//! so it is truncated at its own length. A header is judged by section 2.2 alone: `FCHECK`, then
//! the method, the window field and `FDICT`. The header is outside the Adler-32, so a damaged
//! header that section 2.2 still accepts (a different `FLEVEL`) decodes to the original bytes.
//! A flipped trailer bit changes the stored check and nothing else. A panic fails the test
//! that reaches it.

#![allow(clippy::unwrap_used, reason = "test code fails loudly")]

mod corpus;

use corpus::{case, Case, CORPUS, SHORT};
use lumen_image::{inflate_zlib, InflateError, InflateErrorKind, OutputLimit};

const ROOM: OutputLimit = OutputLimit::new(1 << 20);

/// Asserts that the first `length` bytes of `case`'s stream are refused as truncated there.
fn truncated_at(case: &Case, length: usize) {
    let Err(refused) = inflate_zlib(&case.stream[..length], ROOM) else {
        panic!("{} cut to {length} decoded", case.name);
    };
    let found = (refused.kind(), refused.offset());
    assert_eq!(found, (&InflateErrorKind::Truncated, length), "{} cut to {length}", case.name);
}

#[test]
fn every_truncation_of_a_short_stream_is_refused_as_truncated_at_its_length() {
    let mut cuts = 0;
    for name in SHORT {
        let case = case(name);
        for length in 0..case.stream.len() {
            truncated_at(case, length);
            cuts += 1;
        }
    }
    // The six streams' lengths: 8 + 9 + 43 + 93 + 1 011 + 1 545.
    assert_eq!(cuts, 2_709);
}

#[test]
fn truncations_across_every_long_stream_are_refused_as_truncated_at_their_length() {
    for case in CORPUS.iter().filter(|case| !SHORT.contains(&case.name)) {
        let end = case.stream.len();
        // The first and last 40 lengths, and every 997th between (997 is prime, so the cuts
        // fall at every position within a byte-aligned structure sooner or later).
        let lengths = (0..40).chain((40..end - 40).step_by(997)).chain(end - 40..end);
        for length in lengths {
            truncated_at(case, length);
        }
    }
}

/// What RFC 1950 section 2.2 says of the header `cmf`, `flg`: the refusal, or `None` when the
/// header is valid. Written from the RFC's fields, in the order the decoder documents.
fn header_fault(cmf: u8, flg: u8) -> Option<InflateErrorKind> {
    if (u32::from(cmf) * 256 + u32::from(flg)) % 31 != 0 {
        Some(InflateErrorKind::HeaderCheck { cmf, flg })
    } else if cmf % 16 != 8 {
        Some(InflateErrorKind::CompressionMethod { method: cmf % 16 })
    } else if cmf / 16 > 7 {
        Some(InflateErrorKind::WindowSize { cinfo: cmf / 16 })
    } else if flg & 0x20 != 0 {
        Some(InflateErrorKind::PresetDictionary)
    } else {
        None
    }
}

/// How many of the 510 single-byte header corruptions of `case` fell to each outcome:
/// `[header check, method, preset dictionary, still valid]`. Asserts each one on the way.
fn header_corruptions(case: &Case) -> [usize; 4] {
    let mut outcomes = [0; 4];
    for position in 0..2 {
        for value in (0..=u8::MAX).filter(|&value| value != case.stream[position]) {
            let mut stream = case.stream.to_vec();
            stream[position] = value;
            let result = inflate_zlib(&stream, ROOM);
            let label = format!("{}: header byte {position} set to {value:#04x}", case.name);
            let outcome = if let Some(fault) = header_fault(stream[0], stream[1]) {
                let Err(refused) = result else { panic!("{label}: decoded, expected {fault}") };
                assert_eq!((refused.kind(), refused.offset()), (&fault, 1), "{label}");
                match fault {
                    InflateErrorKind::HeaderCheck { .. } => 0,
                    InflateErrorKind::CompressionMethod { .. } => 1,
                    _ => 2,
                }
            } else {
                let decoded = result.unwrap_or_else(|error| panic!("{label}: valid, but {error}"));
                assert!(decoded == case.raw, "{label}: a valid header, other bytes");
                3
            };
            outcomes[outcome] += 1;
        }
    }
    outcomes
}

/// Each header is `78 xx` with a window of 32 768 bytes, so a corruption that leaves the header
/// valid changes only `FLEVEL`. A changed byte keeps the pair a multiple of 31 only if it moves
/// by a multiple of 31 (256 = 8 mod 31), so the bytes that do are those congruent to it mod 31:
/// 9 values for a residue below 8, 8 for any other.
///
/// - `CMF` is `0x78` = 120, residue 27: 27, 58, 89, 151, 182, 213 and 244 are the 7 others.
///   Each names method 11, 10, 9, 7, 6, 5 or 4: none is 8.
/// - Every `FLG` here (`01`, `5e`, `9c`, `da`) has residue 1 (`0x7801` = 31 * 991), so the
///   valid ones are the 9 bytes 01, 20, 3f, 5e, 7d, 9c, bb, da and f9: 8 others for each
///   stream. Of those, 20, 3f, 7d, bb and f9 set `FDICT`; the other 3 are the levels' bytes.
///
/// So 255 - 7 + 255 - 8 = 495 corruptions fail the check, 7 name another method, 5 ask for a
/// dictionary and 3 decode.
#[test]
fn every_single_byte_corruption_of_a_header_is_refused_or_changes_only_the_level() {
    for name in SHORT {
        let case = case(name);
        assert_eq!(case.stream[0], 0x78, "{name}: the corpus headers this test's counts assume");
        let outcomes = header_corruptions(case);
        assert_eq!(outcomes, [495, 7, 5, 3], "{name}");
    }
}

/// Decodes `stream` under a limit of `limit` bytes and checks the one thing true of any input:
/// the decoder returns, and what it returns is within the limit.
fn returns_within(stream: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    let result = inflate_zlib(stream, OutputLimit::new(limit));
    if let Ok(decoded) = &result {
        assert!(decoded.len() <= limit && decoded.capacity() <= limit);
    }
    result
}

#[test]
fn every_single_bit_flip_of_a_short_stream_is_refused_or_decodes_within_the_limit() {
    let (mut flips, mut refused) = (0_usize, 0_usize);
    for name in SHORT {
        let case = case(name);
        for bit in 0..case.stream.len() * 8 {
            let mut stream = case.stream.to_vec();
            stream[bit / 8] ^= 1 << (bit % 8);
            refused += usize::from(returns_within(&stream, case.raw.len() + 300).is_err());
            flips += 1;
        }
    }
    // 2 709 bytes of streams. Most flips are refused (the Adler-32 catches a changed byte), but
    // not all: a flip of `FLEVEL` or of a stored block's padding decodes to the original.
    assert_eq!(flips, 21_672);
    assert!(refused * 10 >= flips * 9, "{refused} of {flips} flips were refused");
}

#[test]
fn every_single_bit_flip_of_a_trailer_is_an_adler32_mismatch_at_the_last_byte() {
    for case in &CORPUS {
        let end = case.stream.len();
        let stored = u32::from_be_bytes(case.stream[end - 4..].try_into().unwrap());
        for bit in 0..32 {
            let mut stream = case.stream.to_vec();
            stream[end - 4 + bit / 8] ^= 0x80 >> (bit % 8);
            let Err(refused) = inflate_zlib(&stream, ROOM) else {
                panic!("{}: trailer bit {bit} flipped, decoded", case.name);
            };
            let kind = InflateErrorKind::Adler32Mismatch {
                stored: stored ^ (0x8000_0000 >> bit),
                computed: stored,
            };
            assert_eq!((refused.kind(), refused.offset()), (&kind, end - 1), "{}", case.name);
        }
    }
}
