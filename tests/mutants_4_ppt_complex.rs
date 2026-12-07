//! Tests that kill mutants of the size check in haar and the cutoff boundary in ppt.
use ricemath_qinfo::haar::haar_unitary;
use ricemath_qinfo::ppt::ccnr_norm;
use ricemath_qinfo::{Complex, Error};

type C = Complex<f64>;

fn diag(values: &[f64]) -> Vec<C> {
    let n = values.len();
    let mut m = vec![C::zero(); n * n];
    for (i, v) in values.iter().enumerate() {
        m[i * n + i] = C::real(*v);
    }
    m
}

/// `out` must hold `d * d` entries: one entry fewer is an input error, not a panic.
#[test]
fn haar_unitary_out_needs_d_times_d_entries() {
    // The columns of the identity, as in the doc example of `haar_unitary`.
    let samples = [1.0_f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let mut short = [C::zero(); 3];
    let r = haar_unitary(2, &samples, &mut short);
    assert!(matches!(r, Err(Error::InvalidInput { name: "out", .. })));
    let mut exact = [C::zero(); 4];
    assert_eq!(haar_unitary(2, &samples, &mut exact), Ok(()));
    assert_eq!(exact, [C::one(), C::zero(), C::zero(), C::one()]);
}

/// A Gram eigenvalue exactly at the cutoff `8 d eps top` adds no singular value.
#[test]
fn ccnr_norm_drops_an_eigenvalue_exactly_at_the_cutoff() {
    // da = 2, db = 3, diagonal rho: the realigned rows (0,0) and (1,1) are (1, 0, 0) and
    // (0, b, b), orthogonal, so the Gram eigenvalues are 1, 2 b^2 = 2^-47 and 0, 0.
    // With d = da^2 = 4 and top = 1 the cutoff is 32 * 2^-52 = 2^-47 exactly.
    let b = 2.0_f64.powi(-24);
    let rho = diag(&[1.0, 0.0, 0.0, 0.0, b, b]);
    let mut work = vec![C::zero(); 36 + 2 * 16];
    let n = ccnr_norm(2, 3, &rho, &mut work).unwrap();
    assert_eq!(n.to_bits(), 1.0_f64.to_bits());
    // Twice the small row puts the eigenvalue above the cutoff: then it counts.
    let rho = diag(&[1.0, 0.0, 0.0, 0.0, 2.0 * b, 2.0 * b]);
    let n = ccnr_norm(2, 3, &rho, &mut work).unwrap();
    assert!(n > 1.0 + 2.0_f64.powi(-23));
}
