//! Channel representation fixture replay (routes O and X) and route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::represent::{
    choi_from_kraus, kraus_from_choi, ptm_from_kraus, superoperator_from_kraus,
};
use ricemath_qinfo::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let choi = common::replay::<T, _>("choi_from_kraus", |_, i, a| {
        let d = i[0];
        let mut out = common::zeros(d * d * d * d);
        choi_from_kraus(d, &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    let sop = common::replay::<T, _>("superoperator_from_kraus", |_, i, a| {
        let d = i[0];
        let mut out = common::zeros(d * d * d * d);
        superoperator_from_kraus(d, &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    let ptm = common::replay::<T, _>("ptm_from_kraus", |_, i, a| {
        let n = i[0];
        let d = if n < 8 { 1_usize << n } else { 1 };
        let mut out = vec![T::ZERO; d * d * d * d];
        let mut work = common::zeros(3 * d * d);
        ptm_from_kraus(n, &common::cm(a), &mut out, &mut work)?;
        Ok(out)
    });
    let kraus = common::replay::<T, _>("kraus_from_choi", |_, i, a| {
        let d = i[0];
        let wide = d * d * d * d;
        let mut out = common::zeros(wide);
        let mut work = common::zeros(2 * wide);
        let count = kraus_from_choi(d, &common::cm(a), &mut out, &mut work)?;
        Ok(common::choi_of(d, &out, count))
    });
    [
        (choi.rows, choi.error_rows),
        (sop.rows, sop.error_rows),
        (ptm.rows, ptm.error_rows),
        (kraus.rows, kraus.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(12, 3), (12, 3), (11, 3), (9, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(12, 3), (12, 3), (11, 3), (9, 3)]);
}

fn eye<T: Float>() -> [Complex<T>; 4] {
    let z = Complex::zero();
    [Complex::one(), z, z, Complex::one()]
}

fn pauli_x<T: Float>() -> [Complex<T>; 4] {
    let z = Complex::zero();
    let o = Complex::one();
    [z, o, o, z]
}

fn reset<T: Float>() -> [Complex<T>; 8] {
    let z = Complex::zero();
    let o = Complex::one();
    [o, z, z, z, z, o, z, z]
}

fn cnot<T: Float>() -> [Complex<T>; 16] {
    let mut k = [Complex::zero(); 16];
    k[0] = Complex::one();
    k[5] = Complex::one();
    k[11] = Complex::one();
    k[14] = Complex::one();
    k
}

fn near<T: Float>(a: T, b: T) {
    assert!(common::close(a, b, 64.0));
}

fn choi_round_trip<T: Float>(d: usize, kraus: &[Complex<T>]) {
    let wide = d * d * d * d;
    let mut choi = common::zeros(wide);
    choi_from_kraus(d, kraus, &mut choi).unwrap();
    let mut ops = common::zeros(wide);
    let mut work = common::zeros(2 * wide);
    let count = kraus_from_choi(d, &choi, &mut ops, &mut work).unwrap();
    let mut back = common::zeros(wide);
    choi_from_kraus(d, &ops[..count * d * d], &mut back).unwrap();
    let tol = 64.0 * common::eps::<T>();
    for (got, want) in back.iter().zip(&choi) {
        assert!(common::within((*got - *want).abs().to_f64(), tol));
    }
    let block = d * d;
    let mut trace = T::ZERO;
    for i in 0..block {
        trace = trace + choi[i * block + i].re;
    }
    near(trace, T::from_usize(d));
}

fn ptm_orthogonal<T: Float>(n: usize, kraus: &[Complex<T>]) {
    let d = 1_usize << n;
    let m = d * d;
    let mut out = vec![T::ZERO; m * m];
    let mut work = common::zeros(3 * m);
    ptm_from_kraus(n, kraus, &mut out, &mut work).unwrap();
    near(out[0], T::ONE);
    for i in 0..m {
        for j in 0..m {
            let mut sum = T::ZERO;
            for k in 0..m {
                sum = sum + out[i * m + k] * out[j * m + k];
            }
            near(sum, if i == j { T::ONE } else { T::ZERO });
        }
    }
}

fn properties<T: Float>() {
    choi_round_trip(2, &eye::<T>());
    choi_round_trip(2, &pauli_x::<T>());
    choi_round_trip(2, &reset::<T>());
    ptm_orthogonal(1, &eye::<T>());
    ptm_orthogonal(1, &pauli_x::<T>());
    ptm_orthogonal(2, &cnot::<T>());
    let err = ptm_from_kraus::<T>(4, &[], &mut [], &mut []);
    assert!(matches!(
        err,
        Err(Error::InvalidInput { name: "n_qubits", .. })
    ));
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}

#[test]
fn route_p_f32() {
    properties::<f32>();
}

fn super_is_identity<T: Float>() -> [Complex<T>; 16] {
    let mut out = [Complex::zero(); 16];
    superoperator_from_kraus(2, &eye::<T>(), &mut out).unwrap();
    out
}

#[test]
fn superoperator_of_identity_is_identity_by_bits() {
    for (i, z) in super_is_identity::<f64>().iter().enumerate() {
        let want = if i % 5 == 0 { 1.0_f64 } else { 0.0 };
        assert_eq!(z.re.to_bits(), want.to_bits());
        assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    }
    for (i, z) in super_is_identity::<f32>().iter().enumerate() {
        let want = if i % 5 == 0 { 1.0_f32 } else { 0.0 };
        assert_eq!(z.re.to_bits(), want.to_bits());
        assert_eq!(z.im.to_bits(), 0.0_f32.to_bits());
    }
}

fn pack<T: Float>(kraus: &[Complex<T>]) -> Vec<f64> {
    let mut choi = common::zeros(16);
    choi_from_kraus(2, kraus, &mut choi).unwrap();
    let mut sop = common::zeros(16);
    superoperator_from_kraus(2, kraus, &mut sop).unwrap();
    let mut ptm = vec![T::ZERO; 16];
    let mut work = common::zeros(12);
    ptm_from_kraus(1, kraus, &mut ptm, &mut work).unwrap();
    let mut ops = common::zeros(16);
    let mut eigen = common::zeros(32);
    let count = kraus_from_choi(2, &choi, &mut ops, &mut eigen).unwrap();
    let mut back = common::zeros(16);
    choi_from_kraus(2, &ops[..count * 4], &mut back).unwrap();
    let mut y = common::flat(&choi);
    y.extend(common::flat(&sop));
    y.extend(ptm.iter().copied());
    y.extend(common::flat(&back));
    y.iter().map(Float::to_f64).collect()
}

fn mixed<T: Float>() -> [Complex<T>; 4] {
    [
        Complex::new(T::from_f64(0.3), T::from_f64(-0.1)),
        Complex::new(T::from_f64(0.2), T::ZERO),
        Complex::real(T::from_f64(-0.4)),
        Complex::new(T::from_f64(0.5), T::from_f64(0.25)),
    ]
}

#[test]
fn f32_agrees_with_f64() {
    let wide = pack::<f64>(&mixed::<f64>());
    let narrow = pack::<f32>(&mixed::<f32>());
    for (a, b) in narrow.iter().zip(&wide) {
        assert!(common::close(T32(*a), T32(*b), 256.0), "{a} vs {b}");
    }
}

/// `close` is generic; this newtype picks `f32` so the bound uses f32 epsilon.
struct T32(f64);

impl Float for T32 {
    // Never constructed as a float trait user: only `close` reads epsilon and `to_f64`.
}
