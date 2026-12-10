//! Size class: small. Colour conversion against hand-derived values and JFIF's equations.
//!
//! Oracles: JFIF 1.02's equations, `R = Y + 1.402 (Cr - 128)`,
//! `G = Y - 0.34414 (Cb - 128) - 0.71414 (Cr - 128)`, `B = Y + 1.772 (Cb - 128)`, evaluated
//! exactly in units of 10^-5 and rounded to nearest; hand arithmetic of the stated rule.

use super::ycbcr_to_rgb;

/// JFIF 1.02's conversion of one channel, exact: `Y + (blue_weight (Cb - 128) + red_weight
/// (Cr - 128)) / 10^5` rounded to nearest (a half up), clamped to 0..=255.
fn jfif_exact(sample: [u8; 3], blue_weight: i64, red_weight: i64) -> i64 {
    let [luma, blue, red] = sample.map(i64::from);
    let scaled = luma * 100_000 + blue_weight * (blue - 128) + red_weight * (red - 128);
    (scaled + 50_000).div_euclid(100_000).clamp(0, 255)
}

#[test]
fn neutral_chroma_gives_grey_at_every_luma() {
    // Cb = Cr = 128: every chroma term is zero, and the rounding constant 2^15 >> 16 adds 0.
    for y in 0..=255_u8 {
        assert_eq!(ycbcr_to_rgb(y, 128, 128), [y, y, y], "Y = {y}");
    }
}

#[test]
fn full_red_chroma_from_zero_luma() {
    // Y = 0, Cb = 128, Cr = 255 (dCr = 127):
    //   R = (91881 * 127 + 32768) >> 16 = 11701655 >> 16 = 178;
    //   G = (-46802 * 127 + 32768) >> 16 = -5911086 >> 16 = -91, clamped to 0;
    //   B = 32768 >> 16 = 0.
    assert_eq!(ycbcr_to_rgb(0, 128, 255), [178, 0, 0]);
}

#[test]
fn the_jfif_encoding_of_pure_red_decodes_near_pure_red() {
    // JFIF's forward equations take RGB (255, 0, 0) to Y = 76.2, Cb = 85.0, Cr = 255.5, stored
    // as (76, 85, 255). With dCb = -43 and dCr = 127:
    //   R = 76 + ((91881 * 127 + 32768) >> 16) = 76 + 178 = 254;
    //   G = 76 + ((22554 * 43 - 46802 * 127 + 32768) >> 16) = 76 + (-4941264 >> 16) = 76 - 76 = 0;
    //   B = 76 + ((-116130 * 43 + 32768) >> 16) = 76 + (-4960822 >> 16) = 76 - 76 = 0.
    assert_eq!(ycbcr_to_rgb(76, 85, 255), [254, 0, 0]);
}

#[test]
fn a_small_chroma_offset_rounds_to_nearest() {
    // Y = 100, Cb = 128, Cr = 130 (dCr = 2):
    //   R = 100 + ((91881 * 2 + 32768) >> 16) = 100 + (216530 >> 16) = 103 (exact 2.804);
    //   G = 100 + ((-46802 * 2 + 32768) >> 16) = 100 + (-60836 >> 16) = 99 (exact -1.428);
    //   B = 100.
    assert_eq!(ycbcr_to_rgb(100, 128, 130), [103, 99, 100]);
}

#[test]
fn channels_clamp_at_both_ends() {
    // Y = 255, Cb = 255: B = 255 + ((116130 * 127 + 32768) >> 16) = 255 + 225, clamped to 255;
    // R and G: G = 255 + ((-22554 * 127 + 32768) >> 16) = 255 - 44 = 211.
    assert_eq!(ycbcr_to_rgb(255, 255, 128), [255, 211, 255]);
    // Y = 0, Cb = 0: B = (116130 * -128 + 32768) >> 16 = -227, clamped to 0;
    // G = (22554 * 128 + 32768) >> 16 = 44.
    assert_eq!(ycbcr_to_rgb(0, 0, 128), [0, 44, 0]);
}

#[test]
fn every_chroma_pair_is_within_one_of_jfifs_exact_equations() {
    // All 65 536 chroma pairs at six lumas, the extremes and the middle. Witness: the count of
    // samples checked, and of channels that differ by exactly one, is printed on failure.
    let mut checked = 0_u32;
    let mut off_by_one = 0_u32;
    for luma in [0_u8, 1, 127, 128, 254, 255] {
        for blue in 0..=255_u8 {
            for red in 0..=255_u8 {
                let sample = [luma, blue, red];
                let exact = [
                    jfif_exact(sample, 0, 140_200),
                    jfif_exact(sample, -34_414, -71_414),
                    jfif_exact(sample, 177_200, 0),
                ];
                let stated = ycbcr_to_rgb(luma, blue, red);
                for (channel, (&s, &e)) in stated.iter().zip(&exact).enumerate() {
                    let difference = (i64::from(s) - e).abs();
                    assert!(
                        difference <= 1,
                        "Y {luma} Cb {blue} Cr {red} channel {channel}: {s} against {e} \
                         ({checked} checked, {off_by_one} off by one so far)"
                    );
                    off_by_one += u32::from(difference == 1);
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 6 * 65_536);
}
