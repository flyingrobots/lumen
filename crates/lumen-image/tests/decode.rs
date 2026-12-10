//! Size class: small. Every stream of the committed corpus (`corpus/README.md`) decodes to the
//! bytes its encoder was given: whole, split into chunks at any boundary, and under an output
//! limit that is exactly enough, with one byte less refused.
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
