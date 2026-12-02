//! Hilbert-Schmidt and Jensen-Shannon distances: oracle replay and route P.
#[cfg(test)]
mod common;

use ricemath_qinfo::distance::{hilbert_schmidt_distance as hs, jensen_shannon_divergence as js};
use ricemath_qinfo::{Complex, Float};

fn properties<T: Float>() {
    let (z, one) = (Complex::zero(), Complex::one());
    let (rho, sigma) = ([one, z, z, z], [z, z, z, one]);
    let mut work = [z; 8];
    assert!(common::close(hs(2, &rho, &rho).unwrap(), T::ZERO, 16.0));
    assert!(common::close(js(2, &rho, &rho, &mut work).unwrap(), T::ZERO, 16.0));
    assert!(common::close(hs(2, &rho, &sigma).unwrap(), T::TWO.sqrt(), 16.0));
    assert!(common::close(js(2, &rho, &sigma, &mut work).unwrap(), T::ONE, 16.0));
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
