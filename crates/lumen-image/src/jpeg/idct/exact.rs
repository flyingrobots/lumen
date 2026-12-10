//! The reference DCT pair of IEEE 1180-1990, rounded exactly instead of in double precision.
//!
//! Written from the definition, independently of the code under test: the forward transform
//! `F(u,v) = 1/4 C(u) C(v) sum f(x,y) cos((2x+1)u pi/16) cos((2y+1)v pi/16)` and its inverse,
//! with `C(0) = 1/sqrt 2` and `C(k) = 1` otherwise.
//!
//! Write `c_k = 2 cos(k pi/16)`. Then `2 C(u) cos((2x+1)u pi/16)` is `c_4` for `u = 0` and
//! `c_{(2x+1)u}` otherwise, so both transforms are `1/16` of a sum of integers times products
//! `c_a c_b = c_{a+b} + c_{a-b}`. Every value is therefore `(a_0 + sum a_k c_k) / 16` with
//! integer `a_k`, `k = 1..=7` (`c_0 = 2`, `c_8 = 0`, `c_{16-k} = -c_k`, `c_{-k} = c_k`): a
//! [`Value`], held exactly.
//!
//! Rounding takes two paths. The fast one evaluates the transform separably in fixed point with
//! 50 fractional bits per basis value; its error is below `2^-30`, so a result more than `2^-24`
//! from a half rounds correctly. Any other result is recomputed as an exact [`Value`]: with no
//! irrational part (the ties, such as a DC term of `k + 1/2`) it rounds exactly, and an
//! irrational one is evaluated with `c_k` to 60 bits and must lie more than `2^-28` from a half,
//! or the test fails loudly rather than guess.

/// `(a[0] + sum a[k] c_k) / 16`, exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Value(pub(super) [i64; 8]);

/// `c_k` reduced to a slot and a weight: `weight * c_slot`, with slot 0 meaning the constant 1.
#[derive(Clone, Copy)]
struct Term {
    slot: usize,
    weight: i64,
}

/// The index `k` of `c_k = 2 C(u) cos((2x+1)u pi/16)`.
fn basis(frequency: usize, position: usize) -> i64 {
    let (u, x) = (i64::try_from(frequency).unwrap(), i64::try_from(position).unwrap());
    if u == 0 {
        4
    } else {
        (2 * x + 1) * u
    }
}

/// `c_k` reduced to a term, or `None` for `c_8 = 0`.
fn reduce(k: i64) -> Option<Term> {
    let mut k = k.rem_euclid(32);
    if k > 16 {
        k = 32 - k;
    }
    let (k, sign) = match k {
        8 => return None,
        9..=16 => (16 - k, -1),
        _ => (k, 1),
    };
    let slot = usize::try_from(k).unwrap();
    Some(Term { slot, weight: if slot == 0 { 2 * sign } else { sign } })
}

/// The two terms of `c_a c_b = c_{a+b} + c_{a-b}`.
fn product(a: i64, b: i64) -> [Option<Term>; 2] {
    [reduce(a + b), reduce(a - b)]
}

fn add(value: &mut Value, terms: [Option<Term>; 2], weight: i32) {
    for term in terms.into_iter().flatten() {
        value.0[term.slot] += term.weight * i64::from(weight);
    }
}

/// `sum_u c_{k(u,x)} c_{k(u,x')}`: 16 times the 1-D basis's inner product of two positions.
pub(super) fn inner_product(x: usize, other: usize) -> Value {
    let mut value = Value::default();
    for u in 0..8 {
        add(&mut value, product(basis(u, x), basis(u, other)), 1);
    }
    value
}

/// Which way a transform runs: its input is samples (`8y + x`) or coefficients (`8v + u`).
#[derive(Clone, Copy, Debug)]
pub(super) enum Direction {
    Forward,
    Inverse,
}

/// The transform's output at `index` (a frequency going forward, a position going back), times
/// 16, exactly: `sum input[8j + i] c_k c_k'` over the input's indices, where the two basis
/// indices pair each frequency with its position.
pub(super) fn exact_sum(input: &[i32; 64], index: usize, direction: Direction) -> Value {
    let (a, b) = (index % 8, index / 8);
    let mut value = Value::default();
    for (position, &weight) in input.iter().enumerate() {
        let (i, j) = (position % 8, position / 8);
        let terms = match direction {
            Direction::Forward => product(basis(a, i), basis(b, j)),
            Direction::Inverse => product(basis(i, a), basis(j, b)),
        };
        add(&mut value, terms, weight);
    }
    value
}

/// Fractional bits of the fixed-point `c_k`.
const BITS: u32 = 60;
/// Fractional bits of the fast path's 1-D basis `C(u)/2 cos((2x+1)u pi/16)`.
const FAST_BITS: u32 = 50;

/// The constants both rounding paths need.
pub(super) struct Reference {
    constants: [i128; 8],
    /// `C(u)/2 cos((2x+1)u pi/16) = c_k / 4` at `8u + x`, to [`FAST_BITS`].
    fast: [i128; 64],
}

impl Reference {
    pub(super) fn new() -> Self {
        let constants = constants();
        let mut fast = [0; 64];
        for (index, entry) in fast.iter_mut().enumerate() {
            let term = reduce(basis(index / 8, index % 8)).unwrap();
            let shift = BITS - FAST_BITS + 2;
            let scaled = (constants[term.slot] + (1 << (shift - 1))) >> shift;
            *entry = i128::from(term.weight) * scaled;
        }
        Self { constants, fast }
    }

    /// The DCT of `input`, forward or inverse, each output rounded to the nearest integer.
    pub(super) fn transform(&self, input: &[i32; 64], direction: Direction) -> [i64; 64] {
        // `t(a, i)` is the 1-D basis between output index `a` and input index `i`: frequency
        // then position going forward, the transpose going back.
        let t = |a: usize, i: usize| match direction {
            Direction::Forward => self.fast[8 * a + i],
            Direction::Inverse => self.fast[8 * i + a],
        };
        // First along the input's row index i: rows[8j + a] = sum_i input[8j + i] t(a, i).
        let mut rows = [0_i128; 64];
        for j in 0..8 {
            for a in 0..8 {
                rows[8 * j + a] = (0..8).map(|i| i128::from(input[8 * j + i]) * t(a, i)).sum();
            }
        }
        let mut out = [0; 64];
        for b in 0..8 {
            for a in 0..8 {
                let sum: i128 = (0..8).map(|j| rows[8 * j + a] * t(b, j)).sum();
                out[8 * b + a] = Self::round_fast(sum)
                    .unwrap_or_else(|| self.round(exact_sum(input, 8 * b + a, direction)));
            }
        }
        out
    }

    /// `sum / 2^100` rounded, when it lies more than `2^-24` from a half.
    fn round_fast(sum: i128) -> Option<i64> {
        let one = 1_i128 << (2 * FAST_BITS);
        let shifted = sum + one / 2;
        let rest = shifted.rem_euclid(one);
        let margin = one >> 24;
        (rest > margin && rest < one - margin)
            .then(|| i64::try_from(shifted.div_euclid(one)).unwrap())
    }

    /// `value` rounded to the nearest integer, a half rounded up, as IEEE 1180's `floor(x + 0.5)`
    /// rounds it.
    ///
    /// # Panics
    ///
    /// When `value` is irrational and within `2^-28` of a half at 60-bit precision: the
    /// evaluation's error is far smaller, but the test refuses to guess.
    pub(super) fn round(&self, value: Value) -> i64 {
        if value.0[1..].iter().all(|&a| a == 0) {
            return (value.0[0] + 8).div_euclid(16);
        }
        let one = 1_i128 << BITS;
        let mut fixed = i128::from(value.0[0]) * one;
        for (&a, &c) in value.0.iter().zip(&self.constants).skip(1) {
            fixed += i128::from(a) * c;
        }
        let shifted = fixed + 8 * one;
        let period = 16 * one;
        let margin = 1_i128 << (BITS + 4 - 28);
        let rest = shifted.rem_euclid(period);
        assert!(
            rest > margin && rest < period - margin,
            "too close to a half to round at 60 bits: {value:?}"
        );
        i64::try_from(shifted.div_euclid(period)).unwrap()
    }
}

/// `c_k = 2 cos(k pi/16)` to 60 fractional bits (`k` = 0 unused), by half-angle square roots:
/// `2 cos(t/2) = sqrt(2 + 2 cos t)`, from `c_8 = 0` and `c_4 = sqrt 2`. Each is within a few
/// units of the last place.
pub(super) fn constants() -> [i128; 8] {
    let two = 2_u128 << BITS;
    let root = |fixed: u128| i128::try_from((fixed << BITS).isqrt()).unwrap();
    let up = |c: i128| root(two.checked_add_signed(c).unwrap());
    let down = |c: i128| root(two.checked_add_signed(-c).unwrap());
    let c4 = root(two);
    let (c2, c6) = (up(c4), down(c4));
    [0, up(c2), c2, up(c6), c4, down(c6), c6, down(c2)]
}
