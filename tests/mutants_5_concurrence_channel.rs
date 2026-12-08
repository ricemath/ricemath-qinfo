//! Tests that kill mutants of the boundaries in concurrence: the eigenvalue cutoff and the
//! loop bounds of the minors of `i_concurrence`.
use ricemath_qinfo::Complex;
use ricemath_qinfo::concurrence::{concurrence, i_concurrence};

type C = Complex<f64>;

/// X state with the middle block `[[1/2, 1/2], [1/2, 1/2]]` (a projector) and the outer
/// diagonal `a`, `d`. Its matrix `R` has the eigenvalues `a d` (twice, exact for the powers of
/// two used here), about 0 and about 1.
fn x_state(a: f64, d: f64) -> [C; 16] {
    let mut rho = [C::zero(); 16];
    rho[0] = C::real(a);
    rho[5] = C::real(0.5);
    rho[6] = C::real(0.5);
    rho[9] = C::real(0.5);
    rho[10] = C::real(0.5);
    rho[15] = C::real(d);
    rho
}

/// An eigenvalue exactly at the cutoff `32 eps top` counts as zero (`v > c` keeps only larger
/// ones). With `a d = 2^-47 (1 - 2 eps)` the value `a d` meets the cutoff of a top value of
/// `1 - 2 eps`, so the concurrence is `sqrt(top)`. With `v >= c` it would subtract
/// `2 sqrt(a d)`, about `1.7e-7`. One step more (`1 - eps`) is above the cutoff and subtracts.
#[test]
fn concurrence_eigenvalue_at_the_cutoff_counts_as_zero() {
    let a = libm::ldexp(1.0, -20);
    let at = libm::ldexp(1.0 - 2.0 * f64::EPSILON, -27);
    let c = concurrence(&x_state(a, at), &mut [C::zero(); 64]).unwrap();
    assert!(c > 1.0 - 1e-15, "{c:e}");
    let above = libm::ldexp(1.0 - f64::EPSILON, -27);
    let c = concurrence(&x_state(a, above), &mut [C::zero(); 64]).unwrap();
    assert!(c < 1.0 - 1e-7, "{c:e}");
}

/// A product state with one row of large entries: every true minor is `a * 0 - b * 0 = 0`,
/// the norm overflows, and the result is `0 / inf = 0`. A minor with `j = i` would be
/// `a b - b a = inf - inf`, a NaN.
#[test]
fn i_concurrence_large_product_state_row() {
    let big = C::real(1e200);
    let psi = [big, big, C::zero(), C::zero()];
    let c = i_concurrence(2, 2, &psi).unwrap();
    assert_eq!(c.to_bits(), 0.0_f64.to_bits());
}

/// The same with one column of large entries: a minor with `l = k` would be
/// `a a - a a = inf - inf`, a NaN; the true minors are 0.
#[test]
fn i_concurrence_large_product_state_column() {
    let big = C::real(1e200);
    let psi = [big, C::zero(), big, C::zero()];
    let c = i_concurrence(2, 2, &psi).unwrap();
    assert_eq!(c.to_bits(), 0.0_f64.to_bits());
}

/// The same rows and columns with ordinary entries still give the exact values: a product
/// state 0 and the Bell state `(|00> + |11>) / sqrt 2` with norm 2 (unnormalized) 1.
#[test]
fn i_concurrence_small_reference_states() {
    let one = C::one();
    let product = [one, one, C::zero(), C::zero()];
    assert_eq!(
        i_concurrence(2, 2, &product).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    let bell = [one, C::zero(), C::zero(), one];
    assert_eq!(
        i_concurrence(2, 2, &bell).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}
