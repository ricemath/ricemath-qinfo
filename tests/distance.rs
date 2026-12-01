//! Tests of the fidelity, the trace distance and the Bures distance: the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::distance::{bures_distance, fidelity, trace_distance};
use ricemath_qinfo::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let fidelity_rows = common::replay::<T, _>("fidelity", |_, i, a| {
        let d = i[0];
        let (rho, sigma) = common::split(a, 2 * d * d);
        let mut work = common::zeros(4 * d * d);
        let x = fidelity(d, &common::cm(rho), &common::cm(sigma), &mut work)?;
        Ok(vec![x])
    });
    let trace_rows = common::replay::<T, _>("trace_distance", |_, i, a| {
        let d = i[0];
        let (rho, sigma) = common::split(a, 2 * d * d);
        let mut work = common::zeros(2 * d * d);
        let x = trace_distance(d, &common::cm(rho), &common::cm(sigma), &mut work)?;
        Ok(vec![x])
    });
    let bures_rows = common::replay::<T, _>("bures_distance", |_, i, a| {
        let d = i[0];
        let (rho, sigma) = common::split(a, 2 * d * d);
        let mut work = common::zeros(4 * d * d);
        let x = bures_distance(d, &common::cm(rho), &common::cm(sigma), &mut work)?;
        Ok(vec![x])
    });
    [
        (fidelity_rows.rows, fidelity_rows.error_rows),
        (trace_rows.rows, trace_rows.error_rows),
        (bures_rows.rows, bures_rows.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(15, 4), (14, 3), (13, 2)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(15, 4), (14, 3), (13, 2)]);
}

fn real(re: f64) -> Complex<f64> {
    Complex::real(re)
}

fn z() -> Complex<f64> {
    Complex::zero()
}

/// `|0><0|` and `|1><1|` of a qubit.
fn ket0() -> [Complex<f64>; 4] {
    [real(1.0), z(), z(), z()]
}

fn ket1() -> [Complex<f64>; 4] {
    [z(), z(), z(), real(1.0)]
}

/// `|+><+|`.
fn ket_plus() -> [Complex<f64>; 4] {
    [real(0.5), real(0.5), real(0.5), real(0.5)]
}

fn mixed_qubit() -> [Complex<f64>; 4] {
    [real(0.5), z(), z(), real(0.5)]
}

fn bell() -> [Complex<f64>; 16] {
    let mut rho = [z(); 16];
    rho[0] = real(0.5);
    rho[3] = real(0.5);
    rho[12] = real(0.5);
    rho[15] = real(0.5);
    rho
}

fn diag2(a: f64, b: f64) -> [Complex<f64>; 4] {
    [real(a), z(), z(), real(b)]
}

fn distances(d: usize, rho: &[Complex<f64>], sigma: &[Complex<f64>]) -> (f64, f64, f64) {
    let mut work = vec![z(); 4 * d * d];
    let f = fidelity(d, rho, sigma, &mut work).unwrap();
    let t = trace_distance(d, rho, sigma, &mut work[..2 * d * d]).unwrap();
    let b = bures_distance(d, rho, sigma, &mut work).unwrap();
    (f, t, b)
}

fn trace_of(d: usize, rho: &[Complex<f64>]) -> f64 {
    (0..d).map(|i| rho[i * d + i].re).sum()
}

/// Route P: `F(rho, rho)` is `(Tr rho)^2` and `T(rho, rho)` is 0.
#[test]
fn fidelity_of_a_matrix_with_itself() {
    let qubit = diag2(0.7, 0.3);
    let scaled = diag2(2.0, 2.0);
    let cases: [&[Complex<f64>]; 3] = [&ket0(), &qubit, &scaled];
    let dims = [2_usize, 2, 2];
    for (d, rho) in dims.into_iter().zip(cases) {
        let (f, t, _) = distances(d, rho, rho);
        let tr = trace_of(d, rho);
        assert!(common::close(f, tr * tr, 64.0), "F={f} tr={tr}");
        assert!(common::close(t, 0.0, 0.0), "T={t}");
    }
}

/// Route P: fidelity and trace distance are symmetric in the two matrices.
#[test]
fn distances_are_symmetric() {
    let rho = [
        real(0.6),
        Complex::new(0.1, -0.2),
        Complex::new(0.1, 0.2),
        real(0.4),
    ];
    let sigma = [
        real(0.3),
        Complex::new(-0.1, 0.05),
        Complex::new(-0.1, -0.05),
        real(0.7),
    ];
    let (f_ab, t_ab, b_ab) = distances(2, &rho, &sigma);
    let (f_ba, t_ba, b_ba) = distances(2, &sigma, &rho);
    assert!(common::close(f_ab, f_ba, 64.0));
    assert!(common::close(t_ab, t_ba, 64.0));
    assert!(common::close(b_ab, b_ba, 64.0));
}

/// Route P: orthogonal pure states have fidelity 0 and trace distance 1.
#[test]
fn orthogonal_pure_states() {
    let (f, t, b) = distances(2, &ket0(), &ket1());
    assert!(common::close(f, 0.0, 0.0));
    assert!(common::close(t, 1.0, 0.0));
    assert!(common::close(b, f64::sqrt(2.0), 4.0));
    let singlet = {
        let mut rho = [z(); 16];
        rho[5] = real(0.5);
        rho[6] = real(-0.5);
        rho[9] = real(-0.5);
        rho[10] = real(0.5);
        rho
    };
    let (f4, t4, _) = distances(4, &bell(), &singlet);
    assert!(common::close(f4, 0.0, 64.0));
    assert!(common::close(t4, 1.0, 64.0));
}

/// Route P: `1 - sqrt(F) <= T <= sqrt(1 - F)`, plus `64 eps`, for four pairs.
#[test]
fn trace_distance_bounds_fidelity() {
    let mut mixed4 = [z(); 16];
    for i in 0..4 {
        mixed4[i * 4 + i] = real(0.25);
    }
    let pairs: [(&[Complex<f64>], &[Complex<f64>], usize); 4] = [
        (&ket0(), &ket1(), 2),
        (&ket0(), &mixed_qubit(), 2),
        (&ket_plus(), &ket0(), 2),
        (&bell(), &mixed4, 4),
    ];
    let slack = 64.0 * common::eps::<f64>();
    for (rho, sigma, d) in pairs {
        let (f, t, _) = distances(d, rho, sigma);
        let lower = 1.0 - f.sqrt();
        let upper = (1.0 - f).sqrt();
        assert!(t + slack >= lower && t <= upper + slack, "F={f} T={t}");
    }
}

/// Route P: a negative eigenvalue of `rho` is `InvalidInput` named `rho`, not `a`.
#[test]
fn negative_eigenvalue_names_rho() {
    let rho = diag2(1.0, -0.0625);
    let sigma = ket_plus();
    let mut work = [z(); 16];
    assert!(matches!(
        fidelity(2, &rho, &sigma, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        bures_distance(2, &rho, &sigma, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let bad_sigma = diag2(1.0, -0.0625);
    assert!(matches!(
        fidelity(2, &mixed_qubit(), &bad_sigma, &mut work),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}

/// Route P: the same inputs in `f32` agree with `f64` within `256 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let rho = [
        real(0.6),
        Complex::new(0.1, -0.2),
        Complex::new(0.1, 0.2),
        real(0.4),
    ];
    let sigma = ket_plus();
    let (f, t, b) = distances(2, &rho, &sigma);
    let down = |m: &[Complex<f64>]| -> Vec<Complex<f32>> {
        m.iter()
            .map(|c| Complex::new(Float::from_f64(c.re), Float::from_f64(c.im)))
            .collect()
    };
    let rho32 = down(&rho);
    let sigma32 = down(&sigma);
    let mut work = [Complex::<f32>::zero(); 16];
    let f32_f = fidelity(2, &rho32, &sigma32, &mut work).unwrap();
    let f32_t = trace_distance(2, &rho32, &sigma32, &mut work).unwrap();
    let f32_b = bures_distance(2, &rho32, &sigma32, &mut work).unwrap();
    assert!(common::close(f32_f, Float::from_f64(f), 256.0));
    assert!(common::close(f32_t, Float::from_f64(t), 256.0));
    assert!(common::close(f32_b, Float::from_f64(b), 256.0));
    let (f0, t0, _) = distances(2, &ket0(), &ket1());
    let k0 = down(&ket0());
    let k1 = down(&ket1());
    let g = fidelity(2, &k0, &k1, &mut work).unwrap();
    let h = trace_distance(2, &k0, &k1, &mut work).unwrap();
    assert!(common::close(g, Float::from_f64(f0), 256.0));
    assert!(common::close(h, Float::from_f64(t0), 256.0));
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_name_the_first_bad_argument() {
    let rho = ket0();
    let mut work = [z(); 16];
    assert!(matches!(
        fidelity(0, &rho, &rho, &mut work),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    let short = [real(1.0)];
    assert!(matches!(
        fidelity(2, &short, &rho, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let nan = [Complex::new(f64::NAN, 0.0), z(), z(), z()];
    assert!(matches!(
        trace_distance(2, &nan, &rho, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let skewed = [real(1.0), z(), real(0.5), z()];
    assert!(matches!(
        fidelity(2, &rho, &skewed, &mut work),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
    assert!(matches!(
        fidelity(2, &skewed, &skewed, &mut work),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let mut tiny = [z(); 15];
    assert!(matches!(
        fidelity(2, &rho, &rho, &mut tiny),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    let mut tiny_t = [z(); 3];
    assert!(matches!(
        trace_distance(2, &rho, &rho, &mut tiny_t),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        bures_distance(2, &rho, &short, &mut work),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}
