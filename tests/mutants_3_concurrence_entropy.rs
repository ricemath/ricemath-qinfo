//! Tests that kill mutants of the room checks and boundaries in entropy, represent and concurrence.
#[cfg(test)]
mod common;

use ricemath_qinfo::entropy::mutual_information;
use ricemath_qinfo::{Complex, Error, concurrence, entanglement_of_formation, kraus_from_choi};

type C = Complex<f64>;

fn zeros(n: usize) -> Vec<C> {
    vec![C::zero(); n]
}

fn is_too_short<X: core::fmt::Debug>(r: Result<X, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

/// `bipartite_entropies` needs `3 n^2` work entries. With `3 / n * n` (0) or `3 * n / n` (3)
/// the room check passes for 3 entries and the split of `n^2 = 16` entries panics.
#[test]
fn mutual_information_rejects_short_work() {
    let mut rho = zeros(16);
    for i in 0..4 {
        rho[i * 4 + i] = C::real(0.25);
    }
    let mut work = zeros(3);
    is_too_short(mutual_information(2, 2, &rho, &mut work), "work");
    // One entry short of 3 n^2 is still rejected; exactly 3 n^2 is accepted.
    let mut work = zeros(47);
    is_too_short(mutual_information(2, 2, &rho, &mut work), "work");
    let mut work = zeros(48);
    let i = mutual_information(2, 2, &rho, &mut work).unwrap();
    // The maximally mixed state has no correlation: S(A) + S(B) - S(AB) = 1 + 1 - 2 = 0.
    // Entropy sum bound: three entropies are combined as S(A) + S(B) - S(AB).
    // Their absolute magnitudes sum to 4 bits; use k = 32 at that scale.
    assert!(i.abs() <= 32.0 * f64::EPSILON * 4.0, "{i}");
}

/// `kraus_from_choi` needs `2 wide` work entries. With `2 / wide` (0) a work of 1 entry passes
/// the room check, and the split of `wide = 16` entries panics.
#[test]
fn kraus_from_choi_rejects_short_work() {
    let choi = zeros(16);
    let mut out = zeros(16);
    let mut work = zeros(1);
    is_too_short(kraus_from_choi(2, &choi, &mut out, &mut work), "work");
    let mut work = zeros(31);
    is_too_short(kraus_from_choi(2, &choi, &mut out, &mut work), "work");
}

/// An X state `s [[2,0,0,1],[0,b,0,0],[0,0,b,0],[1,0,0,2]]` with `s = 2^-500` and `b = 1 - 2^-42`
/// has concurrence `2 s (1 - b) = 2^-541 > 0`, whose square underflows to exactly zero. Then
/// `y = C^2 / (2 (1 + r))` is exactly 0, and `y >= 0` would add `0 * log2(0)`, a NaN.
#[test]
fn entanglement_of_formation_with_underflowing_square() {
    let s = libm::ldexp(1.0, -500);
    let b = 1.0 - libm::ldexp(1.0, -42);
    let mut rho = zeros(16);
    rho[0] = C::real(2.0 * s);
    rho[15] = C::real(2.0 * s);
    rho[3] = C::real(s);
    rho[12] = C::real(s);
    rho[5] = C::real(b * s);
    rho[10] = C::real(b * s);
    let mut work = zeros(64);
    let c = concurrence(&rho, &mut work).unwrap();
    assert!(c > 0.0, "concurrence {c:e} must be positive");
    assert!(c * c == 0.0, "C^2 = {:e} must underflow to zero", c * c);
    let e = entanglement_of_formation(&rho, &mut work).unwrap();
    assert!(!e.is_nan(), "entanglement of formation is NaN");
    assert_eq!(e.to_bits(), 0.0_f64.to_bits(), "{e:e}");
}
