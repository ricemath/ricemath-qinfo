//! A small complex number type for the entries of states, matrices and operators.
//!
//! Design point C2 (`PLAN.md`). The operations are the plain formulas, in the order written
//! here; the modulus uses `hypot`. `tools/oracle/mirror.py` follows the same operations.

use core::ops::{Add, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    #[must_use]
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// 0.
    #[must_use]
    pub fn zero() -> Self {
        Self::real(T::ZERO)
    }

    /// 1.
    #[must_use]
    pub fn one() -> Self {
        Self::real(T::ONE)
    }

    /// The complex conjugate `re - i im`.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// True when both parts are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        Self::new(self.re + q.re, self.im + q.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        Self::new(self.re - q.re, self.im - q.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    /// `(p.re q.re - p.im q.im) + i (p.re q.im + p.im q.re)`.
    fn mul(self, q: Self) -> Self {
        Self::new(
            self.re * q.re - self.im * q.im,
            self.re * q.im + self.im * q.re,
        )
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;
    use crate::float::Float;

    fn same(a: Complex<f64>, re: f64, im: f64) -> bool {
        a.re.to_bits() == re.to_bits() && a.im.to_bits() == im.to_bits()
    }

    #[test]
    fn arithmetic() {
        let p = Complex::new(1.0_f64, 2.0);
        let q = Complex::new(3.0_f64, -1.0);
        assert!(same(p + q, 4.0, 1.0));
        assert!(same(p - q, -2.0, 3.0));
        assert!(same(p * q, 5.0, 5.0));
        assert!(same(-p, -1.0, -2.0));
        assert!(same(p.conj(), 1.0, -2.0));
        assert!(same(p.scale(0.5), 0.5, 1.0));
        assert!(same(Complex::zero() + Complex::one(), 1.0, 0.0));
        assert!(same(Complex::real(2.5), 2.5, 0.0));
    }

    #[test]
    fn modulus_and_flags() {
        let z = Complex::new(3.0_f32, 4.0);
        assert!(Float::abs(z.abs() - 5.0) <= 0.0);
        assert!(Float::abs(z.norm_sqr() - 25.0) <= 0.0);
        let big = Complex::new(3e30_f32, 4e30);
        assert!(big.abs().is_finite());
        assert!(z.is_finite());
        assert!(!Complex::new(1.0_f64, f64::NAN).is_finite());
        assert_eq!(Complex::<f64>::default(), Complex::zero());
    }
}
