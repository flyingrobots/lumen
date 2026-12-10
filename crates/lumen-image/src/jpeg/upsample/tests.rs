//! Size class: small. The triangle filter on planes small enough to work out by hand.
//!
//! Oracle: the rule `src/jpeg.rs` states, applied by hand in each test's comment. Where a value
//! is the exact weighted average (3/4 near, 1/4 far in each direction) the comment says so.

use super::{upsample, Plane, Subsampling};

fn plane(width: usize, height: usize, samples: &[u8]) -> Plane {
    Plane::new(width, height, samples.to_vec()).unwrap()
}

#[test]
fn a_plane_needs_positive_sides_and_exactly_its_samples() {
    assert_eq!(Plane::new(0, 1, vec![]), None);
    assert_eq!(Plane::new(2, 2, vec![0; 3]), None);
    assert_eq!(Plane::new(usize::MAX, 2, vec![]), None);
}

#[test]
fn full_resolution_chroma_is_copied() {
    let input = plane(3, 2, &[1, 2, 3, 4, 5, 6]);
    assert_eq!(upsample(&input, Subsampling::None), Some(input));
}

#[test]
fn horizontal_doubling_weights_the_nearer_sample_three_to_one() {
    // [0, 100]: sample 0 (left edge l = 0) gives (0 + 0 + 1) >> 2 = 0 and (0 + 100 + 2) >> 2 =
    // 25; sample 100 (right edge r = 100) gives (300 + 0 + 1) >> 2 = 75 and (300 + 100 + 2) >> 2
    // = 100. These are the exact averages 0, 25, 75, 100.
    let output = upsample(&plane(2, 1, &[0, 100]), Subsampling::Horizontal).unwrap();
    assert_eq!(output, plane(4, 1, &[0, 25, 75, 100]));
}

#[test]
fn horizontal_doubling_rounds_its_halves_alternately() {
    // [0, 2]: the exact averages are 0, 0.5, 1.5, 2. The right output of 0 rounds up,
    // (0 + 2 + 2) >> 2 = 1; the left output of 2 rounds down, (6 + 0 + 1) >> 2 = 1.
    let output = upsample(&plane(2, 1, &[0, 2]), Subsampling::Horizontal).unwrap();
    assert_eq!(output, plane(4, 1, &[0, 1, 1, 2]));
}

#[test]
fn horizontal_doubling_treats_each_row_alone() {
    // Two rows, [10, 10] and [200, 200]: each is constant, so each doubles to itself.
    let output = upsample(&plane(2, 2, &[10, 10, 200, 200]), Subsampling::Horizontal).unwrap();
    assert_eq!(output, plane(4, 2, &[10, 10, 10, 10, 200, 200, 200, 200]));
}

#[test]
fn a_one_sample_wide_plane_doubles_to_its_sample() {
    // Both neighbours are the edge itself: (3a + a + 1) >> 2 = a and (3a + a + 2) >> 2 = a.
    let output = upsample(&plane(1, 1, &[7]), Subsampling::Horizontal).unwrap();
    assert_eq!(output, plane(2, 1, &[7, 7]));
}

#[test]
fn doubling_both_ways_filters_rows_then_columns() {
    // Rows [0, 64] and [128, 192]. Each output row's column sums v = 3 near + far (far is the
    // edge row itself above row 0 and below row 1):
    //   row 0: 4 * [0, 64] = [0, 256];  row 1: 3 * [0, 64] + [128, 192] = [128, 384];
    //   row 2: 3 * [128, 192] + [0, 64] = [384, 640];  row 3: 4 * [128, 192] = [512, 768].
    // Then (3v + v_l + 8) >> 4 and (3v + v_r + 7) >> 4, for row 1:
    //   (384 + 128 + 8) >> 4 = 32, (384 + 384 + 7) >> 4 = 48,
    //   (1152 + 128 + 8) >> 4 = 80, (1152 + 384 + 7) >> 4 = 96;
    // and alike for the others. Every value here is the exact bilinear average.
    let output = upsample(&plane(2, 2, &[0, 64, 128, 192]), Subsampling::Both).unwrap();
    let expected = [
        0, 16, 48, 64, //
        32, 48, 80, 96, //
        96, 112, 144, 160, //
        128, 144, 176, 192,
    ];
    assert_eq!(output, plane(4, 4, &expected));
}

#[test]
fn doubling_both_ways_rounds_with_eight_left_and_seven_right() {
    // One row [0, 2]: v = 4 * [0, 2] = [0, 8] in both output rows, and the exact values are 0,
    // 0.5, 1.5, 2: sample 0 right is (0 + 8 + 7) >> 4 = 0, a half rounded down; sample 2 left is
    // (24 + 0 + 8) >> 4 = 2, a half rounded up. The opposite of 4:2:2's alternation (above).
    let output = upsample(&plane(2, 1, &[0, 2]), Subsampling::Both).unwrap();
    assert_eq!(output, plane(4, 2, &[0, 0, 2, 2, 0, 0, 2, 2]));
}

#[test]
fn a_constant_plane_stays_constant_at_full_scale() {
    // 255 everywhere: v = 1020 and (3 * 1020 + 1020 + 8) >> 4 = 255, so nothing overflows a
    // sample. A 3 by 2 plane doubles to 6 by 4.
    let output = upsample(&plane(3, 2, &[255; 6]), Subsampling::Both).unwrap();
    assert_eq!(output, plane(6, 4, &[255; 24]));
}
