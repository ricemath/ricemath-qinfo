//! Boundary checks for channel and entropy. See docs/mutants/11-bloch-channel.md.
use ricemath_qinfo::Complex;
use ricemath_qinfo::channel::process_fidelity;
use ricemath_qinfo::entropy::relative_entropy;

#[test]
fn process_fidelity_of_identity_sums_both_diagonal_terms() {
    let id = [
        Complex::real(1.0_f64),
        Complex::zero(),
        Complex::zero(),
        Complex::real(1.0),
    ];
    // A sign error in the trace sum would give 0 here.
    assert_eq!(
        process_fidelity(2, &id, &id).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn process_fidelity_of_two_kraus_operators_adds_their_terms() {
    let z = Complex::zero();
    let one = Complex::real(1.0_f64);
    let h = Complex::real(0.5_f64.sqrt());
    let kraus = [h, z, z, h, h, z, z, h];
    let target = [one, z, z, one];
    let f = process_fidelity(2, &kraus, &target).unwrap();
    assert!((f - 1.0).abs() < 1e-15, "got {f}");
}

#[test]
fn relative_entropy_of_equal_non_diagonal_states_is_zero() {
    let rho = [
        Complex::real(0.6_f64),
        Complex::real(0.2),
        Complex::real(0.2),
        Complex::real(0.4),
    ];
    let mut work = [Complex::zero(); 12];
    let s = relative_entropy(2, &rho, &rho, &mut work).unwrap();
    assert!(s.abs() < 1e-12, "got {s}");
}
