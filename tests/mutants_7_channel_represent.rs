//! Tests for mutants of the operator loops in `apply_kraus` and `ptm_from_kraus`.
//!
//! Both functions leave the last operator product in the caller's workspace. A loop that runs
//! past the last Kraus block reads zeros there: the result is the same, the workspace is not.

use ricemath_qinfo::{Complex, Error, apply_kraus, ptm_from_kraus};

#[test]
fn apply_kraus_leaves_last_operator_times_rho_in_work() -> Result<(), Error> {
    let z = Complex::<f64>::zero();
    let one = Complex::<f64>::one();
    // Two operators, I then X, on rho = |0><0|. The last product X rho is |1><0|.
    let kraus = [one, z, z, one, z, one, one, z];
    let rho = [one, z, z, z];
    let (mut out, mut work) = ([z; 4], [z; 4]);
    apply_kraus(2, &kraus, &rho, &mut out, &mut work)?;
    assert_eq!(work, [z, z, one, z]);
    Ok(())
}

#[test]
fn ptm_from_kraus_leaves_last_operator_product_in_work() -> Result<(), Error> {
    let z = Complex::<f64>::zero();
    let one = Complex::<f64>::one();
    let identity = [one, z, z, one];
    let mut out = [0.0_f64; 16];
    let mut work = [z; 12];
    ptm_from_kraus(1, &identity, &mut out, &mut work)?;
    // The workspace holds the Pauli matrix, then the product K P, then the image, each 2 x 2.
    // For K = I the product is the Pauli matrix itself.
    let pauli: Vec<_> = work.iter().take(4).copied().collect();
    let product: Vec<_> = work.iter().skip(4).take(4).copied().collect();
    assert_eq!(product, pauli);
    // A Pauli matrix is unitary, so its squared Frobenius norm is the dimension.
    let norm: f64 = product.iter().map(|v| v.norm_sqr()).sum();
    assert_eq!(norm.to_bits(), 2.0_f64.to_bits());
    Ok(())
}
