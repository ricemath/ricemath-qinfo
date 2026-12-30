//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_qinfo::*;
use ricemath_qinfo::{batch, bloch::*, channel::*, composite::*, concurrence::*, distance::*};
use ricemath_qinfo::{entropy::*, ppt::*, represent::*};
use std::collections::BTreeMap;

// not here: error_kind: a helper of the C library that names an error; the Rust type has the variants
// not here: error_kind_name: a helper of the C library that gives a text for an error kind
// not here: version: a helper of the C library that gives the version text

type C = Complex<f64>;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn c(re: f64, im: f64) -> C {
    Complex::new(re, im)
}

fn zeros(n: usize) -> Vec<C> {
    vec![C::zero(); n]
}

fn rho2() -> [C; 4] {
    [
        c(0.6137, 0.0),
        c(0.2071, 0.1319),
        c(0.2071, -0.1319),
        c(0.3863, 0.0),
    ]
}

fn sigma2() -> [C; 4] {
    [
        c(0.2719, 0.0),
        c(-0.0913, 0.0377),
        c(-0.0913, -0.0377),
        c(0.7281, 0.0),
    ]
}

fn rho4() -> [C; 16] {
    let mut m = [C::zero(); 16];
    for (i, p) in [0.3711, 0.2913, 0.2217, 0.1159].into_iter().enumerate() {
        m[5 * i] = c(p, 0.0);
    }
    m[3] = c(0.0731, 0.0412);
    m[12] = c(0.0731, -0.0412);
    m[6] = c(0.0517, -0.0203);
    m[9] = c(0.0517, 0.0203);
    m
}

fn sigma4() -> [C; 16] {
    let mut m = [C::zero(); 16];
    for (i, p) in [0.2503, 0.2297, 0.2711, 0.2489].into_iter().enumerate() {
        m[5 * i] = c(p, 0.0);
    }
    m[1] = c(0.031, 0.0127);
    m[4] = c(0.031, -0.0127);
    m
}

/// The ket of a state with the numbers 0.6 and 0.8 turned by a small angle.
fn ket2() -> [C; 2] {
    [c(0.5812, 0.1109), c(0.3207, -0.7305)]
}

/// Kraus operators of a Pauli channel with unequal weights: four matrices of 2 by 2.
fn kraus2() -> Vec<C> {
    let mut out = zeros(16);
    let n = pauli_channel_kraus(0.0311, 0.0207, 0.0459, &mut out).unwrap();
    assert_eq!(n, 4);
    out
}

fn rotation(angle: f64) -> [C; 4] {
    let (s, k) = (libm::sin(angle), libm::cos(angle));
    [c(k, 0.0), c(-s, 0.0), c(s, 0.0), c(k, 0.0)]
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        C::new(0.3, -1.7);
        C::real(0.3);
        C::zero();
        C::one();
        c(0.3, -1.7).conj();
        c(0.3, -1.7).norm_sqr();
        c(0.3, -1.7).abs();
        c(0.3, -1.7).scale(0.7123);
        c(0.3, -1.7).is_finite();
        bloch_vector(&rho2());
        bloch_vector(&rho4());
        with(&zeros(4), |out| density_from_bloch([0.2113, -0.3071, 0.4417], out));
        pauli_expectation(&[Pauli::X], &rho2());
        pauli_expectation(&[Pauli::Y, Pauli::Z], &rho4());
        with(&[0.0; 3], |out| gell_mann_vector(2, &rho2(), out));
        with(&[0.0; 15], |out| gell_mann_vector(4, &rho4(), out));
        with(&zeros(4), |out| density_from_gell_mann(2, &[0.2113, -0.3071, 0.4417], out));
        with(&zeros(9), |out| density_from_gell_mann(3, &[0.1, 0.02, -0.03, 0.04, 0.05, -0.06, 0.07, 0.11], out));
        with(&zeros(16), |out| pauli_channel_kraus(0.0311, 0.0207, 0.0459, out));
        with(&zeros(16), |out| generalized_amplitude_damping_kraus(0.1371, 0.3317, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::BitFlip, 0.0713, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::PhaseFlip, 0.0713, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::BitPhaseFlip, 0.0713, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::Depolarizing, 0.0713, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::AmplitudeDamping, 0.0713, out));
        with(&zeros(16), |out| qubit_channel_kraus(QubitChannel::PhaseDamping, 0.0713, out));
        with(&zeros(4), |out| apply_kraus(2, &kraus2(), &rho2(), out, &mut zeros(64)));
        with(&zeros(4), |out| depolarize(2, 0.1873, &rho2(), out));
        with(&zeros(16), |out| depolarize(4, 0.0937, &rho4(), out));
        process_fidelity(2, &kraus2(), &rotation(0.4137));
        average_gate_fidelity(2, &kraus2(), &rotation(0.4137));
        with(&zeros(16), |out| kron(2, &rho2(), 2, &sigma2(), out));
        with(&zeros(4), |out| partial_trace(2, 2, Subsystem::A, &rho4(), out));
        with(&zeros(4), |out| partial_trace(2, 2, Subsystem::B, &rho4(), out));
        with(&zeros(4), |out| partial_trace_multi(&[2, 2], &[true, false], &rho4(), out));
        with(&zeros(16), |out| permute_subsystems(&[2, 2], &[1, 0], &rho4(), out));
        concurrence_pure(&[c(0.5, 0.1), c(0.4, -0.3), c(-0.2, 0.45), c(0.35, 0.3)]);
        i_concurrence(2, 2, &[c(0.5, 0.1), c(0.4, -0.3), c(-0.2, 0.45), c(0.35, 0.3)]);
        concurrence(&rho4(), &mut zeros(64));
        entanglement_of_formation(&rho4(), &mut zeros(64));
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        fidelity(2, &rho2(), &sigma2(), &mut zeros(64));
        fidelity(4, &rho4(), &sigma4(), &mut zeros(256));
        trace_distance(2, &rho2(), &sigma2(), &mut zeros(64));
        trace_distance(4, &rho4(), &sigma4(), &mut zeros(256));
        bures_distance(2, &rho2(), &sigma2(), &mut zeros(64));
        hilbert_schmidt_distance(2, &rho2(), &sigma2());
        hilbert_schmidt_distance(4, &rho4(), &sigma4());
        jensen_shannon_divergence(2, &rho2(), &sigma2(), &mut zeros(64));
        with(&[0.0; 2], |out| hermitian_eigenvalues(2, &rho2(), out, &mut zeros(64)));
        with(&[0.0; 4], |out| hermitian_eigenvalues(4, &rho4(), out, &mut zeros(64)));
        with(&[0.0; 2], |out| hermitian_eigen(2, &rho2(), out, &mut zeros(4), &mut zeros(64)));
        with(&zeros(4), |out| psd_sqrt(2, &rho2(), out, &mut zeros(64)));
        with(&zeros(16), |out| psd_sqrt(4, &rho4(), out, &mut zeros(64)));
        shannon_entropy(&[0.1371, 0.2917, 0.5712]);
        von_neumann_entropy(2, &rho2(), &mut zeros(64));
        von_neumann_entropy(4, &rho4(), &mut zeros(64));
        renyi_entropy(2, 0.5371, &rho2(), &mut zeros(64));
        renyi_entropy(4, 2.3713, &rho4(), &mut zeros(64));
        relative_entropy(2, &rho2(), &sigma2(), &mut zeros(64));
        conditional_entropy(2, 2, &rho4(), &mut zeros(256));
        mutual_information(2, 2, &rho4(), &mut zeros(256));
        with(&zeros(2), |out| haar_state(2, &[0.3171, -1.2931, 0.7717, 0.1451], out));
        with(&zeros(4), |out| haar_unitary(2, &[0.3171, -1.2931, 0.7717, 0.1451, -0.5393, 0.9127, 1.1013, -0.2269], out));
        with(&zeros(16), |out| partial_transpose(2, 2, Subsystem::A, &rho4(), out));
        with(&zeros(16), |out| partial_transpose(2, 2, Subsystem::B, &rho4(), out));
        negativity(2, 2, &rho4(), &mut zeros(64));
        log_negativity(2, 2, &rho4(), &mut zeros(64));
        with(&zeros(16), |out| realign(2, 2, &rho4(), out));
        ccnr_norm(2, 2, &rho4(), &mut zeros(128));
        with(&zeros(16), |out| superoperator_from_choi(2, &choi(), out));
        with(&zeros(16), |out| choi_from_superoperator(2, &choi(), out));
        trace_preserving_defect(2, &choi());
        unital_defect(2, &choi());
        with(&zeros(16), |out| choi_from_kraus(2, &kraus2(), out));
        with(&zeros(16), |out| superoperator_from_kraus(2, &kraus2(), out));
        with(&[0.0; 16], |out| ptm_from_kraus(1, &kraus2(), out, &mut zeros(64)));
        with(&zeros(32), |out| kraus_from_choi(2, &choi(), out, &mut zeros(64)));
        with(&zeros(64), |out| stinespring_from_kraus(2, &kraus2(), out));
        with(&zeros(16), |out| kraus_from_stinespring(2, 4, &stine(), out));
        with(&zeros(16), |out| complementary_channel(2, &kraus2(), &rho2(), out, &mut zeros(64)));
        with(&zeros(4), |out| density_from_ket(2, &ket2(), out));
        purity(2, &rho2());
        purity(4, &rho4());
        batch_pins();
    }
    .to_vec()
}

/// A Choi matrix of the Pauli channel of `kraus2`.
fn choi() -> Vec<C> {
    let mut out = zeros(16);
    choi_from_kraus(2, &kraus2(), &mut out).unwrap();
    out
}

/// The Stinespring isometry of `kraus2`.
fn stine() -> Vec<C> {
    let mut out = zeros(64);
    let n = stinespring_from_kraus(2, &kraus2(), &mut out).unwrap();
    out.truncate(2 * n * 2);
    out
}

/// The two batch forms: one lane each, with a wrong length of a slice as the second case.
fn batch_pins() -> (String, String) {
    // The kernel name depends on the processor, so it is checked but not pinned.
    assert!(!batch::batch_kernel().is_empty());
    let mut out = [0.0; 3];
    let mut status = [Ok(())];
    let a = batch::bloch_vector_batch(&rho2(), &mut out, &mut status);
    let first = format!("{a:?} {out:?} {status:?}");
    let mut out = [0.0; 1];
    let b = batch::concurrence_pure_batch(
        &[c(0.5, 0.1), c(0.4, -0.3), c(-0.2, 0.45), c(0.35, 0.3)],
        &mut out,
        &mut status,
    );
    (first, format!("{b:?} {out:?} {status:?}"))
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
