//! Entropy fixture replay (routes O and X) and algebraic properties (route P).
#[cfg(test)]
mod common;

use ricemath_qinfo::entropy::{
    relative_entropy, renyi_entropy, shannon_entropy, von_neumann_entropy,
};
use ricemath_qinfo::{Complex, Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("shannon_entropy", |_, _, a| {
        shannon_entropy(a).map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (10, 3));
    let r = common::replay::<T, _>("von_neumann_entropy", |_, i, a| {
        let d = i[0];
        von_neumann_entropy(d, &common::cm(a), &mut common::zeros(d * d)).map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (13, 3));
    let r = common::replay::<T, _>("renyi_entropy", |_, i, a| {
        let d = i[0];
        let (alpha, rho) = common::split(a, 1);
        renyi_entropy(
            d,
            alpha.first().copied().unwrap_or(T::ZERO),
            &common::cm(rho),
            &mut common::zeros(d * d),
        )
        .map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (67, 7));
    let r = common::replay::<T, _>("relative_entropy", |_, i, a| {
        let d = i[0];
        let (rho, sigma) = common::split(a, 2 * d * d);
        relative_entropy(
            d,
            &common::cm(rho),
            &common::cm(sigma),
            &mut common::zeros(3 * d * d),
        )
        .map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (10, 4));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn states<T: Float>() -> Vec<Vec<Complex<T>>> {
    [
        [0.75, 0.0, 0.0, 0.25],
        [0.5, 0.25, 0.25, 0.5],
        [0.5, 0.0, 0.0, 0.5],
    ]
    .iter()
    .map(|a| a.iter().map(|x| Complex::real(T::from_f64(*x))).collect())
    .collect()
}

fn properties<T: Float>() {
    for d in [2, 3, 8] {
        let mut pure = common::zeros(d * d);
        // A coherent pure state exercises the eigenvalue cutoff.
        for z in &mut pure {
            *z = Complex::real(T::ONE / T::from_usize(d));
        }
        let mut mixed = common::zeros(d * d);
        for k in 0..d {
            mixed[k * d + k] = Complex::real(T::ONE / T::from_usize(d));
        }
        let mut w = common::zeros(d * d);
        assert!(common::close(
            von_neumann_entropy(d, &pure, &mut w).unwrap(),
            T::ZERO,
            64.0
        ));
        assert!(common::close(
            von_neumann_entropy(d, &mixed, &mut w).unwrap(),
            T::from_usize(d).log2(),
            64.0
        ));
        for alpha in [0.5, 1.0, 2.0, 4.0] {
            assert!(common::close(
                renyi_entropy(d, T::from_f64(alpha), &pure, &mut w).unwrap(),
                T::ZERO,
                64.0
            ));
            assert!(common::close(
                renyi_entropy(d, T::from_f64(alpha), &mixed, &mut w).unwrap(),
                T::from_usize(d).log2(),
                64.0
            ));
        }
    }
    let states = states::<T>();
    let mut w = common::zeros(12);
    for rho in &states[..2] {
        let mut previous = T::INFINITY;
        for alpha in [0.5, 1.0, 2.0, 4.0] {
            let h = renyi_entropy(2, T::from_f64(alpha), rho, &mut w).unwrap();
            assert!(h <= previous + T::from_f64(64.0) * T::EPSILON);
            previous = h;
        }
        let r = renyi_entropy(2, T::ONE, rho, &mut w).unwrap();
        let s = von_neumann_entropy(2, rho, &mut w).unwrap();
        assert_eq!(r.to_f64().to_bits(), s.to_f64().to_bits());
    }
    for (k, rho) in states.iter().enumerate() {
        assert!(common::close(
            relative_entropy(2, rho, rho, &mut w).unwrap(),
            T::ZERO,
            64.0
        ));
        assert!(
            relative_entropy(2, rho, &states[(k + 1) % 3], &mut w).unwrap()
                >= -T::from_f64(64.0) * T::EPSILON
        );
    }
    let zero = [
        Complex::real(T::ONE),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    let one = [
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::real(T::ONE),
    ];
    assert!(matches!(
        relative_entropy(2, &zero, &one, &mut w),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn precision_agrees() {
    let a = states::<f64>();
    let b = states::<f32>();
    let mut w64 = common::zeros(12);
    let mut w32 = common::zeros(12);
    for (i, (rho64, rho32)) in a.iter().zip(&b).enumerate() {
        let pairs = [
            (
                shannon_entropy(&[rho64[0].re, rho64[3].re]).unwrap(),
                shannon_entropy(&[rho32[0].re, rho32[3].re]).unwrap(),
            ),
            (
                von_neumann_entropy(2, rho64, &mut w64).unwrap(),
                von_neumann_entropy(2, rho32, &mut w32).unwrap(),
            ),
            (
                relative_entropy(2, rho64, &a[(i + 1) % 3], &mut w64).unwrap(),
                relative_entropy(2, rho32, &b[(i + 1) % 3], &mut w32).unwrap(),
            ),
        ];
        for (x, y) in pairs {
            assert!(common::close(Float::from_f64(x), y, 256.0));
        }
        for alpha in [0.5, 1.0, 2.0, 4.0] {
            let x = renyi_entropy(2, alpha, rho64, &mut w64).unwrap();
            let y = renyi_entropy(2, Float::from_f64(alpha), rho32, &mut w32).unwrap();
            assert!(common::close(Float::from_f64(x), y, 256.0));
        }
    }
}
