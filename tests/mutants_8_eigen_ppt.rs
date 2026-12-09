//! Boundary facts next to the mutants of `src/eigen.rs` and `src/ppt.rs` that are listed as
//! equivalent in `docs/mutants/8-eigen-ppt.md`.

use ricemath_qinfo::{Complex, hermitian_eigen, negativity};

fn real(re: f64) -> Complex<f64> {
    Complex::new(re, 0.0)
}

/// `[[0, 1, 0], [1, 0, 0], [0, 0, 5]]` has equal diagonal entries in the plane `(0, 1)`
/// (`tau = 0`) and one other row. One rotation gives the eigenvalues `-1, 1, 5` exactly, and
/// the eigenvectors of `-1` and `1` stay out of the third coordinate.
#[test]
fn one_rotation_gives_exact_eigenvalues() {
    let mut a = [real(0.0); 9];
    a[1] = real(1.0);
    a[3] = real(1.0);
    a[8] = real(5.0);
    let mut values = [0.0; 3];
    let mut vectors = [real(0.0); 9];
    let mut work = [real(0.0); 9];
    hermitian_eigen(3, &a, &mut values, &mut vectors, &mut work).unwrap();
    for (got, want) in values.iter().zip([-1.0_f64, 1.0, 5.0]) {
        assert_eq!(got.to_bits(), want.to_bits());
    }
    assert_eq!(vectors[6].abs().to_bits(), 0.0_f64.to_bits());
    assert_eq!(vectors[7].abs().to_bits(), 0.0_f64.to_bits());
    assert_eq!(vectors[8].re.to_bits(), 1.0_f64.to_bits());
}

/// The product state `|00><00|` has eigenvalues exactly 0 and 1 after the partial transpose.
/// No eigenvalue is negative, so the negativity is `+0.0`, not `-0.0`.
#[test]
fn negativity_without_negative_eigenvalues_is_positive_zero() {
    let mut rho = [real(0.0); 16];
    rho[0] = real(1.0);
    let mut work = [real(0.0); 32];
    let got = negativity(2, 2, &rho, &mut work).unwrap();
    assert_eq!(got.to_bits(), 0.0_f64.to_bits());
}
