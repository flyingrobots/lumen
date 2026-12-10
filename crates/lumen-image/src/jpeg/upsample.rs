//! This module owns chroma upsampling under `lumen-jpeg-decode/1`: a chroma plane decoded at
//! half the luma's width (4:2:2), or half its width and height (4:2:0), doubled by the triangle
//! filter `src/jpeg.rs` states.

#[cfg(test)]
mod tests;

/// A plane of one component's samples, row by row, at least one sample wide and high.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plane {
    width: usize,
    height: usize,
    samples: Vec<u8>,
}

impl Plane {
    /// The plane of `samples`, `width` per row; `None` unless both sides are positive and
    /// `samples` holds exactly `width * height` values.
    pub(crate) fn new(width: usize, height: usize, samples: Vec<u8>) -> Option<Self> {
        let count = width.checked_mul(height)?;
        (width > 0 && height > 0 && samples.len() == count).then_some(Self {
            width,
            height,
            samples,
        })
    }
}

/// How a chroma plane relates to the luma plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Subsampling {
    /// 4:4:4: chroma at full resolution.
    None,
    /// 4:2:2: chroma at half the width.
    Horizontal,
    /// 4:2:0: chroma at half the width and half the height.
    Both,
}

/// `plane` doubled across (4:2:2), across and down (4:2:0), or copied (4:4:4).
///
/// Allocates the output plane; `None` only when its sample count overflows `usize`.
pub(crate) fn upsample(plane: &Plane, subsampling: Subsampling) -> Option<Plane> {
    match subsampling {
        Subsampling::None => Some(plane.clone()),
        Subsampling::Horizontal => {
            let width = plane.width.checked_mul(2)?;
            let mut samples = Vec::with_capacity(width.checked_mul(plane.height)?);
            for row in plane.samples.chunks_exact(plane.width) {
                // A sample is at most 255, so 3a + l + 2 is at most 1022 and the result 255.
                let widened: Vec<u16> = row.iter().map(|&s| u16::from(s)).collect();
                double_row(&widened, 2, [1, 2], &mut samples);
            }
            Plane::new(width, plane.height, samples)
        }
        Subsampling::Both => {
            let width = plane.width.checked_mul(2)?;
            let height = plane.height.checked_mul(2)?;
            let mut samples = Vec::with_capacity(width.checked_mul(height)?);
            let rows: Vec<&[u8]> = plane.samples.chunks_exact(plane.width).collect();
            for (index, near) in rows.iter().enumerate() {
                let above = rows.get(index.wrapping_sub(1)).unwrap_or(near);
                let below = rows.get(index + 1).unwrap_or(near);
                for far in [above, below] {
                    // v = 3 near + far is at most 1020, and 3v + v' + 8 at most 4088.
                    let sums: Vec<u16> = near
                        .iter()
                        .zip(far.iter())
                        .map(|(&n, &f)| 3 * u16::from(n) + u16::from(f))
                        .collect();
                    double_row(&sums, 4, [8, 7], &mut samples);
                }
            }
            Plane::new(width, height, samples)
        }
    }
}

/// Appends `row` doubled across: each value `a`, with left neighbour `l` and right neighbour `r`
/// (the edge value itself past either end), becomes `(3a + l + bias[0]) >> shift` and
/// `(3a + r + bias[1]) >> shift`.
fn double_row(row: &[u16], shift: u32, bias: [u16; 2], out: &mut Vec<u8>) {
    for (index, &value) in row.iter().enumerate() {
        let left = row.get(index.wrapping_sub(1)).copied().unwrap_or(value);
        let right = row.get(index + 1).copied().unwrap_or(value);
        for (neighbour, bias) in [(left, bias[0]), (right, bias[1])] {
            let filtered = (3 * value + neighbour + bias) >> shift;
            out.push(u8::try_from(filtered).unwrap_or(u8::MAX));
        }
    }
}
