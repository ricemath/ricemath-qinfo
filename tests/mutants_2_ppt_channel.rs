//! Tests that kill mutants of the size checks and cutoff boundaries in ppt, channel, composite, bloch, distance, concurrence.
use ricemath_qinfo::bloch::{density_from_gell_mann, gell_mann_vector};
use ricemath_qinfo::channel::depolarize;
use ricemath_qinfo::composite::{kron, partial_trace, partial_trace_multi, permute_subsystems};
use ricemath_qinfo::concurrence::entanglement_of_formation;
use ricemath_qinfo::distance::{fidelity, hilbert_schmidt_distance};
use ricemath_qinfo::ppt::{ccnr_norm, negativity, partial_transpose};
use ricemath_qinfo::{Complex, Error, Subsystem};

type C = Complex<f64>;

fn zeros(n: usize) -> Vec<C> {
    vec![C::zero(); n]
}

fn diag(values: &[f64]) -> Vec<C> {
    let d = values.len();
    let mut m = zeros(d * d);
    for (i, v) in values.iter().enumerate() {
        m[i * d + i] = C::real(*v);
    }
    m
}

fn is_too_short<X: core::fmt::Debug>(r: Result<X, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn ppt_work_and_out_length_are_exact() {
    let h = 0.5;
    let rho = {
        let mut m = zeros(16);
        for i in [0, 3, 12, 15] {
            m[i] = C::real(h);
        }
        m
    };
    is_too_short(negativity(2, 2, &rho, &mut zeros(31)), "work");
    assert!(negativity(2, 2, &rho, &mut zeros(32)).is_ok());
    is_too_short(
        partial_transpose(2, 2, Subsystem::B, &rho, &mut zeros(15)),
        "out",
    );
    assert!(partial_transpose(2, 2, Subsystem::B, &rho, &mut zeros(16)).is_ok());
}

#[test]
fn bloch_lengths_are_exact_and_output_is_cleared() {
    let rho = diag(&[1.0 / 3.0; 3]);
    is_too_short(gell_mann_vector(3, &rho, &mut [0.0; 7]), "out");
    assert!(gell_mann_vector(3, &rho, &mut [0.0; 8]).is_ok());
    is_too_short(density_from_gell_mann(3, &[0.0; 8], &mut zeros(8)), "out");
    // A dirty output buffer is cleared over d*d entries.
    let mut out = vec![C::real(7.0); 16];
    density_from_gell_mann(4, &[0.0; 15], &mut out).unwrap();
    for (k, v) in out.iter().enumerate() {
        let expect: f64 = if k % 5 == 0 { 0.25 } else { 0.0 };
        assert_eq!(v.re.to_bits(), expect.to_bits());
        assert_eq!(v.im.abs().to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn channel_and_composite_output_lengths_are_exact() {
    let rho3 = diag(&[1.0 / 3.0; 3]);
    is_too_short(depolarize(3, 0.5, &rho3, &mut zeros(8)), "out");
    assert!(depolarize(3, 0.5, &rho3, &mut zeros(9)).is_ok());

    let a = diag(&[1.0, 0.0]);
    is_too_short(kron(2, &a, 2, &a, &mut zeros(15)), "out");
    assert!(kron(2, &a, 2, &a, &mut zeros(16)).is_ok());

    let rho4 = diag(&[0.25; 4]);
    is_too_short(
        partial_trace(2, 2, Subsystem::A, &rho4, &mut zeros(3)),
        "out",
    );
    assert!(partial_trace(2, 2, Subsystem::A, &rho4, &mut zeros(4)).is_ok());

    let rho6 = diag(&[1.0 / 6.0; 6]);
    let keep = [true, false];
    is_too_short(
        partial_trace_multi(&[3, 2], &keep, &rho6, &mut zeros(8)),
        "out",
    );
    assert_eq!(
        partial_trace_multi(&[3, 2], &keep, &rho6, &mut zeros(9)),
        Ok(3)
    );

    let rho8 = diag(&[0.125; 8]);
    is_too_short(
        permute_subsystems(&[2, 2, 2], &[0, 1, 2], &rho8, &mut zeros(63)),
        "out",
    );
    assert!(permute_subsystems(&[2, 2, 2], &[0, 1, 2], &rho8, &mut zeros(64)).is_ok());
}

#[test]
fn hilbert_schmidt_scale_uses_the_difference() {
    // rho + sigma is zero, rho - sigma is not: the distance is 2.
    let r = diag(&[1.0, 0.0]);
    let s = diag(&[-1.0, 0.0]);
    let x = hilbert_schmidt_distance(2, &r, &s).unwrap();
    assert_eq!(x.to_bits(), 2.0_f64.to_bits());
}

#[test]
fn eigenvalue_exactly_at_cutoff_counts_as_zero() {
    // fidelity: cutoff is 8 * 2 * eps * 1 = 2^-48; sigma holds exactly that eigenvalue.
    let tiny = 2.0_f64.powi(-48);
    let f = fidelity(2, &diag(&[1.0, 1.0]), &diag(&[1.0, tiny]), &mut zeros(16)).unwrap();
    assert_eq!(f.to_bits(), 1.0_f64.to_bits());
    // ccnr_norm: Gram eigenvalues are 1, 0, 0, 2^-47 = 8 * 4 * eps * 1.
    let e = 2.0_f64.powi(-24);
    let n = ccnr_norm(2, 2, &diag(&[1.0, 0.0, e, e]), &mut zeros(64)).unwrap();
    // The eigen solver rounds the Gram eigenvalues, so the bound is 1e-12, not the bits.
    assert!((n - 1.0).abs() < 1e-12);
}

#[test]
fn eof_of_a_tiny_concurrence_is_finite() {
    // C * C underflows: the term with y = 0 must be skipped, not give 0 * -inf.
    let s = 3.0e-23_f32;
    let mut rho = vec![Complex::<f32>::zero(); 16];
    for i in [0, 3, 12, 15] {
        rho[i] = Complex::real(0.5 * s);
    }
    let r = entanglement_of_formation(&rho, &mut vec![Complex::<f32>::zero(); 64]).unwrap();
    assert!(r.is_finite() && r >= 0.0);
}
