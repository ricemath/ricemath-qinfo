//! Tests of Haar random pure states and unitary matrices: fixture replay (routes O and X)
//! and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::haar::{haar_state, haar_unitary};
use ricemath_qinfo::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let r = common::replay::<T, _>("haar_state", |_, i, a| {
        let d = i[0];
        let mut out = common::zeros(d);
        haar_state(d, a, &mut out)?;
        Ok(common::flat(&out))
    });
    let state = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("haar_unitary", |_, i, a| {
        let d = i[0];
        let mut out = common::zeros(d * d);
        haar_unitary(d, a, &mut out)?;
        Ok(common::flat(&out))
    });
    [state, (r.rows, r.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(7, 3), (8, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(7, 3), (8, 3)]);
}

fn reals<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().copied().map(T::from_f64).collect()
}

/// Three sample sets: dimensions 1, 2 and 8. Every value is exact in `f32` and `f64`.
fn state_samples<T: Float>() -> [Vec<T>; 3] {
    [
        reals(&[3.0, 4.0]),
        reals(&[0.5, -1.5, 2.0, 0.25]),
        reals(&[
            1.0, -2.0, 0.5, 4.0, -3.0, 1.0, 2.0, -1.0, 0.25, -0.5, 3.0, 1.0, -4.0, 0.5, 2.0, -1.0,
        ]),
    ]
}

/// Deterministic samples, none of them zero (exact in `f32` and `f64`).
fn grid<T: Float>(n: usize) -> Vec<T> {
    (0..n)
        .map(|k| {
            let m = T::from_usize((k % 7) + 1);
            if k % 2 == 0 { m } else { -m * T::HALF }
        })
        .collect()
}

/// Strict diagonal dominance keeps these property-test matrices full rank.
fn unitary_samples<T: Float>(d: usize) -> Vec<T> {
    let mut samples = grid::<T>(2 * d * d);
    for i in 0..d {
        let k = 2 * (i * d + i);
        samples[k] = samples[k] + T::from_usize(16 * d);
    }
    samples
}

fn modulus<T: Float>(z: &[Complex<T>]) -> f64 {
    z.iter().map(|c| c.norm_sqr().to_f64()).sum::<f64>().sqrt()
}

fn same_bits<T: Float>(a: T, b: T) -> bool {
    a.to_f64().to_bits() == b.to_f64().to_bits()
}

/// Route P (a): `|psi| = 1` within `16 eps` for three sample sets.
fn state_has_unit_norm<T: Float>() {
    for samples in state_samples::<T>() {
        let d = samples.len() / 2;
        let mut psi = common::zeros(d);
        haar_state(d, &samples, &mut psi).unwrap();
        let err = (modulus(&psi) - 1.0).abs();
        assert!(
            common::within(err, 16.0 * common::eps::<T>()),
            "d={d} |psi|-1 = {err:e}"
        );
    }
}

#[test]
fn state_has_unit_norm_both_types() {
    state_has_unit_norm::<f64>();
    state_has_unit_norm::<f32>();
}

fn column_product<T: Float>(u: &[Complex<T>], d: usize, c: usize, r: usize) -> Complex<T> {
    let mut ip = Complex::zero();
    for i in 0..d {
        ip = ip + u[i * d + c].conj() * u[i * d + r];
    }
    ip
}

/// Route P (b): `U^dagger U = I` within `64 d eps` for `d` = 2, 3, 8.
fn unitary_is_orthonormal<T: Float>() {
    for d in [2_usize, 3, 8] {
        let n = unitary_samples::<T>(d);
        let mut u = common::zeros(d * d);
        haar_unitary(d, &n, &mut u).unwrap();
        // Route P (c): first column agrees with the normalized samples by bits.
        let first: Vec<T> = (0..d)
            .flat_map(|i| [n[2 * i * d], n[2 * i * d + 1]])
            .collect();
        let mut psi = common::zeros(d);
        haar_state(d, &first, &mut psi).unwrap();
        for i in 0..d {
            assert!(same_bits(u[i * d].re, psi[i].re));
            assert!(same_bits(u[i * d].im, psi[i].im));
        }
        let tol = 64.0 * <f64 as Float>::from_usize(d) * common::eps::<T>();
        for c in 0..d {
            for r in 0..d {
                let ip = column_product(&u, d, c, r);
                let want = if c == r { 1.0 } else { 0.0 };
                assert!(
                    common::within((ip.re.to_f64() - want).abs(), tol)
                        && common::within(ip.im.to_f64().abs(), tol),
                    "d={d} ({c},{r}) = {} + {}i",
                    ip.re.to_f64(),
                    ip.im.to_f64()
                );
            }
        }
    }
}

#[test]
fn unitary_is_orthonormal_both_types() {
    unitary_is_orthonormal::<f64>();
    unitary_is_orthonormal::<f32>();
}

/// Route P (d): all-zero samples, and a dependent second column, give [`Error::NoValue`].
fn zero_and_dependent_samples<T: Float>() {
    let mut psi = [Complex::<T>::zero(); 2];
    assert!(matches!(
        haar_state(2, &[T::ZERO; 4], &mut psi),
        Err(Error::NoValue { .. })
    ));
    let mut u = [Complex::<T>::zero(); 4];
    assert!(matches!(
        haar_unitary(2, &[T::ZERO; 8], &mut u),
        Err(Error::NoValue { .. })
    ));
    // Z = [[1, 2], [0, 0]]: the second column is twice the first.
    let dependent = reals::<T>(&[1.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert!(matches!(
        haar_unitary(2, &dependent, &mut u),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_and_dependent_samples_both_types() {
    zero_and_dependent_samples::<f64>();
    zero_and_dependent_samples::<f32>();
}

/// Route P (e): the diagonal of `U^dagger Z` is real and positive for two sample sets.
fn phase_rule<T: Float>() {
    let negative = reals::<T>(&[-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0, 0.0]);
    let generated = unitary_samples::<T>(3);
    for (d, normals) in [(2_usize, negative), (3, generated)] {
        let mut u = common::zeros(d * d);
        haar_unitary(d, &normals, &mut u).unwrap();
        let z = common::cm(&normals);
        let tol = 64.0 * <f64 as Float>::from_usize(d) * common::eps::<T>();
        for j in 0..d {
            let mut rjj = Complex::<T>::zero();
            for i in 0..d {
                rjj = rjj + u[i * d + j].conj() * z[i * d + j];
            }
            assert!(rjj.re > T::ZERO, "d={d} R_{j}{j} = {}", rjj.re.to_f64());
            let scale = rjj.re.to_f64().abs().max(1.0);
            assert!(
                common::within(rjj.im.to_f64().abs(), tol * scale),
                "d={d} im R_{j}{j} = {}",
                rjj.im.to_f64()
            );
        }
    }
}

#[test]
fn phase_rule_both_types() {
    phase_rule::<f64>();
    phase_rule::<f32>();
}

fn agree(y32: &[Complex<f32>], y64: &[Complex<f64>]) {
    for (a, b) in y32.iter().zip(y64) {
        let re: f32 = Float::from_f64(b.re);
        let im: f32 = Float::from_f64(b.im);
        assert!(common::close(a.re, re, 64.0) && common::close(a.im, im, 64.0));
    }
}

/// Route P (f): `f32` agrees with `f64` within `64 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    for samples in state_samples::<f64>() {
        let d = samples.len() / 2;
        let narrow = reals::<f32>(&samples);
        let mut y64 = common::zeros(d);
        let mut y32 = common::zeros(d);
        haar_state(d, &samples, &mut y64).unwrap();
        haar_state(d, &narrow, &mut y32).unwrap();
        agree(&y32, &y64);
    }
    for d in [2_usize, 3, 8] {
        let n64 = unitary_samples::<f64>(d);
        let n32 = unitary_samples::<f32>(d);
        let mut y64 = common::zeros(d * d);
        let mut y32 = common::zeros(d * d);
        haar_unitary(d, &n64, &mut y64).unwrap();
        haar_unitary(d, &n32, &mut y32).unwrap();
        agree(&y32, &y64);
    }
}

fn invalid_name(result: Result<(), Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

/// The checks run in argument order, and dimension `MAX_DIM` is accepted.
#[test]
fn checks_name_the_first_bad_argument() {
    let mut out = [Complex::<f64>::zero(); 4];
    invalid_name(haar_state(0, &[f64::NAN], &mut out), "d");
    invalid_name(
        haar_state(2, &[1.0, f64::NAN, 0.0, 0.0], &mut out),
        "normals",
    );
    invalid_name(haar_state(2, &[1.0, 0.0, 0.0], &mut []), "normals");
    invalid_name(haar_state(1, &[1.0, 0.0], &mut []), "out");
    invalid_name(
        haar_unitary(ricemath_qinfo::MAX_DIM + 1, &[1.0, 0.0], &mut out),
        "d",
    );
    invalid_name(haar_unitary(1, &[f64::INFINITY, 0.0], &mut out), "normals");
    invalid_name(haar_unitary(1, &[1.0], &mut []), "normals");
    invalid_name(haar_unitary(1, &[1.0, 0.0], &mut []), "out");
    let d = ricemath_qinfo::MAX_DIM;
    let n = grid::<f32>(2 * d);
    let mut psi = common::zeros(d);
    haar_state(d, &n, &mut psi).unwrap();
    assert!(common::within(
        (modulus(&psi) - 1.0).abs(),
        64.0 * common::eps::<f32>()
    ));
}
