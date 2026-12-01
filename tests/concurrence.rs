//! Replay routes O and X and route P properties for two-qubit entanglement.
#[cfg(test)]
mod common;

use ricemath_qinfo::concurrence::{concurrence, entanglement_of_formation};
use ricemath_qinfo::{Complex, Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("concurrence", |_, _, a| {
        concurrence(&common::cm(a), &mut common::zeros(64)).map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (19, 3));
    let r = common::replay::<T, _>("entanglement_of_formation", |_, _, a| {
        entanglement_of_formation(&common::cm(a), &mut common::zeros(64)).map(|x| vec![x])
    });
    assert_eq!((r.rows, r.error_rows), (19, 3));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn werner<T: Float>(p: T) -> [Complex<T>; 16] {
    let mut rho = [Complex::zero(); 16];
    for i in 0..4 {
        rho[i * 4 + i] = Complex::real((T::ONE - p) / T::from_usize(4));
    }
    rho[5].re = rho[5].re + p * T::HALF;
    rho[10].re = rho[10].re + p * T::HALF;
    rho[6] = Complex::real(-p * T::HALF);
    rho[9] = rho[6];
    rho
}

fn properties<T: Float>() {
    let mut work = [Complex::zero(); 64];
    let mut bell = [Complex::zero(); 16];
    for i in [0, 3, 12, 15] {
        bell[i] = Complex::real(T::HALF);
    }
    let mut product = [Complex::zero(); 16];
    product[0] = Complex::one();
    for (rho, expected) in [(bell, T::ONE), (werner(T::ONE), T::ONE), (product, T::ZERO)] {
        assert!(common::close(
            concurrence(&rho, &mut work).unwrap(),
            expected,
            64.0
        ));
        assert!(common::close(
            entanglement_of_formation(&rho, &mut work).unwrap(),
            expected,
            64.0
        ));
    }
    let mut previous = T::ZERO;
    for p in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let p = T::from_f64(p);
        let rho = werner(p);
        let expected = ((T::from_usize(3) * p - T::ONE) * T::HALF).max(T::ZERO);
        assert!(common::close(
            concurrence(&rho, &mut work).unwrap(),
            expected,
            64.0
        ));
        let e = entanglement_of_formation(&rho, &mut work).unwrap();
        assert!(e >= previous);
        if p > T::HALF {
            assert!(e > previous);
        }
        previous = e;
    }
    // The separability threshold is also checked independently of the replay.
    let edge = werner(T::ONE / T::from_usize(3));
    assert!(common::close(
        concurrence(&edge, &mut work).unwrap(),
        T::ZERO,
        64.0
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
fn precision_agreement() {
    for p in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let rho = werner::<f64>(p);
        let rho32 = rho.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im)));
        let c = concurrence(&rho, &mut common::zeros(64)).unwrap();
        let c32 = concurrence(&rho32, &mut common::zeros(64)).unwrap();
        let e = entanglement_of_formation(&rho, &mut common::zeros(64)).unwrap();
        let e32 = entanglement_of_formation(&rho32, &mut common::zeros(64)).unwrap();
        assert!(common::close(c32, f32::from_f64(c), 256.0));
        assert!(common::close(e32, f32::from_f64(e), 256.0));
    }
}

#[test]
fn input_errors_and_order() {
    let rho = werner::<f64>(0.5);
    for f in [concurrence::<f64>, entanglement_of_formation::<f64>] {
        assert!(matches!(
            f(&rho, &mut common::zeros(63)),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(matches!(
            f(&rho[..15], &mut []),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        let mut invalid = rho;
        invalid[0].re = f64::NAN;
        assert!(matches!(
            f(&invalid, &mut []),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        invalid = rho;
        invalid[0].re = -1.0;
        assert!(matches!(
            f(&invalid, &mut common::zeros(64)),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
}
