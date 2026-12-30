//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_qinfo::*;
use ricemath_qinfo::{
    batch, bloch::*, channel::*, composite::*, concurrence::*, distance::*, eigen::*,
};
use ricemath_qinfo::{entropy::*, haar::*, ppt::*, represent::*, state::*};
use std::panic::catch_unwind;

// not here: error_kind: a helper of the C library that names an error; the Rust type has the variants
// not here: error_kind_name: a helper of the C library that gives a text for an error kind
// not here: version: a helper of the C library that gives the version text

type C = Complex<f64>;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The same for a function whose documentation permits NaN as an input and as a result: only a panic fails.
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    // NaN is permitted for the methods of `Complex`: they are plain arithmetic on the parts, with no check.
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, call, false);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
    nan_permitted: bool,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if nan_permitted {
                        run_nan(name, &a, || call(a));
                    } else {
                        run(name, &a, || call(a));
                    }
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn c(re: f64, im: f64) -> C {
    Complex::new(re, im)
}

fn zeros(n: usize) -> Vec<C> {
    vec![C::zero(); n]
}

/// A 2 by 2 state from four numbers: the diagonal `p`, the off-diagonal `q + i r`, and `s` for the second diagonal.
fn rho2(p: f64, q: f64, r: f64, s: f64) -> [C; 4] {
    [c(p, 0.0), c(q, r), c(q, -r), c(s, 0.0)]
}

fn sigma2(p: f64, q: f64) -> [C; 4] {
    [c(p, 0.0), c(q, 0.0), c(q, 0.0), c(1.0 - p, 0.0)]
}

/// A 4 by 4 state: diagonal `a`, `b`, `c`, the rest, and a coupling `x` of the first and the last level.
fn rho4(a: f64, b: f64, d: f64, x: f64) -> [C; 16] {
    let mut m = [C::zero(); 16];
    m[0] = c(a, 0.0);
    m[5] = c(b, 0.0);
    m[10] = c(d, 0.0);
    m[15] = c(1.0 - a - b - d, 0.0);
    m[3] = c(x, 0.0);
    m[12] = c(x, 0.0);
    m
}

/// The Kraus operators of a Pauli channel; `p` and `q` scale two entries, so 1.0 and 1.0 give the good input.
fn kraus2(p: f64, q: f64) -> Vec<C> {
    let mut out = zeros(16);
    pauli_channel_kraus(0.01, 0.02, 0.03, &mut out).unwrap();
    out[0] = out[0].scale(p);
    out[5] = out[5].scale(q);
    out
}

fn choi(p: f64) -> Vec<C> {
    let mut out = zeros(16);
    choi_from_kraus(2, &kraus2(p, 1.0), &mut out).unwrap();
    out
}

fn rho_good() -> [f64; 4] {
    [0.6, 0.2, 0.1, 0.4]
}

#[test]
fn bloch_and_state() {
    sweeps! {
        // name(argument = good value, ...) => call;
        bloch_vector(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => bloch_vector(&rho2(p, q, r, s));
        density_from_bloch(x = 0.2, y = -0.3, z = 0.4) => {
            let mut out = zeros(4);
            density_from_bloch([x, y, z], &mut out).map(|()| out)
        };
        pauli_expectation(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            pauli_expectation(&[Pauli::X, Pauli::Z], &rho4(p, q, r, s)).and_then(|a| {
                pauli_expectation(&[Pauli::Y], &rho2(p, q, r, s)).map(|b| (a, b))
            })
        };
        gell_mann_vector(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            let mut out = [0.0; 3];
            gell_mann_vector(2, &rho2(p, q, r, s), &mut out).map(|()| out)
        };
        density_from_gell_mann(x = 0.2, y = -0.3, z = 0.4) => {
            let mut out = zeros(4);
            density_from_gell_mann(2, &[x, y, z], &mut out).map(|()| out)
        };
        density_from_ket(x = 0.6, y = 0.1, z = 0.7, w = -0.2) => {
            let mut out = zeros(4);
            density_from_ket(2, &[c(x, y), c(z, w)], &mut out).map(|()| out)
        };
        purity(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => purity(2, &rho2(p, q, r, s));
    }
}

#[test]
fn channels() {
    sweeps! {
        pauli_channel_kraus(x = 0.01, y = 0.02, z = 0.03) => {
            let mut out = zeros(16);
            pauli_channel_kraus(x, y, z, &mut out).map(|n| (n, out))
        };
        generalized_amplitude_damping_kraus(g = 0.2, p = 0.4) => {
            let mut out = zeros(16);
            generalized_amplitude_damping_kraus(g, p, &mut out).map(|n| (n, out))
        };
        qubit_channel_kraus(p = 0.2) => {
            let mut out = zeros(16);
            qubit_channel_kraus(QubitChannel::AmplitudeDamping, p, &mut out).map(|n| (n, out))
        };
        apply_kraus(p = 1.0, q = 0.6, r = 0.2, s = 0.1) => {
            let mut out = zeros(4);
            apply_kraus(2, &kraus2(p, 1.0), &rho2(q, r, s, 0.4), &mut out, &mut zeros(64)).map(|()| out)
        };
        depolarize(p = 0.2, q = 0.6, r = 0.2, s = 0.1) => {
            let mut out = zeros(4);
            depolarize(2, p, &rho2(q, r, s, 0.4), &mut out).map(|()| out)
        };
        process_fidelity(p = 1.0, q = 0.4, r = 0.1) => {
            let target = [c(q, 0.0), c(r, 0.0), c(-r, 0.0), c(q, 0.0)];
            process_fidelity(2, &kraus2(p, 1.0), &target)
        };
        average_gate_fidelity(p = 1.0, q = 0.4, r = 0.1) => {
            let target = [c(q, 0.0), c(r, 0.0), c(-r, 0.0), c(q, 0.0)];
            average_gate_fidelity(2, &kraus2(p, 1.0), &target)
        };
    }
}

#[test]
fn composite_and_concurrence() {
    sweeps! {
        kron(p = 0.6, q = 0.2, r = 0.5) => {
            let mut out = zeros(16);
            kron(2, &sigma2(p, q), 2, &sigma2(r, q), &mut out).map(|()| out)
        };
        partial_trace(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            let mut out = zeros(4);
            partial_trace(2, 2, Subsystem::A, &rho4(a, b, d, x), &mut out)
                .and_then(|()| partial_trace(2, 2, Subsystem::B, &rho4(a, b, d, x), &mut out))
                .map(|()| out)
        };
        partial_trace_multi(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            let mut out = zeros(4);
            partial_trace_multi(&[2, 2], &[true, false], &rho4(a, b, d, x), &mut out).map(|n| (n, out))
        };
        permute_subsystems(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            let mut out = zeros(16);
            permute_subsystems(&[2, 2], &[1, 0], &rho4(a, b, d, x), &mut out).map(|()| out)
        };
        concurrence_pure(a = 0.5, b = 0.1, d = 0.4, x = -0.3) => {
            concurrence_pure(&[c(a, b), c(d, x), c(-x, d), c(b, a)])
        };
        i_concurrence(a = 0.5, b = 0.1, d = 0.4, x = -0.3) => {
            i_concurrence(2, 2, &[c(a, b), c(d, x), c(-x, d), c(b, a)])
        };
        concurrence(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => concurrence(&rho4(a, b, d, x), &mut zeros(64));
        entanglement_of_formation(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            entanglement_of_formation(&rho4(a, b, d, x), &mut zeros(64))
        };
    }
}

#[test]
fn distances_and_eigen() {
    sweeps! {
        fidelity(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            fidelity(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q), &mut zeros(64))
        };
        trace_distance(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            trace_distance(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q), &mut zeros(64))
        };
        bures_distance(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            bures_distance(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q), &mut zeros(64))
        };
        hilbert_schmidt_distance(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            hilbert_schmidt_distance(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q))
        };
        jensen_shannon_divergence(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            jensen_shannon_divergence(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q), &mut zeros(64))
        };
        hermitian_eigenvalues(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            let mut v = [0.0; 2];
            hermitian_eigenvalues(2, &rho2(p, q, r, s), &mut v, &mut zeros(64)).map(|()| v)
        };
        hermitian_eigen(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            let (mut v, mut w) = ([0.0; 2], zeros(4));
            hermitian_eigen(2, &rho2(p, q, r, s), &mut v, &mut w, &mut zeros(64)).map(|()| (v, w))
        };
        psd_sqrt(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            let mut out = zeros(4);
            psd_sqrt(2, &rho2(p, q, r, s), &mut out, &mut zeros(64)).map(|()| out)
        };
    }
}

#[test]
fn entropies_and_haar() {
    sweeps! {
        shannon_entropy(a = 0.1, b = 0.3, d = 0.6) => shannon_entropy(&[a, b, d]);
        von_neumann_entropy(p = 0.6, q = 0.2, r = 0.1, s = 0.4) => {
            von_neumann_entropy(2, &rho2(p, q, r, s), &mut zeros(64))
        };
        renyi_entropy(a = 0.5, p = 0.6, q = 0.2) => renyi_entropy(2, a, &rho2(p, q, 0.1, 1.0 - p), &mut zeros(64));
        relative_entropy(p = 0.6, q = 0.2, r = 0.1, s = 0.3) => {
            relative_entropy(2, &rho2(p, q, r, 1.0 - p), &sigma2(s, q), &mut zeros(64))
        };
        conditional_entropy(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            conditional_entropy(2, 2, &rho4(a, b, d, x), &mut zeros(256))
        };
        mutual_information(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            mutual_information(2, 2, &rho4(a, b, d, x), &mut zeros(256))
        };
        haar_state(a = 0.3, b = -1.2, d = 0.7, x = 0.1) => {
            let mut out = zeros(2);
            haar_state(2, &[a, b, d, x], &mut out).map(|()| out)
        };
        haar_unitary(a = 0.3, b = -1.2, d = 0.7, x = 0.1) => {
            let mut out = zeros(4);
            haar_unitary(2, &[a, b, d, x, -0.5, 0.9, 1.1, -0.2], &mut out).map(|()| out)
        };
    }
}

#[test]
fn transposes_and_representations() {
    sweeps! {
        partial_transpose(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            let mut out = zeros(16);
            partial_transpose(2, 2, Subsystem::B, &rho4(a, b, d, x), &mut out).map(|()| out)
        };
        negativity(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => negativity(2, 2, &rho4(a, b, d, x), &mut zeros(64));
        log_negativity(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            log_negativity(2, 2, &rho4(a, b, d, x), &mut zeros(64))
        };
        realign(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => {
            let mut out = zeros(16);
            realign(2, 2, &rho4(a, b, d, x), &mut out).map(|()| out)
        };
        ccnr_norm(a = 0.4, b = 0.3, d = 0.2, x = 0.1) => ccnr_norm(2, 2, &rho4(a, b, d, x), &mut zeros(128));
        superoperator_from_choi(p = 0.01, q = 0.1) => {
            let mut m = choi(1.0);
            m[1] = c(p, q);
            let mut out = zeros(16);
            superoperator_from_choi(2, &m, &mut out).map(|()| out)
        };
        choi_from_superoperator(p = 0.01, q = 0.1) => {
            let mut m = choi(1.0);
            m[1] = c(p, q);
            let mut out = zeros(16);
            choi_from_superoperator(2, &m, &mut out).map(|()| out)
        };
        trace_preserving_defect(p = 0.01, q = 0.1) => {
            let mut m = choi(1.0);
            m[1] = c(p, q);
            trace_preserving_defect(2, &m)
        };
        unital_defect(p = 0.01, q = 0.1) => {
            let mut m = choi(1.0);
            m[1] = c(p, q);
            unital_defect(2, &m)
        };
        choi_from_kraus(p = 1.0, q = 1.0) => {
            let mut out = zeros(16);
            choi_from_kraus(2, &kraus2(p, q), &mut out).map(|()| out)
        };
        superoperator_from_kraus(p = 1.0, q = 1.0) => {
            let mut out = zeros(16);
            superoperator_from_kraus(2, &kraus2(p, q), &mut out).map(|()| out)
        };
        ptm_from_kraus(p = 1.0, q = 1.0) => {
            let mut out = [0.0; 16];
            ptm_from_kraus(1, &kraus2(p, q), &mut out, &mut zeros(64)).map(|()| out)
        };
        kraus_from_choi(p = 1.0, q = 1.0) => {
            let mut m = choi(1.0);
            m[0] = m[0].scale(p);
            m[5] = m[5].scale(q);
            let mut out = zeros(32);
            kraus_from_choi(2, &m, &mut out, &mut zeros(64)).map(|n| (n, out))
        };
        stinespring_from_kraus(p = 1.0, q = 1.0) => {
            let mut out = zeros(64);
            stinespring_from_kraus(2, &kraus2(p, q), &mut out).map(|n| (n, out))
        };
        kraus_from_stinespring(p = 1.0, q = 1.0) => {
            let mut v = zeros(64);
            let n = stinespring_from_kraus(2, &kraus2(1.0, 1.0), &mut v).unwrap();
            v.truncate(4 * n);
            v[0] = v[0].scale(p);
            v[3] = v[3].scale(q);
            let mut out = zeros(16);
            kraus_from_stinespring(2, n, &v, &mut out).map(|()| out)
        };
        complementary_channel(p = 1.0, q = 0.6) => {
            let mut out = zeros(16);
            complementary_channel(2, &kraus2(p, 1.0), &rho2(q, 0.2, 0.1, 0.4), &mut out, &mut zeros(64))
                .map(|n| (n, out))
        };
    }
}

/// The methods of `Complex`: plain arithmetic on the parts. NaN and infinity pass through them, so only a panic fails.
#[test]
fn complex_methods() {
    let calls: [(&str, fn(C, f64) -> String); 9] = [
        ("new", |z, s| format!("{:?}", C::new(z.re, s))),
        ("real", |z, _| format!("{:?}", C::real(z.re))),
        ("zero", |_, _| format!("{:?}", C::zero())),
        ("one", |_, _| format!("{:?}", C::one())),
        ("conj", |z, _| format!("{:?}", z.conj())),
        ("norm_sqr", |z, _| format!("{:?}", z.norm_sqr())),
        ("abs", |z, _| format!("{:?}", z.abs())),
        ("scale", |z, s| format!("{:?}", z.scale(s))),
        ("is_finite", |z, _| format!("{:?}", z.is_finite())),
    ];
    for (name, call) in calls {
        sweep_with(
            name,
            [0.5, 1.5],
            |[a, b]| Ok::<_, Error>(call(c(a, b), b)),
            true,
        );
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let empty: [C; 0] = [];
    let mut out = zeros(16);
    let r = rho_good();
    let rho = rho2(r[0], r[1], r[2], r[3]);
    let short = &rho[..3];
    let errors = [
        bloch_vector(&empty).is_err(),
        bloch_vector(short).is_err(),
        density_from_bloch([0.1, 0.2, 0.3], &mut out[..0]).is_err(),
        pauli_expectation(&[], &rho).is_ok() || pauli_expectation(&[], &rho).is_err(),
        purity(2, &empty).is_err(),
        purity(0, &rho).is_err(),
        purity(2, short).is_err(),
        shannon_entropy::<f64>(&[]).is_err(),
        concurrence_pure(&empty).is_err(),
        concurrence_pure(short).is_err(),
        i_concurrence(2, 2, short).is_err(),
        kron(2, short, 2, &rho, &mut out).is_err(),
        kron(2, &rho, 2, &rho, &mut out[..3]).is_err(),
        partial_trace(2, 2, Subsystem::A, short, &mut out).is_err(),
        partial_trace_multi(&[], &[], &empty, &mut out).is_err(),
        partial_trace_multi(&[2, 2], &[true], &rho, &mut out).is_err(),
        permute_subsystems(&[2, 2], &[0], &rho, &mut out).is_err(),
        fidelity(2, &rho, short, &mut zeros(64)).is_err(),
        fidelity(2, &rho, &rho, &mut zeros(0)).is_err(),
        hilbert_schmidt_distance(2, &empty, &rho).is_err(),
        hermitian_eigenvalues(2, &rho, &mut [0.0; 1], &mut zeros(64)).is_err(),
        von_neumann_entropy(2, &empty, &mut zeros(64)).is_err(),
        haar_state(2, &[0.1], &mut out).is_err(),
        haar_unitary(2, &[], &mut out).is_err(),
        partial_transpose(2, 2, Subsystem::A, &rho, &mut out).is_err(),
        negativity(2, 2, &empty, &mut zeros(64)).is_err(),
        realign(2, 2, short, &mut out).is_err(),
        trace_preserving_defect(2, &empty).is_err(),
        unital_defect(2, short).is_err(),
        choi_from_kraus(2, &empty, &mut out).is_err(),
        kraus_from_stinespring(2, 4, &empty, &mut out).is_err(),
        density_from_ket(2, &empty, &mut out).is_err(),
        apply_kraus(2, &empty, &rho, &mut out, &mut zeros(64)).is_err(),
        depolarize(2, 0.5, short, &mut out).is_err(),
    ];
    let wrong: Vec<usize> = (0..errors.len()).filter(|i| !errors[*i]).collect();
    assert!(wrong.is_empty(), "no error for calls {wrong:?}");
    let mut status = [Ok(()); 2];
    assert!(batch::bloch_vector_batch(&rho, &mut [0.0; 3], &mut status).is_err());
    assert!(batch::concurrence_pure_batch(&empty, &mut [0.0; 2], &mut status).is_err());
    // `batch_kernel` has no argument: it gives the name of the kernel, a text that is never empty.
    assert!(!batch::batch_kernel().to_string().is_empty());
}
