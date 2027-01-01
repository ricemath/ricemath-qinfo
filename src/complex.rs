//! A small complex number type for the entries of states, matrices and operators.
//!
//! Design point C2 (`PLAN.md`). The operations are the plain formulas, in the order written
//! here; the modulus uses `hypot`. `tools/oracle/mirror.py` follows the same operations.

use core::ops::{Add, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
///
/// The layout is that of C (`re`, then `im`), so a C array of two-field structs or of C99 complex values is a slice of `Complex`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    ///
    /// # Usage
    /// Construct a value from its real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::new(2.0_f64, 3.0);
    /// assert_eq!(z.im.to_bits(), 3.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::real`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexnew`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    ///
    /// # Usage
    /// Embed a real scalar with a zero imaginary part.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::real(2.0_f64);
    /// assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::new`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexreal`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// 0.
    ///
    /// # Usage
    /// Create the additive identity for the chosen float type.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::<f64>::zero();
    /// assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::one`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexzero`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn zero() -> Self {
        Self::real(T::ZERO)
    }

    /// 1.
    ///
    /// # Usage
    /// Create the multiplicative identity for the chosen float type.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::<f64>::one();
    /// assert_eq!(z.re.to_bits(), 1.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::zero`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexone`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn one() -> Self {
        Self::real(T::ONE)
    }

    /// The complex conjugate `re - i im`.
    ///
    /// # Usage
    /// Reverse the sign of the imaginary part.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::new(2.0_f64, 3.0).conj();
    /// assert_eq!(z.im.to_bits(), (-3.0_f64).to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexconj`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    ///
    /// # Usage
    /// Compute the squared modulus without taking a square root.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let n = Complex::new(3.0_f64, 4.0).norm_sqr();
    /// assert_eq!(n.to_bits(), 25.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::abs`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexnorm_sqr`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    ///
    /// # Usage
    /// Compute the modulus with scaling that avoids intermediate square overflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let n = Complex::new(3.0_f64, 4.0).abs();
    /// assert!((n - 5.0).abs() < 1e-14);
    /// ```
    ///
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexabs`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    ///
    /// # Usage
    /// Multiply both components by a real scalar.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// let z = Complex::new(2.0_f64, 4.0).scale(0.5);
    /// assert_eq!(z.re.to_bits(), 1.0_f64.to_bits());
    /// ```
    ///
    /// # See also
    /// [`Self::new`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexscale`.
    /// Kind: definition.
    /// Complete.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// True when both parts are finite.
    ///
    /// # Usage
    /// Check both components before using a value as matrix input.
    ///
    /// # Examples
    /// ```
    /// use ricemath_qinfo::Complex;
    /// assert!(Complex::new(2.0_f64, 3.0).is_finite());
    /// assert!(!Complex::new(f64::INFINITY, 0.0).is_finite());
    /// ```
    ///
    /// # See also
    /// [`Self::abs`].
    ///
    /// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
    ///
    /// # References
    ///
    /// Method: `docs/methods/complex.md#complexis_finite`.
    /// Kind: definition.
    /// Complete.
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
