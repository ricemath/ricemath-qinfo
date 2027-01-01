//! Eigenvalues and eigenvectors of Hermitian matrices (the cyclic complex Jacobi method), and
//! the square root of a positive semidefinite matrix.
//!
//! Status: implemented in the seed (spec `spec/eigen.yaml`). The function rows use the
//! crate-internal entry `eigen_lower` (no Hermitian check, for a matrix that a row computed)
//! and `cutoff` (design point C7 of `PLAN.md`).
//!
//! Method (`tools/oracle/mirror.py` follows it):
//!
//! 1. `m` = the largest `|re|` or `|im|` of the lower triangle and the diagonal. For `m = 0`
//!    every eigenvalue is 0 and the vectors are the identity.
//! 2. `e = m.exponent()`; the work copy is the Hermitian matrix of the lower triangle times
//!    `2^-e` (exact; no overflow or underflow of squares).
//! 3. Sweeps over `p < q` in row order until `sum_{i != j} |w_ij|^2 <= eps^2 sum_ij |w_ij|^2`
//!    (at most 64 sweeps, else [`Error::NoValue`]). The rotation of the plane `(p, q)` with
//!    `g = |w_pq|` (skipped when `g = 0`): `tau = (w_qq - w_pp) / (2 g)`,
//!    `t = sign(tau) / (|tau| + sqrt(1 + tau^2))` (`t = 1` for `tau = 0`), `c = 1 / sqrt(1 +
//!    t^2)`, `s = t c`, `h = conj(w_pq) / g`; `w_pp -= t g`, `w_qq += t g`, `w_pq = w_qp = 0`;
//!    for each other row `r`: `x = w_rp`, `y = h w_rq`, `w_rp = c x - s y`, `w_rq = s x + c y`
//!    and the conjugates in row `p` and `q`; the vectors get the same column update.
//! 4. The eigenvalues are the diagonal times `2^e`, sorted ascending (a stable insertion
//!    sort; the vector columns move with them).

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, herm_at, prefix_mut, set, set_real};
use crate::types::MAX_DIM;

/// The largest number of Jacobi sweeps.
const MAX_SWEEPS: usize = 64;

/// The eigenvalues of the Hermitian `d x d` matrix `a`, ascending, in `values[..d]`.
///
/// `a` is row-major with `d * d` entries; the method reads its lower triangle and the real
/// part of its diagonal (the module doc gives the method). `work` holds at least `d * d`
/// entries; its content on return is not specified. The error of each eigenvalue is a small
/// multiple of `eps` times the norm of `a`.
///
/// # Usage
///
/// Use it when only the spectrum is needed; for eigenvectors use [`hermitian_eigen`].
/// `d` is in `1..=MAX_DIM`; `a` is a Hermitian `d x d` matrix of finite entries; `values`
/// holds at least `d` numbers (same unit as `a`) and `work` at least `d * d` entries.
/// Common mistakes: the order is ascending, so the largest value is `values[d - 1]`; a
/// matrix that is not Hermitian is rejected, not symmetrized.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"a"` for a length other than
/// `d * d`, a NaN or infinite entry, or a matrix that is not Hermitian; `"values"` or `"work"`
/// for a slice that is too short. [`Error::NoValue`] when the iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, hermitian_eigenvalues};
/// let a = [
///     Complex::new(2.0_f64, 0.0), Complex::new(0.0, -1.0),
///     Complex::new(0.0, 1.0), Complex::new(2.0, 0.0),
/// ];
/// let mut values = [0.0; 2];
/// let mut work = [Complex::zero(); 4];
/// hermitian_eigenvalues(2, &a, &mut values, &mut work)?;
/// assert!((values[0] - 1.0).abs() < 1e-15 && (values[1] - 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`hermitian_eigen`]: the same values with eigenvectors.
/// - [`psd_sqrt`]: the square root of a positive semidefinite matrix.
/// - [`von_neumann_entropy`](crate::entropy::von_neumann_entropy): an entropy of a state's spectrum.
///
/// Other functions call this step for you. When you also need the eigenvectors use
/// [`hermitian_eigen`]. Read more about the method on English Wikipedia:
/// [Jacobi eigenvalue method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # References
///
/// Method: `docs/methods/eigen.md#hermitian_eigenvalues`.
/// Kind: algorithm.
/// Golub and Van Loan: algorithm, locator missing, not read.
/// Gap: Golub and Van Loan not read (read none); the Jacobi method is not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
/// Eigenvalues and eigenvectors use the cyclic complex Jacobi method for a Hermitian matrix.
///
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("values", values.len(), d)?;
    check_room("work", work.len(), d * d)?;
    eigen_lower(d, a, values, None, work)
}

/// The eigenvalues (ascending, in `values[..d]`) and the eigenvectors (column `k` of the
/// row-major `d x d` matrix `vectors` belongs to `values[k]`) of the Hermitian matrix `a`.
///
/// The vectors are orthonormal; the phase of each vector is not specified (it is the phase of
/// the stated method). Arguments and accuracy as [`hermitian_eigenvalues`]; `vectors` holds at
/// least `d * d` entries.
///
/// # Usage
///
/// Use it when eigenvectors are needed; else [`hermitian_eigenvalues`] needs one slice less.
/// `d` is in `1..=MAX_DIM`; `a` is Hermitian `d x d` with finite entries; `values` holds at
/// least `d` numbers, `vectors` and `work` at least `d * d` entries each.
/// Common mistakes: eigenvectors are the columns of `vectors`, not the rows; do not compare
/// them entry by entry, since the phase (and the basis of a degenerate value) is not fixed.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"a"` for a length other than
/// `d * d`, a NaN or infinite entry, or a matrix that is not Hermitian; `"values"`,
/// `"vectors"` or `"work"` for a slice that is too short. [`Error::NoValue`] when the
/// iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, hermitian_eigen};
/// let a = [
///     Complex::new(1.0_f64, 0.0), Complex::new(1.0, 0.0),
///     Complex::new(1.0, 0.0), Complex::new(1.0, 0.0),
/// ];
/// let (mut values, mut vectors, mut work) = ([0.0; 2], [Complex::zero(); 4], [Complex::zero(); 4]);
/// hermitian_eigen(2, &a, &mut values, &mut vectors, &mut work)?;
/// // The eigenvector of the eigenvalue 2 is (1, 1) / sqrt(2), up to a phase.
/// assert!((values[1] - 2.0).abs() < 1e-15);
/// assert!((vectors[1].abs() - vectors[3].abs()).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`hermitian_eigenvalues`]: the values only.
/// - [`psd_sqrt`]: uses this decomposition for a matrix square root.
/// - [`kraus_from_choi`](crate::represent::kraus_from_choi): Kraus operators of a Choi matrix.
///
/// Use it when you want the special directions. [`psd_sqrt`] and
/// [`kraus_from_choi`](crate::represent::kraus_from_choi) use the same idea. Read more about the method on
/// English Wikipedia: [Jacobi eigenvalue
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # References
///
/// Method: `docs/methods/eigen.md#hermitian_eigen`.
/// Kind: algorithm.
/// Golub and Van Loan: algorithm, locator missing, not read.
/// Gap: Golub and Van Loan not read (read none); the Jacobi method is not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn hermitian_eigen<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("values", values.len(), d)?;
    check_room("vectors", vectors.len(), d * d)?;
    check_room("work", work.len(), d * d)?;
    eigen_lower(d, a, values, Some(vectors), work)
}

/// The square root `R` of the positive semidefinite matrix `a`: the Hermitian matrix with
/// `R R = a` and no negative eigenvalue, in `out[..d * d]` (row-major).
///
/// Method: the eigen decomposition `a = V diag(lambda) V^dagger` (module doc), then
/// `R_ij = sum_k mu_k v_ik conj(v_jk)` (`k` ascending) with `mu_k = sqrt(lambda_k)` for
/// `lambda_k > c` and `mu_k = 0` else, where `c` is the cutoff `8 d eps max |lambda|` (design
/// point C7). `work` holds at least `2 d * d` entries.
///
/// # Usage
///
/// Use it for the matrix square root of a positive semidefinite matrix such as a state; for
/// the spectrum itself use [`hermitian_eigen`]. `d` is in `1..=MAX_DIM`; `a` is Hermitian
/// `d x d` with finite entries; `out` holds `d * d` entries, `work` at least `2 d * d`.
/// Eigenvalues of modulus at most the cutoff `c` count as 0.
/// Common mistakes: this is not the entry-wise square root; `work` needs twice `d * d`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"a"` for a length other than
/// `d * d`, a NaN or infinite entry, a matrix that is not Hermitian, or an eigenvalue below
/// `-c` (not positive semidefinite); `"out"` or `"work"` for a slice that is too short.
/// [`Error::NoValue`] when the iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, psd_sqrt};
/// let a = [
///     Complex::new(4.0_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::new(9.0, 0.0),
/// ];
/// let (mut out, mut work) = ([Complex::zero(); 4], [Complex::zero(); 8]);
/// psd_sqrt(2, &a, &mut out, &mut work)?;
/// assert!((out[0].re - 2.0).abs() < 1e-15 && (out[3].re - 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`hermitian_eigen`]: the decomposition behind the square root.
/// - [`hermitian_eigenvalues`]: the values only, to check positivity yourself.
/// - [`fidelity`](crate::distance::fidelity): uses the square root of a state.
///
/// It is a step inside [`fidelity`](crate::distance::fidelity). Use
/// [`hermitian_eigen`] when you need the pieces. Read more about the method
/// on English Wikipedia: [matrix square
/// root](https://en.wikipedia.org/wiki/Square_root_of_a_matrix).
///
/// # References
///
/// Method: `docs/methods/eigen.md#psd_sqrt`.
/// Kind: algorithm.
/// Golub and Van Loan: algorithm, locator missing, not read.
/// Gap: Golub and Van Loan not read (read none); the Jacobi method is not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn psd_sqrt<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("out", out.len(), d * d)?;
    check_room("work", work.len(), 2 * d * d)?;
    let (copy, vectors) = work.split_at_mut(d * d);
    let mut buf = [T::ZERO; MAX_DIM];
    let values = prefix_mut("d", &mut buf, d)?;
    eigen_lower(d, a, values, Some(vectors), copy)?;
    let top = values.iter().fold(T::ZERO, |m, v| m.max(v.abs()));
    let c = cutoff(d, top);
    for v in values.iter_mut() {
        if *v < -c {
            return Err(invalid("a", "has a negative eigenvalue"));
        }
        *v = if *v > c { v.sqrt() } else { T::ZERO };
    }
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                let t = get(vectors, i * d + k) * get(vectors, j * d + k).conj();
                s = s + t.scale(get_real(values, k));
            }
            set(out, i * d + j, s);
        }
    }
    Ok(())
}

/// The cutoff `8 d eps top` (design point C7): an eigenvalue of a positive semidefinite
/// matrix of dimension `d` with modulus at most this (`top` = the largest modulus) counts as
/// 0; one below its negative is an error.
pub(crate) fn cutoff<T: Float>(d: usize, top: T) -> T {
    T::from_usize(8 * d) * T::EPSILON * top
}

/// The eigen decomposition of the Hermitian matrix of the lower triangle of `a` (no input
/// check: the caller checked the lengths, `values` has `d` entries, `vectors` and `work`
/// `d * d`). The module doc states the method.
pub(crate) fn eigen_lower<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    mut vectors: Option<&mut [Complex<T>]>,
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let mut m = T::ZERO;
    for i in 0..d {
        for j in 0..=i {
            let z = get(a, i * d + j);
            m = m.max(z.re.abs()).max(z.im.abs());
        }
    }
    if let Some(v) = vectors.as_deref_mut() {
        for i in 0..d {
            for j in 0..d {
                let one = if i == j {
                    Complex::one()
                } else {
                    Complex::zero()
                };
                set(v, i * d + j, one);
            }
        }
    }
    // m is finite: the entries are checked first.
    if m <= T::ZERO {
        for i in 0..d {
            set_real(values, i, T::ZERO);
        }
        return Ok(());
    }
    let e = m.exponent();
    for i in 0..d {
        for j in 0..d {
            let z = herm_at(a, d, i, j);
            set(
                work,
                i * d + j,
                Complex::new(z.re.scale_pow2(-e), z.im.scale_pow2(-e)),
            );
        }
    }
    iterate(d, work, vectors.as_deref_mut())?;
    for i in 0..d {
        set_real(values, i, get(work, i * d + i).re.scale_pow2(e));
    }
    sort(d, values, vectors);
    Ok(())
}

/// The Jacobi sweeps until the off-diagonal part is negligible (step 3 of the module doc).
fn iterate<T: Float>(
    d: usize,
    w: &mut [Complex<T>],
    mut vectors: Option<&mut [Complex<T>]>,
) -> Result<(), Error> {
    let fro2 = w.iter().fold(T::ZERO, |s, z| s + z.norm_sqr());
    let tol = T::EPSILON * T::EPSILON * fro2;
    let mut sweep = 0;
    loop {
        let mut off2 = T::ZERO;
        for i in 0..d {
            for j in 0..d {
                if i != j {
                    off2 = off2 + get(w, i * d + j).norm_sqr();
                }
            }
        }
        if off2 <= tol {
            return Ok(());
        }
        if sweep == MAX_SWEEPS {
            return Err(Error::NoValue {
                reason: "the Jacobi iteration did not converge",
            });
        }
        for p in 0..d {
            for q in p + 1..d {
                rotate(d, w, vectors.as_deref_mut(), p, q);
            }
        }
        sweep += 1;
    }
}

/// One Jacobi rotation in the plane `(p, q)` (step 3 of the module doc).
fn rotate<T: Float>(
    d: usize,
    w: &mut [Complex<T>],
    vectors: Option<&mut [Complex<T>]>,
    p: usize,
    q: usize,
) {
    let apq = get(w, p * d + q);
    let g = apq.abs();
    if g <= T::ZERO {
        return;
    }
    let (app, aqq) = (get(w, p * d + p).re, get(w, q * d + q).re);
    let tau = (aqq - app) / (g + g);
    let mut t = T::ONE / (tau.abs() + (T::ONE + tau * tau).sqrt());
    if tau < T::ZERO {
        t = -t;
    }
    let c = T::ONE / (T::ONE + t * t).sqrt();
    let s = t * c;
    let h = Complex::new(apq.re / g, -(apq.im / g));
    let tg = t * g;
    for r in 0..d {
        if r == p || r == q {
            continue;
        }
        let x = get(w, r * d + p);
        let y = h * get(w, r * d + q);
        let xn = x.scale(c) - y.scale(s);
        let yn = x.scale(s) + y.scale(c);
        set(w, r * d + p, xn);
        set(w, r * d + q, yn);
        set(w, p * d + r, xn.conj());
        set(w, q * d + r, yn.conj());
    }
    set(w, p * d + p, Complex::real(app - tg));
    set(w, q * d + q, Complex::real(aqq + tg));
    set(w, p * d + q, Complex::zero());
    set(w, q * d + p, Complex::zero());
    if let Some(v) = vectors {
        for r in 0..d {
            let x = get(v, r * d + p);
            let y = h * get(v, r * d + q);
            set(v, r * d + p, x.scale(c) - y.scale(s));
            set(v, r * d + q, x.scale(s) + y.scale(c));
        }
    }
}

/// Sorts the values ascending (stable insertion sort) and moves the vector columns with them.
fn sort<T: Float>(d: usize, values: &mut [T], mut vectors: Option<&mut [Complex<T>]>) {
    for i in 1..d {
        let mut j = i;
        while j > 0 && get_real(values, j - 1) > get_real(values, j) {
            values.swap(j - 1, j);
            if let Some(v) = vectors.as_deref_mut() {
                for r in 0..d {
                    let x = get(v, r * d + j - 1);
                    set(v, r * d + j - 1, get(v, r * d + j));
                    set(v, r * d + j, x);
                }
            }
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cutoff, eigen_lower, hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    /// The tolerance is `eps^2 * fro2`, so it shrinks with the matrix. For `[[0, t], [t, 0]]`
    /// with `t = 2^-100` (`fro2 = 2^-199`) one rotation is needed: it gives `diag(-t, t)`
    /// exactly. A tolerance of `eps^2 / fro2 = 2^95` would accept the input unrotated.
    #[test]
    fn iterate_tolerance_scales_with_a_small_matrix() {
        let t = libm::ldexp(1.0, -100);
        let mut w = [c(0.0, 0.0), c(t, 0.0), c(t, 0.0), c(0.0, 0.0)];
        assert!(super::iterate(2, &mut w, None).is_ok());
        assert_eq!(w[1].re.to_bits(), 0.0_f64.to_bits());
        assert_eq!(w[2].re.to_bits(), 0.0_f64.to_bits());
        assert_eq!(w[0].re.to_bits(), (-t).to_bits());
        assert_eq!(w[3].re.to_bits(), t.to_bits());
    }

    /// A NaN entry never meets the tolerance (`NaN <= tol` is false), so the sweep count must
    /// grow until it reaches `MAX_SWEEPS` and the call returns `NoValue` instead of looping.
    #[test]
    fn iterate_stops_after_max_sweeps() {
        let mut w = [c(f64::NAN, 0.0), c(1.0, 0.0), c(1.0, 0.0), c(0.0, 0.0)];
        assert!(matches!(
            super::iterate(2, &mut w, None),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn cutoff_is_eight_d_eps_top() {
        // 8 * 3 = 24 is a power-of-two multiple only after the product, so compare the bits.
        let want = 24.0 * f64::EPSILON * 2.0;
        assert_eq!(cutoff(3, 2.0_f64).to_bits(), want.to_bits());
    }

    #[test]
    fn two_by_two() {
        let a = [c(2.0, 0.0), c(0.0, -1.0), c(0.0, 1.0), c(2.0, 0.0)];
        let (mut vals, mut vecs, mut work) = ([0.0; 2], [c(0.0, 0.0); 4], [c(0.0, 0.0); 4]);
        hermitian_eigen(2, &a, &mut vals, &mut vecs, &mut work).unwrap();
        assert!(Float::abs(vals[0] - 1.0) < 1e-15 && Float::abs(vals[1] - 3.0) < 1e-15);
        // A v = lambda v for each column.
        for k in 0..2 {
            for i in 0..2 {
                let av = a[i * 2] * vecs[k] + a[i * 2 + 1] * vecs[2 + k];
                let lv = vecs[i * 2 + k].scale(vals[k]);
                assert!((av - lv).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn zero_diagonal_and_one_by_one() {
        let mut vals = [9.0_f32; 3];
        let mut work = [Complex::zero(); 9];
        hermitian_eigenvalues(3, &[Complex::zero(); 9], &mut vals, &mut work).unwrap();
        assert!(vals.iter().all(|v| Float::abs(*v) <= 0.0));
        let diag = [c(3.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-1.0, 0.0)];
        let mut v2 = [0.0; 2];
        let mut w2 = [c(0.0, 0.0); 4];
        hermitian_eigenvalues(2, &diag, &mut v2, &mut w2).unwrap();
        assert!(v2[0].to_bits() == (-1.0_f64).to_bits() && v2[1].to_bits() == 3.0_f64.to_bits());
        let mut v1 = [0.0; 1];
        hermitian_eigenvalues(1, &[c(-2.5, 0.0)], &mut v1, &mut w2).unwrap();
        assert_eq!(v1[0].to_bits(), (-2.5_f64).to_bits());
    }

    #[test]
    fn sqrt_and_cutoff() {
        let a = [c(0.5, 0.0), c(0.5, 0.0), c(0.5, 0.0), c(0.5, 0.0)];
        let (mut out, mut work) = ([c(0.0, 0.0); 4], [c(0.0, 0.0); 8]);
        psd_sqrt(2, &a, &mut out, &mut work).unwrap();
        for (o, x) in out.iter().zip(a.iter()) {
            assert!((*o - *x).abs() < 1e-15);
        }
        assert!(cutoff(2, 1.0_f64) > 0.0 && cutoff(2, 0.0_f64) <= 0.0);
        let neg = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-0.0625, 0.0)];
        assert!(matches!(
            psd_sqrt(2, &neg, &mut out, &mut work),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }

    #[test]
    fn input_checks() {
        let a = [c(1.0, 0.0); 4];
        let mut vals = [0.0; 2];
        let mut work = [c(0.0, 0.0); 4];
        let mut short = [c(0.0, 0.0); 3];
        assert!(matches!(
            hermitian_eigenvalues(0, &a, &mut vals, &mut work),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            hermitian_eigenvalues(2, &a, &mut vals[..1], &mut work),
            Err(Error::InvalidInput { name: "values", .. })
        ));
        assert!(matches!(
            hermitian_eigenvalues(2, &a, &mut vals, &mut short),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        let mut vecs = [c(0.0, 0.0); 3];
        assert!(matches!(
            hermitian_eigen(2, &a, &mut vals, &mut vecs, &mut work),
            Err(Error::InvalidInput {
                name: "vectors",
                ..
            })
        ));
        let mut out = [c(0.0, 0.0); 4];
        assert!(matches!(
            psd_sqrt(2, &a, &mut out, &mut work),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        let mut w8 = [c(0.0, 0.0); 8];
        assert!(matches!(
            psd_sqrt(2, &a, &mut out[..3], &mut w8),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        // The crate-internal entry reads the lower triangle only.
        let lower_only = [c(1.0, 0.0), c(7.0, 7.0), c(0.0, 0.0), c(2.0, 0.0)];
        eigen_lower(2, &lower_only, &mut vals, None, &mut work).unwrap();
        assert!(vals[0].to_bits() == 1.0_f64.to_bits() && vals[1].to_bits() == 2.0_f64.to_bits());
    }
}
