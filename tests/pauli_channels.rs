//! Pauli and GAD Kraus sets: replay of `tests/data/pauli_channels*.tsv` and route P.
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
    let diffs = a.iter().zip(b).map(|(x, y)| (x - y).abs());
    diffs.fold(0.0, f64::max)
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
    complete(&out);
    let y: Vec<f64> = common::flat(&out).iter().map(|v| v.to_f64()).collect();
    let (o, x) = (common::nums(r[6]), common::nums(r[9]));
    let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
    assert!(common::within(max_diff(&y, &o), bound), "route O: {line}");
    let x_bound = bound + max_diff(&x, &o);
    assert!(common::within(max_diff(&y, &x), x_bound), "route X: {line}");
}

fn replay<T: Float>(text: &str) {
    assert!(text.starts_with("# tools/oracle/gen_pauli_channels.py; version 1;"));
    assert!(text.lines().next().unwrap().contains("precision 60 digits"));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert!(lines.next().is_some_and(|l| l.starts_with("function\t")));
    assert_eq!(lines.map(check_row::<T>).count(), 33);
}

#[test]
fn replay_both_types() {
    replay::<f64>(include_str!("data/pauli_channels.tsv"));
    replay::<f32>(include_str!("data/pauli_channels_f32.tsv"));
}

fn near<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) {
    assert_eq!(a.len(), b.len());
    let mut pairs = common::flat(a).into_iter().zip(common::flat(b));
    assert!(pairs.all(|(x, y)| common::close(x, y, 16.0)));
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
    let (mut out, mut work) = ([Complex::zero(); 4], [Complex::zero(); 4]);
    apply_kraus(2, kraus, rho, &mut out, &mut work).unwrap();
    out
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let rho = common::cm(&[0.5, 0.0, 0.125, -0.25, 0.125, 0.25, 0.5, 0.0].map(T::from_f64));
    let (mut k, mut q) = ([z; 16], [z; 16]);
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
        gad(p, T::ONE, &mut k).unwrap(); // GAD with p = 1 is amplitude damping of gamma.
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
fn route_p_and_short_out() {
    properties::<f64>();
    properties::<f32>();
    let mut short = [Complex::<f64>::zero(); 15];
    assert!(rejects(&pauli(0.0, 0.0, 0.0, &mut short), "out"));
    assert!(rejects(&gad(0.0, 0.0, &mut short), "out"));
}
