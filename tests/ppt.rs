//! Tests of the partial transpose, the negativity and the logarithmic negativity: the replay
//! of every fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::ppt::{log_negativity, negativity, partial_transpose};
use ricemath_qinfo::{Complex, Error, Float, Subsystem};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let a = common::replay::<T, _>("partial_transpose", |v, i, a| {
        let (da, db) = (i[0], i[1]);
        let n = da * db;
        let mut out = common::zeros(n * n);
        partial_transpose(da, db, common::subsystem(v), &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    let b = common::replay::<T, _>("negativity", |_, i, a| {
        let (da, db) = (i[0], i[1]);
        let n = da * db;
        let mut work = common::zeros(2 * n * n);
        negativity(da, db, &common::cm(a), &mut work).map(|x| vec![x])
    });
    let c = common::replay::<T, _>("log_negativity", |_, i, a| {
        let (da, db) = (i[0], i[1]);
        let n = da * db;
        let mut work = common::zeros(2 * n * n);
        log_negativity(da, db, &common::cm(a), &mut work).map(|x| vec![x])
    });
    [
        (a.rows, a.error_rows),
        (b.rows, b.error_rows),
        (c.rows, c.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(21, 3), (13, 2), (13, 2)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(21, 3), (13, 2), (13, 2)]);
}

/// Same bits, including the sign of zero (`to_f64` is exact for `f32` and `f64`).
fn same_bits<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(p, q)| {
            p.re.to_f64().to_bits() == q.re.to_f64().to_bits()
                && p.im.to_f64().to_bits() == q.im.to_f64().to_bits()
        })
}

fn bell<T: Float>() -> Vec<Complex<T>> {
    // Two qubits: `n = 4`, so the matrix has `n * n` entries.
    let mut rho = common::zeros(16);
    let h = Complex::real(T::HALF);
    rho[0] = h;
    rho[3] = h;
    rho[12] = h;
    rho[15] = h;
    rho
}

fn product_00<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(16);
    rho[0] = Complex::one();
    rho
}

/// `2 |00><00|`: trace 2, still a product operator.
fn scaled_product<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(16);
    rho[0] = Complex::real(T::TWO);
    rho
}

/// Classical state on `2 x 3` (diagonal, dyadic entries, trace 1).
fn classical_2x3<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(36);
    rho[0] = Complex::real(T::HALF);
    rho[7] = Complex::real(T::from_f64(0.25));
    rho[14] = Complex::real(T::from_f64(0.125));
    rho[21] = Complex::real(T::from_f64(0.125));
    rho
}

fn filled<T: Float>(da: usize, db: usize) -> Vec<Complex<T>> {
    let n = da * db;
    (0..n * n)
        .map(|t| Complex::new(T::from_usize(t + 1), T::from_usize(t)))
        .collect()
}

/// Route P (a), (b): twice is the identity by bits; `T_A rho` is the transpose of `T_B rho`.
fn transpose_properties<T: Float>(da: usize, db: usize, rho: &[Complex<T>]) {
    let n = da * db;
    for which in [Subsystem::A, Subsystem::B] {
        let mut once = common::zeros(n * n);
        let mut twice = common::zeros(n * n);
        partial_transpose(da, db, which, rho, &mut once).unwrap();
        partial_transpose(da, db, which, &once, &mut twice).unwrap();
        assert!(same_bits(&twice, rho), "twice {which:?} {da}x{db}");
    }
    let mut on_a = common::zeros(n * n);
    let mut on_b = common::zeros(n * n);
    partial_transpose(da, db, Subsystem::A, rho, &mut on_a).unwrap();
    partial_transpose(da, db, Subsystem::B, rho, &mut on_b).unwrap();
    let mut full = common::zeros(n * n);
    for row in 0..n {
        for col in 0..n {
            full[row * n + col] = on_b[col * n + row];
        }
    }
    assert!(same_bits(&on_a, &full), "T_A vs transpose of T_B {da}x{db}");
}

fn trace<T: Float>(n: usize, rho: &[Complex<T>]) -> T {
    let mut s = T::ZERO;
    for i in 0..n {
        s = s + rho[i * n + i].re;
    }
    s
}

/// Route P (c), (d), (e) for one float type.
fn value_properties<T: Float>() {
    let mut work = common::zeros(32);
    let bell = bell::<T>();
    assert!(common::close(
        negativity(2, 2, &bell, &mut work).unwrap(),
        T::HALF,
        64.0
    ));
    assert!(common::close(
        negativity(2, 2, &product_00::<T>(), &mut work).unwrap(),
        T::ZERO,
        64.0
    ));
    for rho in [bell, product_00::<T>(), scaled_product::<T>()] {
        let n = negativity(2, 2, &rho, &mut work).unwrap();
        let logn = log_negativity(2, 2, &rho, &mut work).unwrap();
        let from_n = (T::TWO * n + trace(4, &rho)).log2();
        assert!(
            common::close(logn, from_n, 64.0),
            "log2(2 N + Tr) {logn} vs {from_n}"
        );
    }
    let wide = classical_2x3::<T>();
    let mut work6 = common::zeros(2 * 36);
    let n = negativity(2, 3, &wide, &mut work6).unwrap();
    let logn = log_negativity(2, 3, &wide, &mut work6).unwrap();
    assert!(common::close(n, T::ZERO, 64.0));
    assert!(common::close(
        logn,
        (T::TWO * n + trace(6, &wide)).log2(),
        64.0
    ));
    let zero = common::zeros(16);
    assert!(matches!(
        log_negativity(2, 2, &zero, &mut work),
        Err(Error::NoValue { .. })
    ));
    assert!(common::close(
        negativity(2, 2, &zero, &mut work).unwrap(),
        T::ZERO,
        0.0
    ));
}

#[test]
fn route_p_f64() {
    transpose_properties(2, 2, &bell::<f64>());
    transpose_properties(2, 2, &filled::<f64>(2, 2));
    transpose_properties(2, 3, &filled::<f64>(2, 3));
    transpose_properties(3, 2, &filled::<f64>(3, 2));
    transpose_properties(1, 1, &[Complex::real(1.0_f64)]);
    let n = ricemath_qinfo::MAX_DIM;
    let mut eye = common::zeros(n * n);
    eye[0] = Complex::real(1.0_f64);
    transpose_properties(n, 1, &eye);
    transpose_properties(1, n, &eye);
    value_properties::<f64>();
    let mut work = common::zeros(2 * n * n);
    assert!(common::close(
        negativity(n, 1, &eye, &mut work).unwrap(),
        0.0,
        64.0
    ));
    assert!(common::close(
        log_negativity(n, 1, &eye, &mut work).unwrap(),
        0.0,
        64.0
    ));
}

#[test]
fn route_p_f32() {
    transpose_properties(2, 2, &bell::<f32>());
    transpose_properties(2, 3, &filled::<f32>(2, 3));
    transpose_properties(1, 4, &filled::<f32>(1, 4));
    value_properties::<f32>();
}

/// Route P (f): `f32` agrees with `f64` within `256 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let mut out64 = common::zeros(36);
    let mut out32 = common::zeros(36);
    let a64 = filled::<f64>(2, 3);
    let a32 = filled::<f32>(2, 3);
    partial_transpose(2, 3, Subsystem::A, &a64, &mut out64).unwrap();
    partial_transpose(2, 3, Subsystem::A, &a32, &mut out32).unwrap();
    for (p, q) in out32.iter().zip(&out64) {
        assert!(common::close(p.re, Float::from_f64(q.re), 256.0));
        assert!(common::close(p.im, Float::from_f64(q.im), 256.0));
    }
    let b64 = bell::<f64>();
    let b32 = bell::<f32>();
    let mut w64 = common::zeros(32);
    let mut w32 = common::zeros(32);
    let n64 = negativity(2, 2, &b64, &mut w64).unwrap();
    let n32 = negativity(2, 2, &b32, &mut w32).unwrap();
    assert!(common::close(n32, Float::from_f64(n64), 256.0));
    let e64 = log_negativity(2, 2, &b64, &mut w64).unwrap();
    let e32 = log_negativity(2, 2, &b32, &mut w32).unwrap();
    assert!(common::close(e32, Float::from_f64(e64), 256.0));
    let wide64 = classical_2x3::<f64>();
    let wide32 = classical_2x3::<f32>();
    let mut slot64 = common::zeros(72);
    let mut slot32 = common::zeros(72);
    let neg_wide64 = negativity(2, 3, &wide64, &mut slot64).unwrap();
    let neg_wide32 = negativity(2, 3, &wide32, &mut slot32).unwrap();
    assert!(common::close(
        neg_wide32,
        Float::from_f64(neg_wide64),
        256.0
    ));
    let log_wide64 = log_negativity(2, 3, &wide64, &mut slot64).unwrap();
    let log_wide32 = log_negativity(2, 3, &wide32, &mut slot32).unwrap();
    assert!(common::close(
        log_wide32,
        Float::from_f64(log_wide64),
        256.0
    ));
}

/// `partial_transpose` names the first bad argument, in signature order.
#[test]
fn partial_transpose_names_the_first_bad_argument() {
    let nan = [Complex::new(f64::NAN, 0.0); 16];
    let mut out = [Complex::<f64>::zero(); 16];
    assert!(matches!(
        partial_transpose(0, 2, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "da", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 0, Subsystem::B, &nan, &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        partial_transpose(8, 9, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 2, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 2, Subsystem::A, &nan[..15], &mut out),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let rho = product_00::<f64>();
    assert!(matches!(
        partial_transpose(2, 2, Subsystem::B, &rho, &mut out[..3]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

/// `negativity` and `log_negativity` name the first bad argument, in signature order.
#[test]
fn negativity_names_the_first_bad_argument() {
    let nan = [Complex::new(f64::NAN, 0.0); 16];
    let mut work = [Complex::<f64>::zero(); 32];
    assert!(matches!(
        negativity(0, 2, &nan, &mut work),
        Err(Error::InvalidInput { name: "da", .. })
    ));
    assert!(matches!(
        log_negativity(2, 40, &nan, &mut work),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    let mut bad = [Complex::<f64>::zero(); 16];
    bad[0] = Complex::one();
    bad[1] = Complex::one();
    assert!(matches!(
        negativity(2, 2, &bad, &mut work[..1]),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        log_negativity(2, 2, &bad, &mut work[..1]),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        negativity(1, 1, &[Complex::one()], &mut work[..1]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        log_negativity(2, 2, &common::zeros(16), &mut work),
        Err(Error::NoValue { .. })
    ));
}
