//! Tests of the Hermitian eigen decomposition and the square root (seed): the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use common::Table;
use ricemath_qinfo::eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
use ricemath_qinfo::{Complex, Error, Float};

fn eigenvalues<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = i[0];
    let mut values = vec![T::ZERO; d];
    let mut work = common::zeros(d * d);
    hermitian_eigenvalues(d, &common::cm(a), &mut values, &mut work)?;
    Ok(values)
}

fn eigen<T: Float>(i: &[usize], a: &[T]) -> Result<(Vec<T>, Vec<Complex<T>>), Error> {
    let d = i[0];
    let mut values = vec![T::ZERO; d];
    let mut vectors = common::zeros(d * d);
    let mut work = common::zeros(d * d);
    hermitian_eigen(d, &common::cm(a), &mut values, &mut vectors, &mut work)?;
    Ok((values, vectors))
}

fn sqrt<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = i[0];
    let mut out = common::zeros(d * d);
    let mut work = common::zeros(2 * d * d);
    psd_sqrt(d, &common::cm(a), &mut out, &mut work)?;
    Ok(common::flat(&out))
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let a = common::replay::<T, _>("hermitian_eigenvalues", |_, i, a| eigenvalues(i, a));
    let b = common::replay::<T, _>("hermitian_eigen", |_, i, a| eigen(i, a).map(|e| e.0));
    let c = common::replay::<T, _>("psd_sqrt", |_, i, a| sqrt(i, a));
    [
        (a.rows, a.error_rows),
        (b.rows, b.error_rows),
        (c.rows, c.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(24, 4), (24, 4), (16, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(24, 4), (24, 4), (16, 3)]);
}

/// Route P: for every value row of `hermitian_eigen`, `|A v - lambda v| <= 64 d eps |A|` and
/// `|V^dagger V - I| <= 64 d eps` (entries), and the sum of the eigenvalues is the trace.
fn vectors_are_eigenvectors<T: Float>() {
    let t = Table::read::<T>();
    let (f, e, ci, ca) = (
        t.col("function"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let mut checked = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| r[f] == "hermitian_eigen" && r[e] == "-")
    {
        let i = common::sizes(&r[ci]);
        let a = common::args::<T>(&r[ca]);
        let m = common::cm(&a);
        let d = i[0];
        let (values, v) = eigen(&i, &a).unwrap();
        let norm = m
            .iter()
            .map(|z| z.abs().to_f64().powi(2))
            .sum::<f64>()
            .sqrt();
        let tol = 64.0 * common::eps::<T>() * <f64 as Float>::from_usize(d);
        let mut trace = 0.0;
        for k in 0..d {
            trace += values[k].to_f64() - m[k * d + k].re.to_f64();
            for row in 0..d {
                let mut av = Complex::zero();
                for c in 0..d {
                    av = av + m[row * d + c] * v[c * d + k];
                }
                let res = (av - v[row * d + k].scale(values[k])).abs().to_f64();
                // The bound has a floor of 64 d times the smallest normal number of T: A v of a
                // matrix near the bottom of the range has rounding errors at that level.
                let floor = tol * T::MIN_POSITIVE.to_f64();
                assert!(res <= tol * norm + floor, "{}: A v - l v = {res}", r[ci]);
            }
            for l in 0..d {
                let mut ip = Complex::zero();
                for row in 0..d {
                    ip = ip + v[row * d + k].conj() * v[row * d + l];
                }
                let want = if k == l { 1.0 } else { 0.0 };
                assert!((ip.re.to_f64() - want).abs() <= tol && ip.im.to_f64().abs() <= tol);
            }
        }
        assert!(trace.abs() <= tol * norm.max(1e-300) * 4.0, "trace {trace}");
        checked += 1;
    }
    assert_eq!(checked, 20);
}

#[test]
fn vectors_are_eigenvectors_f64() {
    vectors_are_eigenvectors::<f64>();
}

#[test]
fn vectors_are_eigenvectors_f32() {
    vectors_are_eigenvectors::<f32>();
}

/// Route P: the square root times itself gives the matrix back (generic states), and f32
/// agrees with f64.
#[test]
fn square_root_squares_back() {
    let rho = [
        Complex::new(0.5_f64, 0.0),
        Complex::new(0.125, -0.25),
        Complex::new(0.125, 0.25),
        Complex::new(0.5, 0.0),
    ];
    let mut s = [Complex::zero(); 4];
    let mut w = [Complex::zero(); 8];
    psd_sqrt(2, &rho, &mut s, &mut w).unwrap();
    for i in 0..2 {
        for j in 0..2 {
            let ss = s[i * 2] * s[j] + s[i * 2 + 1] * s[2 + j];
            assert!((ss - rho[i * 2 + j]).abs() < 1e-15);
        }
    }
    let rho32: Vec<Complex<f32>> = rho
        .iter()
        .map(|z| Complex::new(Float::from_f64(z.re), Float::from_f64(z.im)))
        .collect();
    let mut s32 = [Complex::zero(); 4];
    let mut w32 = [Complex::zero(); 8];
    psd_sqrt(2, &rho32, &mut s32, &mut w32).unwrap();
    for (a, b) in s32.iter().zip(s.iter()) {
        let (re, im): (f32, f32) = (Float::from_f64(b.re), Float::from_f64(b.im));
        assert!(common::close(a.re, re, 16.0) && common::close(a.im, im, 16.0));
    }
}

/// The input checks come first, in the order of the arguments, and a matrix of the largest
/// dimension works.
#[test]
fn checks_and_the_largest_dimension() {
    let d = ricemath_qinfo::MAX_DIM;
    let mut a = vec![Complex::<f64>::zero(); d * d];
    for k in 0..d {
        a[k * d + k] = Complex::real(Float::from_usize(k));
        if k > 0 {
            a[k * d + k - 1] = Complex::new(0.5, 0.25);
            a[(k - 1) * d + k] = Complex::new(0.5, -0.25);
        }
    }
    let mut values = vec![0.0; d];
    let mut work = common::zeros(d * d);
    hermitian_eigenvalues(d, &a, &mut values, &mut work).unwrap();
    let trace: f64 = values.iter().sum();
    // Trace bound: d rounded eigenvalues are summed after Jacobi rotations. Use the
    // fixture floor k = 32 with the trace as scale and d accumulation steps.
    let expected_trace = <f64 as Float>::from_usize(d * (d - 1) / 2);
    let trace_bound = 32.0 * f64::EPSILON * <f64 as Float>::from_usize(d) * expected_trace;
    assert!((trace - expected_trace).abs() <= trace_bound);
    assert!(values.windows(2).all(|w| w[0] <= w[1]));
    let too_big = vec![Complex::<f64>::zero(); (d + 1) * (d + 1)];
    assert!(matches!(
        hermitian_eigenvalues(d + 1, &too_big, &mut values, &mut work),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        psd_sqrt(
            2,
            &[Complex::new(f64::NAN, 0.0); 4],
            &mut work,
            &mut [Complex::zero(); 1]
        ),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}
