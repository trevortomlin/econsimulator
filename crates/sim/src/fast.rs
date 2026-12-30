//! Powers of whole lists at once.
//!
//! The C library is exact to the last digit but takes one number per call. These are good to about 8
//! digits, far below any uncertainty in the model, and simple enough for the compiler to work on
//! several numbers at a time.

use std::f64::consts::{LN_2, LOG2_E};

/// 1/3, 1/5 and so on.
const ODD: [f64; 5] = {
    let mut v = [0.0; 5];
    let mut i = 0;
    while i < 5 {
        v[i] = 1.0 / (2 * i + 3) as f64;
        i += 1;
    }
    v
};
/// 1/1!, 1/2! and so on.
const FACTORIAL: [f64; 7] = {
    let mut v = [1.0; 7];
    let mut i = 1;
    while i < 7 {
        v[i] = v[i - 1] / (i + 1) as f64;
        i += 1;
    }
    v
};

/// The sum of `c[i]` times the power `i` of `x`.
#[inline(always)]
fn series<const N: usize>(x: f64, c: &[f64; N]) -> f64 {
    let mut y = c[N - 1];
    let mut i = N - 1;
    while i > 0 {
        i -= 1;
        y = y * x + c[i];
    }
    y
}

/// Natural logarithm of a positive number. Zero gives about -709 instead of minus infinity.
#[inline(always)]
fn ln(x: f64) -> f64 {
    const LOW: u64 = 0x3FE6_A09E_667F_3BCD;
    // Split into 2^k times a number between 0.71 and 1.41.
    let t = x.to_bits().wrapping_add(0x3FF0_0000_0000_0000 - LOW);
    let k = f64::from_bits((t >> 52) | 0x4330_0000_0000_0000) - (4_503_599_627_370_496.0 + 1023.0);
    let m = f64::from_bits((t & 0x000F_FFFF_FFFF_FFFF) + LOW);
    let s = (m - 1.0) / (m + 1.0);
    let z = s * s;
    let tail = z * series(z, &ODD);
    k * LN_2 + 2.0 * s * (1.0 + tail)
}

/// Exponential. The argument is held between -700 and 700.
#[inline(always)]
fn exp(x: f64) -> f64 {
    /// Adding this rounds to a whole number and leaves it in the low bits.
    const ROUND: f64 = 6_755_399_441_055_744.0;
    let x = x.clamp(-700.0, 700.0);
    let n = x * LOG2_E + ROUND;
    let k = n - ROUND;
    let r = x - k * LN_2;
    let p = 1.0 + r * series(r, &FACTORIAL);
    p * f64::from_bits((n.to_bits() << 52).wrapping_add(0x3FF0_0000_0000_0000))
}

/// Raises each `x` of zero or more to the power `y` next to it.
pub fn pow_each(x: &mut [f64], y: &[f64]) {
    for (x, y) in x.iter_mut().zip(y) {
        *x = exp(*y * ln(*x));
    }
}

/// Raises each `x` of zero or more to the same power.
pub fn pow_all(x: &mut [f64], y: f64) {
    for x in x {
        *x = exp(y * ln(*x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_standard_library() {
        let base: Vec<f64> = (0..400).map(|i| 1e-30 * 1.37f64.powi(i)).collect();
        for y in [-4.9, -0.5, 0.33, 0.8, 1.7, 5.0] {
            let (mut a, mut b) = (base.clone(), base.clone());
            pow_all(&mut a, y);
            pow_each(&mut b, &vec![y; base.len()]);
            assert_eq!(a, b);
            for (x, got) in base.iter().zip(a) {
                assert!((got / x.powf(y) - 1.0).abs() < 1e-6, "{x} to the {y}");
            }
        }
        let mut edge = [0.0, 1.0];
        pow_all(&mut edge, 0.35);
        assert!(edge[0] < 1e-60 && edge[1] == 1.0);
    }
}
