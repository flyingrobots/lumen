//! Size class: small. The capacity the output requests: the caller's limit bounds it while the
//! output fills, and a refused append requests none.
//!
//! Oracle: the contract of `OutputLimit` ("the output's buffer never requests capacity beyond
//! it"), read from the buffer's own capacity.

use super::{grown, Output};
use crate::inflate::bits::BitReader;
use crate::inflate::error::InflateErrorKind;

/// The capacity the output holds after each of `limit` literals and after the refused one past
/// them: what the caller's limit bounds.
fn capacities_while_filling(limit: usize) -> Vec<usize> {
    let mut output = Output::new(limit, 32_768);
    let mut seen = vec![output.bytes.capacity()];
    for _ in 0..limit {
        output.literal(0, 0).unwrap();
        seen.push(output.bytes.capacity());
    }
    let refused = output.literal(0, 9).unwrap_err();
    assert_eq!((refused.kind(), refused.offset()), (&InflateErrorKind::OutputLimit { limit }, 9));
    seen.push(output.bytes.capacity());
    seen
}

#[test]
fn the_output_never_holds_capacity_beyond_its_limit_while_filling_to_it() {
    // Around the first request (4 096 bytes) and its doublings, and far from them.
    for limit in [0, 1, 4_095, 4_096, 4_097, 8_191, 8_192, 8_193, 10_000] {
        let seen = capacities_while_filling(limit);
        let most = seen.iter().copied().max().unwrap();
        assert!(most <= limit, "limit {limit}: capacity reached {most}");
    }
}

#[test]
fn a_match_refused_at_the_limit_requests_no_capacity() {
    let mut output = Output::new(5_000, 32_768);
    for _ in 0..4_990 {
        output.literal(7, 0).unwrap();
    }
    let before = output.bytes.capacity();

    let refused = output.copy_match(1, 11, 3).unwrap_err();

    assert_eq!(refused.kind(), &InflateErrorKind::OutputLimit { limit: 5_000 });
    assert_eq!((output.bytes.len(), output.bytes.capacity()), (4_990, before));
}

#[test]
fn a_stored_block_refused_at_the_limit_requests_no_capacity_and_reads_no_data() {
    let data = [1_u8; 64];
    let chunks = [data.as_slice()];
    let mut input = BitReader::new(&chunks);
    let mut output = Output::new(63, 32_768);

    let refused = output.stored(&mut input, 64).unwrap_err();

    assert_eq!(refused.kind(), &InflateErrorKind::OutputLimit { limit: 63 });
    assert_eq!((output.bytes.capacity(), input.remaining()), (0, 64));
}

/// A caller may pass `usize::MAX` as "no limit", above the `isize::MAX` bytes a `Vec<u8>` can
/// hold. Growth past that is refused as the limit, never a panic (`inflate_zlib`'s "Does not
/// panic"; ADR 0012). On this host the request is refused before any allocation, so the test
/// allocates nothing.
#[test]
fn a_growth_past_what_a_buffer_can_hold_is_refused_as_the_limit_without_a_panic() {
    let mut output = Output::new(usize::MAX, 32_768);
    let count = isize::MAX.unsigned_abs() + 1;

    let refused = output.reserve(count, 5).unwrap_err();

    let kind = InflateErrorKind::OutputLimit { limit: usize::MAX };
    assert_eq!((refused.kind(), refused.offset()), (&kind, 5));
    assert_eq!((output.bytes.len(), output.bytes.capacity()), (0, 0));
}

/// The growth arithmetic with a 32-bit target's numbers (a buffer holds at most `i32::MAX`
/// bytes) and no limit (`u32::MAX`): doubling from 1 GiB would ask for 2^31 bytes, one past what
/// a buffer can hold, so the target stops at `i32::MAX`. A `needed` past `i32::MAX` is kept, for
/// the reservation to refuse as the test above shows.
#[test]
fn growth_with_no_limit_on_a_32_bit_target_stops_at_what_a_buffer_can_hold() {
    let most = usize::try_from(i32::MAX).unwrap();
    let no_limit = usize::try_from(u32::MAX).unwrap();
    let gib = 1_usize << 30;

    assert_eq!(grown(gib, gib + 1, no_limit, most), most);
    assert_eq!(grown(gib, most + 1, no_limit, most), most + 1);
    // Unchanged below the bound: doubling, the first request, and the caller's limit.
    assert_eq!(grown(gib / 2, gib / 2 + 1, no_limit, most), gib);
    assert_eq!(grown(0, 1, no_limit, most), 4_096);
    assert_eq!(grown(4_096, 4_097, 5_000, most), 5_000);
}
