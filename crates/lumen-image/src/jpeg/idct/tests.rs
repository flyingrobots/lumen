//! Size class: small. The inverse DCT against IEEE 1180-1990's accuracy test, and a few blocks
//! whose samples are derived by hand.
//!
//! Oracles: the exact reference transform pair of `exact.rs`, written from the DCT's
//! definition; IEEE 1180-1990's procedure, generator and bounds; hand arithmetic for the
//! DC-only blocks. Run time: about a second in the test profile for the six 10 000-block runs.

use super::exact::{constants, exact_sum, inner_product, Direction, Reference, Value};
use super::{block_samples, inverse_dct};

/// The generator of IEEE 1180-1990, computed exactly in integers: `randx` is the standard's
/// linear congruential state (only its low 31 bits are read, so the width of C's `long` does not
/// matter), and a value is `floor(i * (L + H + 1) / (2^31 - 1)) - L` for the state's bits
/// `i = randx & 0x7ffffffe`.
struct Ieee1180Random {
    randx: u32,
}

impl Ieee1180Random {
    fn new(seed: u32) -> Self {
        Self { randx: seed }
    }

    fn next(&mut self, low: i64, high: i64) -> i64 {
        self.randx = self.randx.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let i = i64::from(self.randx & 0x7fff_fffe);
        i * (low + high + 1) / 0x7fff_ffff - low
    }
}

/// The statistics of one IEEE 1180 run, as integer sums over its blocks.
struct Report {
    blocks: i64,
    peak: [i64; 64],
    squared: [i64; 64],
    signed: [i64; 64],
}

/// One run of IEEE 1180-1990 section 3: `blocks` blocks of samples in `-low..=high` (negated
/// when `negate`), their exact forward DCT rounded and clipped to -2048..=2047, then the exact
/// inverse rounded and clipped to -256..=255 against [`inverse_dct`]. The generator starts from
/// the seed 1.
fn ieee1180_run(low: i64, high: i64, negate: bool, blocks: i64) -> Report {
    let reference = Reference::new();
    let mut random = Ieee1180Random::new(1);
    let mut report = Report { blocks, peak: [0; 64], squared: [0; 64], signed: [0; 64] };
    for _ in 0..blocks {
        let mut samples = [0_i32; 64];
        for sample in &mut samples {
            let value = random.next(low, high);
            *sample = i32::try_from(if negate { -value } else { value }).unwrap();
        }
        let coefficients = reference.transform(&samples, Direction::Forward).map(|f| clip(f, 2047));
        let expected =
            reference.transform(&coefficients, Direction::Inverse).map(|f| f.clamp(-256, 255));
        let tested = inverse_dct(&coefficients);
        for position in 0..64 {
            let error = i64::from(tested[position]) - expected[position];
            report.peak[position] = report.peak[position].max(error.abs());
            report.squared[position] += error * error;
            report.signed[position] += error;
        }
    }
    report
}

fn clip(value: i64, high: i64) -> i32 {
    i32::try_from(value.clamp(-high - 1, high)).unwrap()
}

/// Asserts IEEE 1180-1990's five bounds, scaled to integer sums over the run's `n` blocks: peak
/// error at most 1; at each position a mean square error at most 0.06 and a mean error at most
/// 0.015 in magnitude; over all positions a mean square error at most 0.02 and a mean error at
/// most 0.0015 in magnitude.
fn assert_meets_ieee1180(report: &Report, run: &str) {
    let n = report.blocks;
    for position in 0..64 {
        let (peak, squared, signed) =
            (report.peak[position], report.squared[position], report.signed[position]);
        assert!(peak <= 1, "{run}: peak error {peak} at position {position}");
        assert!(squared * 100 <= 6 * n, "{run}: squared error {squared}/{n} at {position}");
        assert!(signed.abs() * 1000 <= 15 * n, "{run}: mean error {signed}/{n} at {position}");
    }
    let squared: i64 = report.squared.iter().sum();
    let signed: i64 = report.signed.iter().sum();
    assert!(squared * 100 <= 2 * 64 * n, "{run}: overall squared error {squared}/{}", 64 * n);
    assert!(signed.abs() * 10_000 <= 15 * 64 * n, "{run}: overall mean {signed}/{}", 64 * n);
}

#[test]
fn the_exact_basis_is_orthogonal() {
    // The oracle's own check, from the DCT's orthogonality: sum_u C(u)^2 cos((2x+1)u pi/16)
    // cos((2x'+1)u pi/16) is 4 when x = x' and 0 otherwise, so with c_{k(u,x)} = 2 C(u) cos the
    // sum of products is exactly 16 or 0. A wrong product rule or reduction breaks it.
    for x in 0..8 {
        for other in 0..8 {
            let expected = Value([if x == other { 16 } else { 0 }, 0, 0, 0, 0, 0, 0, 0]);
            assert_eq!(inner_product(x, other), expected, "positions {x} and {other}");
        }
    }
}

#[test]
fn the_exact_constants_satisfy_the_double_angle_rule() {
    // c_1^2 = c_2 + c_0 = c_2 + 2: checks the fixed-point constants, to 2^-50.
    let c = constants();
    let one = 1_i128 << 60;
    let error = (c[1] * c[1] / one - c[2] - 2 * one).abs();
    assert!(error < 1 << 10, "c_1^2 - c_2 - 2 = {error} / 2^60");
}

#[test]
fn the_reference_rounds_ties_up_and_irrationals_to_nearest() {
    let reference = Reference::new();
    // 8 * 16 / 16 = 8; (8 * 16 + 8) / 16 = 8.5 rounds up to 9; -8.5 rounds up to -8.
    assert_eq!(reference.round(Value([128, 0, 0, 0, 0, 0, 0, 0])), 8);
    assert_eq!(reference.round(Value([136, 0, 0, 0, 0, 0, 0, 0])), 9);
    assert_eq!(reference.round(Value([-136, 0, 0, 0, 0, 0, 0, 0])), -8);
    // 16 c_4 / 16 = sqrt 2 = 1.414..., rounds to 1; 16 * 3 c_1 / 16 = 5.88... rounds to 6.
    assert_eq!(reference.round(Value([0, 0, 0, 0, 16, 0, 0, 0])), 1);
    assert_eq!(reference.round(Value([0, 48, 0, 0, 0, 0, 0, 0])), 6);
}

#[test]
fn the_fast_reference_rounds_as_the_exact_sums_do() {
    // The oracle's own check: on 200 blocks of the widest IEEE 1180 range, every rounded output
    // of the fixed-point path, both ways, equals the exact sum rounded.
    let reference = Reference::new();
    let mut random = Ieee1180Random::new(7);
    for block in 0..200 {
        let samples: [i32; 64] =
            std::array::from_fn(|_| i32::try_from(random.next(300, 300)).unwrap());
        for direction in [Direction::Forward, Direction::Inverse] {
            let fast = reference.transform(&samples, direction);
            for (index, &value) in fast.iter().enumerate() {
                let exact = reference.round(exact_sum(&samples, index, direction));
                assert_eq!(value, exact, "block {block} index {index} {direction:?}");
            }
        }
    }
}

#[test]
fn a_dc_only_block_is_flat_at_dc_over_8_plus_128() {
    // A DC coefficient d gives the flat block d/8 (IEEE 1180's definition with C(0)^2 = 1/2:
    // 1/4 * 1/2 * d * 1 * 1 = d/8). d = 80: every sample is 10 + 128 = 138.
    let mut coefficients = [0; 64];
    coefficients[0] = 80;
    assert_eq!(block_samples(&coefficients), [138; 64]);
}

#[test]
fn a_dc_only_block_clamps_at_both_ends() {
    // d = 1200: 150 + 128 = 278, clamped to 255. d = -1200: -150 + 128 = -22, clamped to 0.
    let mut high = [0; 64];
    high[0] = 1200;
    let mut low = [0; 64];
    low[0] = -1200;
    assert_eq!((block_samples(&high), block_samples(&low)), ([255; 64], [0; 64]));
}

#[test]
fn a_dc_only_block_rounds_its_half_up() {
    // d = 12: 12/8 = 1.5, which the stated rule rounds up: (4 * 12 + 16) >> 5 = 2 after the
    // first pass's exact scaling by 4. Every sample is 130.
    let mut coefficients = [0; 64];
    coefficients[0] = 12;
    assert_eq!(inverse_dct(&coefficients), [2; 64]);
}

#[test]
fn a_first_horizontal_frequency_gives_the_cosine_rounded() {
    // F(u=1, v=0) = 64 alone: f(x,y) = 1/4 * C(1) C(0) * 64 * cos((2x+1) pi/16)
    // = 8 sqrt 2 cos((2x+1) pi/16): 11.10, 9.41, 6.29, 2.21 and their negatives, none near a
    // half, rounded: 11, 9, 6, 2, -2, -6, -9, -11 in every row.
    let mut coefficients = [0; 64];
    coefficients[1] = 64;
    let row = [11_i16, 9, 6, 2, -2, -6, -9, -11];
    let expected: Vec<i16> = (0..64).map(|i| row[i % 8]).collect();
    assert_eq!(inverse_dct(&coefficients).to_vec(), expected);
}

#[test]
fn an_all_zero_block_gives_all_zero_samples() {
    // IEEE 1180-1990 section 3, item 5: zero in, zero out.
    assert_eq!(inverse_dct(&[0; 64]), [0; 64]);
}

#[test]
fn ieee1180_range_256_255_positive() {
    assert_meets_ieee1180(&ieee1180_run(256, 255, false, 10_000), "L=256 H=255 +");
}

#[test]
fn ieee1180_range_256_255_negated() {
    assert_meets_ieee1180(&ieee1180_run(256, 255, true, 10_000), "L=256 H=255 -");
}

#[test]
fn ieee1180_range_5_5_positive() {
    assert_meets_ieee1180(&ieee1180_run(5, 5, false, 10_000), "L=5 H=5 +");
}

#[test]
fn ieee1180_range_5_5_negated() {
    assert_meets_ieee1180(&ieee1180_run(5, 5, true, 10_000), "L=5 H=5 -");
}

#[test]
fn ieee1180_range_300_300_positive() {
    assert_meets_ieee1180(&ieee1180_run(300, 300, false, 10_000), "L=300 H=300 +");
}

#[test]
fn ieee1180_range_300_300_negated() {
    assert_meets_ieee1180(&ieee1180_run(300, 300, true, 10_000), "L=300 H=300 -");
}
