//! Process and average gate fidelity: reference replay and channel properties.
#[cfg(test)]
mod common;

use ricemath_qinfo::channel::{average_gate_fidelity, process_fidelity, qubit_channel_kraus};
use ricemath_qinfo::{Complex, Float, QubitChannel};

fn properties<T: Float>() {
    let (z, one) = (Complex::zero(), Complex::one());
    let identity = [one, z, z, one];
    let s = [one, z, z, Complex::new(T::ZERO, T::ONE)];
    for u in [identity, s, [z, one, one, z]] {
        assert!(common::close(process_fidelity(2, &u, &u).unwrap(), T::ONE, 16.0));
        assert!(common::close(average_gate_fidelity(2, &u, &u).unwrap(), T::ONE, 16.0));
    }
    for p in [0.0, 0.1, 0.5, 1.0].map(T::from_f64) {
        let mut k = [z; 16];
        qubit_channel_kraus(QubitChannel::Depolarizing, p, &mut k).unwrap();
        let pro = process_fidelity(2, &k, &identity).unwrap();
        assert!(common::close(pro, T::ONE - T::from_f64(0.75) * p, 16.0));
        let avg = average_gate_fidelity(2, &k, &identity).unwrap();
        assert!(avg >= T::ONE / T::from_usize(3) && avg <= T::ONE);
    }
}

#[test]
fn channel_properties() {
    properties::<f64>();
    properties::<f32>();
}
