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
    let _ = (plane, subsampling);
    None
}
