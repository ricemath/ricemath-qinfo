//! Tests that kill mutants of the boundaries in concurrence (cutoff, overflow of minors).
use ricemath_qinfo::Complex;
use ricemath_qinfo::concurrence::{concurrence, i_concurrence};

type C = Complex<f64>;

/// X state with the middle block `[[1/2, 1/2], [1/2, 1/2]]` and the outer diagonal `a`, `d`.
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

#[test]
fn probe() {
    let a = libm::ldexp(1.0, -20);
    for k in -8_i32..=8 {
        let d = libm::ldexp(1.0 + f64::from(k) * f64::EPSILON, -27);
        let c = concurrence(&x_state(a, d), &mut [C::zero(); 64]).unwrap();
        println!("k={k} c={c:e} bits={:x}", c.to_bits());
    }
    let _ = i_concurrence(2, 2, &[C::one(); 4]);
}
