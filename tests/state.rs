//! Tests of the density matrix of a ket and of the purity (seed): the replay of every fixture
//! row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::state::{density_from_ket, purity};
use ricemath_qinfo::{Complex, Error, Float};

fn ket<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = i[0];
    let mut out = common::zeros(d * d);
    density_from_ket(d, &common::cm(a), &mut out)?;
    Ok(common::flat(&out))
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("density_from_ket", |_, i, a| ket(i, a));
    let b = common::replay::<T, _>("purity", |_, i, a| {
        purity(i[0], &common::cm(a)).map(|v| vec![v])
    });
    [(a.rows, a.error_rows), (b.rows, b.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(10, 3), (13, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(10, 3), (13, 3)]);
}

/// Route P: the purity of a normalized pure state is 1, of I/d is 1/d; the trace of
/// `density_from_ket` is `|psi|^2`.
#[test]
fn purity_and_trace() {
    let psi = [
        Complex::new(0.5_f64, 0.0),
        Complex::new(0.0, 0.5),
        Complex::new(-0.5, 0.0),
        Complex::new(0.5, 0.0),
    ];
    let mut rho = [Complex::zero(); 16];
    density_from_ket(4, &psi, &mut rho).unwrap();
    assert!(common::close(purity(4, &rho).unwrap(), 1.0, 8.0));
    let trace: f64 = (0..4).map(|k| rho[k * 4 + k].re).sum();
    assert!(common::close(trace, 1.0, 4.0));
    for d in [1_usize, 2, 3, 8] {
        let mut mixed = vec![Complex::<f32>::zero(); d * d];
        for k in 0..d {
            mixed[k * d + k] = Complex::real(1.0 / <f32 as Float>::from_usize(d));
        }
        let want = 1.0 / <f32 as Float>::from_usize(d);
        assert!(common::close(purity(d, &mixed).unwrap(), want, 8.0));
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn errors_name_the_first_bad_argument() {
    assert!(matches!(
        purity(0, &[Complex::new(f64::NAN, 0.0)]),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    let mut out = [Complex::<f64>::zero(); 4];
    assert!(matches!(
        density_from_ket(2, &[Complex::one()], &mut out),
        Err(Error::InvalidInput { name: "ket", .. })
    ));
}
