//! Boundary tests for `Complex::zero` and the zero-eigenvalue case of `negativity`.
//!
//! The two mutants of this row are equivalent (see `docs/mutants/6-complex-ppt.md`). These
//! tests pin the observable facts that make them equivalent, so that a later change that makes
//! them visible is caught.
use ricemath_qinfo::ppt::negativity;
use ricemath_qinfo::Complex;

type C = Complex<f64>;

fn diag(values: &[f64]) -> Vec<C> {
    let n = values.len();
    let mut m = vec![C::new(0.0, 0.0); n * n];
    for (i, v) in values.iter().enumerate() {
        m[i * n + i] = C::new(*v, 0.0);
    }
    m
}

/// `Complex::zero` is `+0.0 + 0.0 i` bit for bit, for `f64` and `f32`.
#[test]
fn zero_has_positive_zero_bits() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0_u64);
    assert_eq!(z.im.to_bits(), 0_u64);
    let z32 = Complex::<f32>::zero();
    assert_eq!(z32.re.to_bits(), 0_u32);
    assert_eq!(z32.im.to_bits(), 0_u32);
}

/// A diagonal state has its own diagonal as partial transpose: eigenvalues exactly `0` and
/// exactly `-0.0` give a negativity of `+0.0` bit for bit.
#[test]
fn negativity_with_zero_eigenvalues_is_positive_zero() {
    let rho = diag(&[0.5, 0.0, 0.5, 0.0]);
    let mut work = vec![C::new(0.0, 0.0); 32];
    let n = negativity(2, 2, &rho, &mut work).unwrap();
    assert_eq!(n.to_bits(), 0_u64);

    let rho = diag(&[1.0, -0.0, -0.0, -0.0]);
    let n = negativity(2, 2, &rho, &mut work).unwrap();
    assert_eq!(n.to_bits(), 0_u64);
}

/// A negative eigenvalue next to zero eigenvalues: the zeros change no bit of the sum.
#[test]
fn negativity_ignores_zero_next_to_negative_eigenvalue() {
    // Diagonal entries are exact binary fractions, so the negativity is exactly 0.25.
    let rho = diag(&[0.75, 0.0, -0.25, 0.0]);
    let mut work = vec![C::new(0.0, 0.0); 32];
    let n = negativity(2, 2, &rho, &mut work).unwrap();
    assert_eq!(n.to_bits(), 0.25_f64.to_bits());
}
