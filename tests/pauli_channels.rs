//! General Pauli and generalized amplitude damping Kraus sets: replay (routes O, X, error
//! rows) of `tests/data/pauli_channels*.tsv` and route P properties.
#[cfg(test)]
mod common;

use ricemath_qinfo::channel::{
    apply_kraus, generalized_amplitude_damping_kraus as gad, pauli_channel_kraus as pauli,
    qubit_channel_kraus,
};
use ricemath_qinfo::{Complex, Error, Float, QubitChannel};

fn rejects(got: &Result<usize, Error>, want: &str) -> bool {
    matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want)
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
}

fn check_row<T: Float>(line: &str) {
    let r: Vec<&str> = line.split('\t').collect();
    assert_eq!(r.len(), 10, "bad row {line}");
    let a = common::args::<T>(r[4]);
    let mut out = common::zeros::<T>(16);
    let got = match r[0] {
        "pauli_channel_kraus" => pauli(a[0], a[1], a[2], &mut out),
        "generalized_amplitude_damping_kraus" => gad(a[0], a[1], &mut out),
        other => panic!("unknown function {other}"),
    };
    if let Some(want) = r[5].strip_prefix("InvalidInput:") {
        assert!(rejects(&got, want), "{line}: {got:?}");
        return;
    }
    assert_eq!(got.unwrap(), 4, "{line}");
    let y: Vec<f64> = common::flat(&out).iter().map(|v| v.to_f64()).collect();
    let (o, x) = (common::nums(r[6]), common::nums(r[9]));
    let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
    assert!(common::within(max_diff(&y, &o), bound), "route O: {line}");
    let x_bound = bound + max_diff(&x, &o);
    assert!(common::within(max_diff(&y, &x), x_bound), "route X: {line}");
}

fn replay<T: Float>(text: &str) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx";
    assert_eq!(lines.next(), Some(columns));
    assert_eq!(lines.map(check_row::<T>).count(), 35);
}

#[test]
fn replay_both_types() {
    replay::<f64>(include_str!("data/pauli_channels.tsv"));
    replay::<f32>(include_str!("data/pauli_channels_f32.tsv"));
}

fn near<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        let err = (*x - *y).abs().to_f64();
        assert!(common::within(err, 16.0 * common::eps::<T>()));
    }
}

fn complete<T: Float>(kraus: &[Complex<T>]) {
    let mut sum = [Complex::zero(); 4];
    for k in kraus.chunks_exact(4) {
        for (n, s) in sum.iter_mut().enumerate() {
            let (i, j) = (n / 2, n % 2);
            *s = *s + k[i].conj() * k[j] + k[2 + i].conj() * k[2 + j];
        }
    }
    let (z, one) = (Complex::zero(), Complex::one());
    near(&sum, &[one, z, z, one]);
}

fn action<T: Float>(kraus: &[Complex<T>], rho: &[Complex<T>]) -> [Complex<T>; 4] {
    let mut out = [Complex::zero(); 4];
    let mut work = out;
    apply_kraus(2, kraus, rho, &mut out, &mut work).unwrap();
    out
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let half = Complex::real(T::HALF);
    let off = Complex::new(T::from_f64(0.125), T::from_f64(-0.25));
    let rho = [half, off, off.conj(), half];
    let mut k = [z; 16];
    let mut q = [z; 16];
    for p in [0.0, 0.1, 0.3, 1.0].map(T::from_f64) {
        for (px, pz, channel) in [
            (p, T::ZERO, QubitChannel::BitFlip),
            (T::ZERO, p, QubitChannel::PhaseFlip),
        ] {
            pauli(px, T::ZERO, pz, &mut k).unwrap();
            complete(&k);
            qubit_channel_kraus(channel, p, &mut q).unwrap();
            near(&action(&k, &rho), &action(&q[..8], &rho));
        }
        // p = 1 of the generalized channel is amplitude damping with the parameter gamma.
        gad(p, T::ONE, &mut k).unwrap();
        qubit_channel_kraus(QubitChannel::AmplitudeDamping, p, &mut q).unwrap();
        near(&k[..8], &q[..8]);
        near(&k[8..], &[z; 8]);
        for gamma in [0.0, 0.3, 1.0].map(T::from_f64) {
            gad(gamma, p, &mut k).unwrap();
            complete(&k);
            let fixed = [Complex::real(p), z, z, Complex::real(T::ONE - p)];
            near(&action(&k, &fixed), &fixed);
        }
    }
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn room_is_checked_and_only_16_entries_are_written() {
    let mut short = [Complex::<f64>::zero(); 15];
    assert!(rejects(&pauli(0.0, 0.0, 0.0, &mut short), "out"));
    assert!(rejects(&gad(0.0, 0.0, &mut short), "out"));
    let mark = Complex::real(7.0_f64);
    let mut out = [mark; 17];
    pauli(0.25, 0.25, 0.5, &mut out).unwrap();
    gad(0.25, 0.5, &mut out).unwrap();
    assert_eq!(out[16].re.to_bits(), mark.re.to_bits());
}
