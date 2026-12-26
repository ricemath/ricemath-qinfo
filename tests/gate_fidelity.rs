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
        assert!(common::close(
            process_fidelity(2, &u, &u).unwrap(),
            T::ONE,
            16.0
        ));
        assert!(common::close(
            average_gate_fidelity(2, &u, &u).unwrap(),
            T::ONE,
            16.0
        ));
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

fn check_row<T: Float>(line: &str) {
    let r: Vec<&str> = line.split('\t').collect();
    assert_eq!(r.len(), 10, "{line}");
    let ints = common::sizes(r[3]);
    let a = common::cm(&common::args::<T>(r[4]));
    let (kraus, target) = a.split_at(ints[1]);
    let got = match r[0] {
        "process_fidelity" => process_fidelity(ints[0], kraus, target),
        "average_gate_fidelity" => average_gate_fidelity(ints[0], kraus, target),
        other => panic!("unknown function {other}"),
    };
    if let Some(want) = r[5].strip_prefix("InvalidInput:") {
        assert!(
            matches!(got, Err(ricemath_qinfo::Error::InvalidInput { name, .. }) if name == want),
            "{line}: {got:?}"
        );
        return;
    }
    let y = got.unwrap().to_f64();
    let (o, x) = (common::num(r[6]), common::num(r[9]));
    let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
    assert!(common::within((y - o).abs(), bound), "route O: {line}; {y}");
    assert!(
        common::within((y - x).abs(), bound + (x - o).abs()),
        "route X: {line}; {y}"
    );
}

#[test]
fn replay_references() {
    for (text, single) in [
        (include_str!("data/gate_fidelity.tsv"), false),
        (include_str!("data/gate_fidelity_f32.tsv"), true),
    ] {
        assert!(text.starts_with("# tools/oracle/gen_gate_fidelity.py; version 1;"));
        assert!(text.lines().next().unwrap().contains("precision 60 digits"));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        assert_eq!(
            lines.next().unwrap(),
            "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"
        );
        let mut count = 0;
        for line in lines {
            if single {
                check_row::<f32>(line);
            } else {
                check_row::<f64>(line);
            }
            count += 1;
        }
        assert_eq!(count, 380);
    }
}
