//! Tests of the partial transpose, the negativity and the logarithmic negativity: the replay
//! of every fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::ppt::{log_negativity, negativity, partial_transpose};
use ricemath_qinfo::{Complex, Error, Float, Subsystem};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let transposed = common::replay::<T, _>("partial_transpose", |variant, ints, args| {
        let n = ints[0] * ints[1];
        let mut out = common::zeros(n * n);
        partial_transpose(
            ints[0],
            ints[1],
            common::subsystem(variant),
            &common::cm(args),
            &mut out,
        )?;
        Ok(common::flat(&out))
    });
    let neg = common::replay::<T, _>("negativity", |_, ints, args| {
        let n = ints[0] * ints[1];
        let mut work = common::zeros(2 * n * n);
        negativity(ints[0], ints[1], &common::cm(args), &mut work).map(|x| vec![x])
    });
    let logged = common::replay::<T, _>("log_negativity", |_, ints, args| {
        let n = ints[0] * ints[1];
        let mut work = common::zeros(2 * n * n);
        log_negativity(ints[0], ints[1], &common::cm(args), &mut work).map(|x| vec![x])
    });
    [
        (transposed.rows, transposed.error_rows),
        (neg.rows, neg.error_rows),
        (logged.rows, logged.error_rows),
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
fn bits_equal<T: Float>(left: &[Complex<T>], right: &[Complex<T>]) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(p, q)| {
            p.re.to_f64().to_bits() == q.re.to_f64().to_bits()
                && p.im.to_f64().to_bits() == q.im.to_f64().to_bits()
        })
}

fn bell<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(16);
    let half = Complex::real(T::HALF);
    rho[0] = half;
    rho[3] = half;
    rho[12] = half;
    rho[15] = half;
    rho
}

fn product<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(16);
    rho[0] = Complex::one();
    rho
}

fn scaled<T: Float>() -> Vec<Complex<T>> {
    let mut rho = common::zeros(16);
    rho[0] = Complex::real(T::TWO);
    rho
}

fn filled<T: Float>(da: usize, db: usize) -> Vec<Complex<T>> {
    let n = da * db;
    (0..n * n)
        .map(|t| Complex::new(T::from_usize(t + 1), T::from_usize(t)))
        .collect()
}

fn trace_of<T: Float>(n: usize, rho: &[Complex<T>]) -> T {
    (0..n).fold(T::ZERO, |sum, i| sum + rho[i * n + i].re)
}

/// Route P (a), (b): twice is the identity by bits; `T_A` is the transpose of `T_B`.
fn transpose_roundtrip<T: Float>(da: usize, db: usize, rho: &[Complex<T>]) {
    let n = da * db;
    for which in [Subsystem::A, Subsystem::B] {
        let mut step = common::zeros(n * n);
        let mut back = common::zeros(n * n);
        partial_transpose(da, db, which, rho, &mut step).unwrap();
        partial_transpose(da, db, which, &step, &mut back).unwrap();
        assert!(bits_equal(&back, rho), "{which:?} {da} {db}");
    }
    let mut image = common::zeros(n * n);
    partial_transpose(da, db, Subsystem::A, rho, &mut image).unwrap();
    let mut swapped = common::zeros(n * n);
    partial_transpose(da, db, Subsystem::B, rho, &mut swapped).unwrap();
    for row in 0..n {
        for col in 0..n {
            let got = image[row * n + col];
            let expect = swapped[col * n + row];
            assert_eq!(got.re.to_f64().to_bits(), expect.re.to_f64().to_bits());
            assert_eq!(got.im.to_f64().to_bits(), expect.im.to_f64().to_bits());
        }
    }
}

/// Route P (c), (d), (e).
fn value_properties<T: Float>() {
    let mut work = common::zeros(32);
    let state = bell::<T>();
    let separable = product::<T>();
    assert!(common::close(
        negativity(2, 2, &state, &mut work).unwrap(),
        T::HALF,
        64.0
    ));
    assert!(common::close(
        negativity(2, 2, &separable, &mut work).unwrap(),
        T::ZERO,
        64.0
    ));
    let grown = scaled::<T>();
    for rho in [&state[..], &separable[..], &grown[..]] {
        let amount = negativity(2, 2, rho, &mut work).unwrap();
        let logged = log_negativity(2, 2, rho, &mut work).unwrap();
        let from_amount = (T::TWO * amount + trace_of(4, rho)).log2();
        assert!(common::close(logged, from_amount, 64.0));
    }
    assert!(matches!(
        log_negativity(2, 2, &common::zeros(16), &mut work),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn route_p_f64() {
    transpose_roundtrip(2, 2, &bell::<f64>());
    transpose_roundtrip(2, 3, &filled::<f64>(2, 3));
    transpose_roundtrip(1, 1, &[Complex::real(1.0_f64)]);
    value_properties::<f64>();
}

#[test]
fn route_p_f32() {
    transpose_roundtrip(3, 2, &filled::<f32>(3, 2));
    value_properties::<f32>();
}

fn agrees(sample: f32, reference: f64) {
    assert!(common::close(sample, Float::from_f64(reference), 256.0));
}

/// Route P (f): `f32` agrees with `f64` within `256 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let mut narrow = common::zeros(36);
    let mut wide = common::zeros(36);
    partial_transpose(2, 3, Subsystem::B, &filled::<f32>(2, 3), &mut narrow).unwrap();
    partial_transpose(2, 3, Subsystem::B, &filled::<f64>(2, 3), &mut wide).unwrap();
    for (sample, reference) in narrow.iter().zip(&wide) {
        agrees(sample.re, reference.re);
        agrees(sample.im, reference.im);
    }
    let mut slot = common::zeros(32);
    let mut scratch = common::zeros(32);
    agrees(
        negativity(2, 2, &bell::<f32>(), &mut slot).unwrap(),
        negativity(2, 2, &bell::<f64>(), &mut scratch).unwrap(),
    );
    agrees(
        log_negativity(2, 2, &product::<f32>(), &mut slot).unwrap(),
        log_negativity(2, 2, &product::<f64>(), &mut scratch).unwrap(),
    );
}

/// The first bad argument is named, in signature order.
#[test]
fn names_the_first_bad_argument() {
    let nan = [Complex::new(f64::NAN, 0.0); 16];
    let mut out = [Complex::<f64>::zero(); 16];
    let mut work = [Complex::<f64>::zero(); 32];
    assert!(matches!(
        partial_transpose(0, 2, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "da", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 0, Subsystem::B, &nan, &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        partial_transpose(9, 8, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 2, Subsystem::A, &nan, &mut out),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        partial_transpose(2, 2, Subsystem::B, &product::<f64>(), &mut out[..1]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        negativity(2, 2, &nan, &mut work),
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
