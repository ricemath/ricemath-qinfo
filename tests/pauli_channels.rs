//! General Pauli and generalized amplitude damping Kraus sets: replay (routes O, X, error
//! rows) of `tests/data/pauli_channels*.tsv` and route P properties.
#[cfg(test)]
mod common;

use ricemath_qinfo::channel::{
    apply_kraus, generalized_amplitude_damping_kraus, pauli_channel_kraus, qubit_channel_kraus,
};
use ricemath_qinfo::{Complex, Error, Float, QubitChannel};

fn call<T: Float>(function: &str, a: &[T], out: &mut [Complex<T>]) -> Result<usize, Error> {
    match function {
        "pauli_channel_kraus" => pauli_channel_kraus(a[0], a[1], a[2], out),
        "generalized_amplitude_damping_kraus" => {
            generalized_amplitude_damping_kraus(a[0], a[1], out)
        }
        other => panic!("unknown function {other}"),
    }
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
}

/// Replays a data file; returns (value rows, error rows) of each function.
fn replay<T: Float>(text: &str) -> [(usize, usize); 2] {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx")
    );
    let mut counts = [(0, 0); 2];
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        assert_eq!(r.len(), 10, "bad row {line}");
        let count = &mut counts[usize::from(r[0] != "pauli_channel_kraus")];
        let mut out = common::zeros::<T>(16);
        let got = call(r[0], &common::args::<T>(r[4]), &mut out);
        if let Some(want) = r[5].strip_prefix("InvalidInput:") {
            count.1 += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            continue;
        }
        count.0 += 1;
        assert_eq!(got.unwrap(), 4, "{line}");
        let y: Vec<f64> = common::flat(&out).iter().map(|v| v.to_f64()).collect();
        let (o, x) = (common::nums(r[6]), common::nums(r[9]));
        let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
        assert!(common::within(max_diff(&y, &o), bound), "route O: {line}");
        assert!(
            common::within(max_diff(&y, &x), bound + max_diff(&x, &o)),
            "route X: {line}"
        );
    }
    counts
}

#[test]
fn replay_f64() {
    let counts = replay::<f64>(include_str!("data/pauli_channels.tsv"));
    assert_eq!(counts, [(11, 5), (16, 4)]);
}
#[test]
fn replay_f32() {
    let counts = replay::<f32>(include_str!("data/pauli_channels_f32.tsv"));
    assert_eq!(counts, [(11, 5), (16, 4)]);
}

fn near<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert!(common::within(
            (*x - *y).abs().to_f64(),
            16.0 * common::eps::<T>()
        ));
    }
}

fn complete<T: Float>(kraus: &[Complex<T>]) {
    let mut sum = [Complex::zero(); 4];
    for k in kraus.chunks_exact(4) {
        for i in 0..2 {
            for j in 0..2 {
                sum[2 * i + j] = sum[2 * i + j] + k[i].conj() * k[j] + k[2 + i].conj() * k[2 + j];
            }
        }
    }
    let (z, one) = (Complex::zero(), Complex::one());
    near(&sum, &[one, z, z, one]);
}

fn action<T: Float>(kraus: &[Complex<T>], rho: &[Complex<T>; 4]) -> [Complex<T>; 4] {
    let mut out = [Complex::zero(); 4];
    let mut work = out;
    apply_kraus(2, kraus, rho, &mut out, &mut work).unwrap();
    out
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let half = Complex::real(T::HALF);
    let off = Complex::new(T::from_f64(0.125), T::from_f64(-0.25));
    let states = [
        [Complex::one(), z, z, z],
        [half, half, half, half],
        [half, off, off.conj(), half],
    ];
    let v = |x: f64| T::from_f64(x);
    let mut k = [z; 16];
    let mut q = [z; 16];
    for p in [0.0, 0.1, 0.3, 1.0] {
        for (triple, channel) in [
            ([p, 0.0, 0.0], QubitChannel::BitFlip),
            ([0.0, 0.0, p], QubitChannel::PhaseFlip),
        ] {
            let [px, py, pz] = triple.map(v);
            assert_eq!(pauli_channel_kraus(px, py, pz, &mut k).unwrap(), 4);
            complete(&k);
            qubit_channel_kraus(channel, v(p), &mut q).unwrap();
            for rho in &states {
                near(&action(&k, rho), &action(&q[..8], rho));
            }
        }
        // p = 1 of the generalized channel is amplitude damping with the parameter gamma.
        assert_eq!(
            generalized_amplitude_damping_kraus(v(p), T::ONE, &mut k).unwrap(),
            4
        );
        qubit_channel_kraus(QubitChannel::AmplitudeDamping, v(p), &mut q).unwrap();
        near(&k[..8], &q[..8]);
        near(&k[8..], &[z; 8]);
    }
    pauli_channel_kraus(v(0.1), v(0.2), v(0.3), &mut k).unwrap();
    complete(&k);
    for gamma in [0.0, 0.3, 1.0] {
        for p in [0.0, 0.3, 1.0] {
            generalized_amplitude_damping_kraus(v(gamma), v(p), &mut k).unwrap();
            complete(&k);
            let fixed = [Complex::real(v(p)), z, z, Complex::real(T::ONE - v(p))];
            near(&action(&k, &fixed), &fixed);
        }
    }
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}

#[test]
fn input_order_and_room() {
    let mut short = [Complex::<f64>::zero(); 15];
    for (function, args, want) in [
        ("pauli_channel_kraus", [2.0, 2.0, 2.0], "px"),
        ("pauli_channel_kraus", [0.5, 2.0, 2.0], "py"),
        ("pauli_channel_kraus", [1.0, 0.5, 0.0], "pz"),
        ("pauli_channel_kraus", [0.0, 0.0, 0.0], "out"),
        (
            "generalized_amplitude_damping_kraus",
            [2.0, 2.0, 0.0],
            "gamma",
        ),
        (
            "generalized_amplitude_damping_kraus",
            [0.0, 0.0, 0.0],
            "out",
        ),
    ] {
        let got = call(function, &args, &mut short);
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            "{function} {args:?}: {got:?}"
        );
    }
    // Only the 16 entries of the four operators are written.
    let mark = Complex::real(7.0_f64);
    let mut out = [mark; 17];
    pauli_channel_kraus(0.25, 0.25, 0.5, &mut out).unwrap();
    assert_eq!(out[16].re.to_bits(), mark.re.to_bits());
    generalized_amplitude_damping_kraus(0.25, 0.5, &mut out).unwrap();
    assert_eq!(out[16].re.to_bits(), mark.re.to_bits());
}
