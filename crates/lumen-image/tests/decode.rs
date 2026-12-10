//! Size class: small. Every stream of the committed corpus (`corpus/README.md`) decodes to the
//! bytes its encoder was given: whole, split into chunks at any boundary, and under an output
//! limit that is exactly enough, with one byte less refused. One stream from the same encoder,
//! with its header rewritten to declare a smaller window than it uses, is refused although zlib
//! decodes it.
//!
//! Oracle: an independent encoder. The corpus's `.raw` files are the inputs that `CPython`'s
//! zlib (or, for two shapes zlib cannot make, a bit writer checked against `zlib.decompress`)
//! compressed into the `.zlib` files; the decoder under test made none of them.

#![allow(clippy::unwrap_used, reason = "test code fails loudly")]

mod corpus;

use corpus::{case, Case, CORPUS, SHORT};
use lumen_image::{inflate_zlib, inflate_zlib_chunks, InflateErrorKind, OutputLimit};

/// A limit of exactly the case's decoded length.
fn exact(case: &Case) -> OutputLimit {
    OutputLimit::new(case.raw.len())
}

#[test]
fn every_corpus_stream_decodes_to_its_encoders_input() {
    for case in &CORPUS {
        let decoded = inflate_zlib(case.stream, exact(case))
            .unwrap_or_else(|error| panic!("{}: {error}", case.name));
        assert!(decoded == case.raw, "{}: decoded {} bytes differ", case.name, decoded.len());
    }
}

#[test]
fn every_corpus_stream_decodes_the_same_in_chunks_of_any_fixed_size() {
    for case in &CORPUS {
        for size in [1, 2, 3, 7, 1_000] {
            let chunks: Vec<&[u8]> = case.stream.chunks(size).collect();
            let decoded = inflate_zlib_chunks(&chunks, exact(case))
                .unwrap_or_else(|error| panic!("{} in chunks of {size}: {error}", case.name));
            assert!(decoded == case.raw, "{} in chunks of {size} differs", case.name);
        }
    }
}

#[test]
fn a_short_stream_decodes_the_same_split_at_every_byte_with_empty_chunks_between() {
    for name in SHORT {
        let case = case(name);
        for at in 0..=case.stream.len() {
            let (head, tail) = case.stream.split_at(at);
            let decoded = inflate_zlib_chunks(&[&[], head, &[], tail, &[]], exact(case))
                .unwrap_or_else(|error| panic!("{name} split at byte {at}: {error}"));
            assert!(decoded == case.raw, "{name} split at byte {at} differs");
        }
    }
}

#[test]
fn a_stream_in_no_chunks_is_truncated_at_byte_zero() {
    let refused = inflate_zlib_chunks(&[], OutputLimit::new(0)).unwrap_err();
    assert_eq!((refused.kind(), refused.offset()), (&InflateErrorKind::Truncated, 0));
}

#[test]
fn every_corpus_stream_is_refused_under_a_limit_one_byte_short() {
    let mut refused = 0;
    for case in CORPUS.iter().filter(|case| !case.raw.is_empty()) {
        let limit = case.raw.len() - 1;
        let Err(error) = inflate_zlib(case.stream, OutputLimit::new(limit)) else {
            panic!("{}: decoded under a limit of {limit}", case.name);
        };
        assert_eq!(error.kind(), &InflateErrorKind::OutputLimit { limit }, "{}", case.name);
        refused += 1;
    }
    assert_eq!(refused, 21, "every case but `empty`");
}

#[test]
fn a_decoded_corpus_stream_holds_no_capacity_beyond_its_limit() {
    for case in &CORPUS {
        // Exactly enough, one byte more, and room to double past the decoded length.
        for spare in [0, 1, 5_000] {
            let limit = case.raw.len() + spare;
            let decoded = inflate_zlib(case.stream, OutputLimit::new(limit))
                .unwrap_or_else(|error| panic!("{} under limit {limit}: {error}", case.name));
            let capacity = decoded.capacity();
            assert!(capacity <= limit, "{}: capacity {capacity} over limit {limit}", case.name);
        }
    }
}

/// The declared window is checked where zlib's default decoder does not check it: zlib 1.2.12
/// compressed `abcdefgh`, 300 zeros and `abcdefgh` (316 bytes) into `78 da ...`, whose one fixed
/// block holds 9 literals, two runs of zeros at distance 1, a literal `a` and a match of
/// length 7 at distance 308. Only the header is rewritten, to `08 d7` (`CINFO` 0, a 256-byte
/// window, `FCHECK` recomputed); the header is outside the Adler-32, so the trailer still holds.
/// The match's last bit is in byte 18, where the refusal is reported.
///
/// Oracle: RFC 1950's window field, read strictly, and zlib for the stream's bytes. zlib
/// decodes the stream, with `CPython` 3.9.6 and zlib 1.2.12 (`python3 -I`, `import zlib`):
///
/// ```text
/// >>> s = bytes.fromhex("08d74b4c4a4e494d4bcf60180544834468980100e4a90649")
/// >>> zlib.decompress(s) == b"abcdefgh" + bytes(300) + b"abcdefgh"
/// True
/// ```
#[test]
fn a_stream_zlib_decodes_whose_match_reaches_past_its_declared_window_is_refused() {
    let stream = [
        0x08, 0xd7, 0x4b, 0x4c, 0x4a, 0x4e, 0x49, 0x4d, 0x4b, 0xcf, 0x60, 0x18, 0x05, 0x44, 0x83,
        0x44, 0x68, 0x98, 0x01, 0x00, 0xe4, 0xa9, 0x06, 0x49,
    ];

    let refused = inflate_zlib(&stream, OutputLimit::new(316)).unwrap_err();

    let kind = InflateErrorKind::DistanceBeyondWindow { distance: 308, window: 256 };
    assert_eq!((refused.kind(), refused.offset()), (&kind, 18), "{refused}");
}
