//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and tests of dod.md statements that had no test.
//!
//! Tolerance of a fresh point: `k * eps * scale`, where `scale` is the rule of the fixture
//! header and `k` is the largest `k` that the fixture of the same type holds for the function
//! (the fixture rows give a k per row; no fresh row gets a wider bound than the widest row).
//! Renyi rows with `0 < |1 - alpha| < 0.01` multiply this bound by `1 / |1 - alpha|`.

#[cfg(test)]
mod common;

use ricemath_qinfo::{
    Complex, Error, Float, Pauli, QubitChannel, Subsystem, apply_kraus, bloch_vector,
    bures_distance, choi_from_kraus, concurrence, density_from_bloch, density_from_ket, depolarize,
    entanglement_of_formation, fidelity, haar_state, haar_unitary, hermitian_eigen,
    hermitian_eigenvalues, kraus_from_choi, kron, log_negativity, negativity, partial_trace,
    partial_transpose, pauli_expectation, psd_sqrt, ptm_from_kraus, purity, qubit_channel_kraus,
    relative_entropy, renyi_entropy, shannon_entropy, superoperator_from_kraus, trace_distance,
    von_neumann_entropy,
};

/// Given the Renyi docs, when read, then the order range and conditioning are explicit.
#[test]
fn renyi_accuracy_documentation() {
    let source = include_str!("../src/entropy.rs");
    let doc = source
        .split("/// Renyi entropy")
        .nth(1)
        .unwrap()
        .split("pub fn renyi_entropy")
        .next()
        .unwrap();
    for text in [
        "`alpha` must be finite and positive",
        "1 / |1 - alpha|",
        "eps / |1 - alpha|",
        "`f32`",
        "`f64`",
        "rounds to exactly 1",
    ] {
        assert!(doc.contains(text), "missing Renyi guidance: {text}");
        assert!(
            include_str!("../spec/entropy.yaml").contains(text),
            "missing spec guidance: {text}"
        );
    }
}

/// Given the plan, when read, then existing extensions appear in the present inventory.
#[test]
fn plan_lists_implemented_extensions() {
    let plan = include_str!("../PLAN.md");
    let current = plan.split("## Design points").next().unwrap();
    let (present, later) = current.split_once("Later, not in 0.1:").unwrap();
    for name in [
        "stinespring_from_kraus",
        "partial_trace_multi",
        "pauli_channel_kraus",
        "generalized_amplitude_damping_kraus",
    ] {
        assert!(present.contains(name), "missing implemented API: {name}");
    }
    for deferred in [
        "Stinespring dilations",
        "multipartite partial traces",
        "general Pauli channels",
    ] {
        assert!(
            !later.contains(deferred),
            "implemented item deferred: {deferred}"
        );
    }
}

/// The largest `k` of the fixture rows of `function` for the type `T`.
fn kmax<T: Float>(function: &str) -> f64 {
    let t = common::Table::read::<T>();
    let (cf, ck) = (t.col("function"), t.col("k"));
    t.rows
        .iter()
        .filter(|r| r[cf] == function && r[ck] != "-")
        .map(|r| common::num(&r[ck]))
        .fold(0.0, f64::max)
}

/// Conditioning factor for the direct Renyi formula; order one uses a separate path.
fn renyi_amplification(alpha: f64) -> f64 {
    let gap = (1.0 - alpha).abs();
    if gap > 0.0 && gap < 0.01 {
        1.0 / gap
    } else {
        1.0
    }
}

/// Checks generated near-one rows on both sides of one at dimensions two and four.
fn near_one<T: Float>() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, ci, ca, co) = (
        table.col("function"),
        table.col("ints"),
        table.col("args"),
        table.col("o"),
    );
    let mut cases = Vec::new();
    for row in &table.rows {
        if row[cf] != "renyi_entropy" {
            continue;
        }
        let args = common::args::<T>(&row[ca]);
        let alpha = args[0].to_f64();
        let factor = renyi_amplification(alpha);
        if factor <= 1.0 {
            continue;
        }
        let dims = common::ints(&row[ci]);
        let oracle = common::nums(&row[co])[0];
        let got = run::<T>("renyi_entropy", &row[table.col("variant")], &dims, &args).unwrap()[0]
            .to_f64();
        let norm = args[1..]
            .iter()
            .map(|v| v.to_f64().powi(2))
            .sum::<f64>()
            .sqrt();
        let scale = 1.0_f64.max(oracle.abs()).max(norm);
        let bound = factor * kmax::<T>("renyi_entropy") * common::eps::<T>() * scale;
        common::close(got, oracle, bound);
        cases.push((dims[0], alpha < 1.0));
    }
    cases.sort_unstable();
    assert_eq!(cases, [(2, false), (2, true), (4, false), (4, true)]);
}

/// Given generated near-one rows, when evaluated, then the documented f64 bound holds.
#[test]
fn renyi_near_one_f64() {
    near_one::<f64>();
}

/// Given generated near-one rows, when evaluated, then the documented f32 bound holds.
#[test]
fn renyi_near_one_f32() {
    near_one::<f32>();
}

/// Runs the function of a fresh row; the result as a vector of reals.
fn run<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let w = |n: usize| common::zeros::<T>(4 * n * n + 64);
    let one = |r: Result<T, Error>| r.map(|v| vec![v]);
    match f {
        "hermitian_eigenvalues" => {
            let mut out = vec![T::ZERO; i[0]];
            hermitian_eigenvalues(i[0], &common::cm(a), &mut out, &mut w(i[0]))?;
            Ok(out)
        }
        "purity" => one(purity(i[0], &common::cm(a))),
        "von_neumann_entropy" => one(von_neumann_entropy(i[0], &common::cm(a), &mut w(i[0]))),
        "renyi_entropy" => one(renyi_entropy(
            i[0],
            a[0],
            &common::cm(&a[1..]),
            &mut w(i[0]),
        )),
        "shannon_entropy" => one(shannon_entropy(a)),
        "fidelity" | "trace_distance" | "bures_distance" | "relative_entropy" => {
            let (r, s) = common::split(a, 2 * i[0] * i[0]);
            let (r, s) = (common::cm(r), common::cm(s));
            let mut work = w(i[0]);
            one(match f {
                "fidelity" => fidelity(i[0], &r, &s, &mut work),
                "trace_distance" => trace_distance(i[0], &r, &s, &mut work),
                "bures_distance" => bures_distance(i[0], &r, &s, &mut work),
                _ => relative_entropy(i[0], &r, &s, &mut work),
            })
        }
        "negativity" => one(negativity(i[0], i[1], &common::cm(a), &mut w(4))),
        "log_negativity" => one(log_negativity(i[0], i[1], &common::cm(a), &mut w(4))),
        "concurrence" => one(concurrence(&common::cm(a), &mut common::zeros(64))),
        "entanglement_of_formation" => one(entanglement_of_formation(
            &common::cm(a),
            &mut common::zeros(64),
        )),
        "depolarize" => {
            let mut out = common::zeros::<T>(i[0] * i[0]);
            depolarize(i[0], a[0], &common::cm(&a[1..]), &mut out)?;
            Ok(common::flat(&out))
        }
        other => run_more(other, v, i, a),
    }
}

/// Runs the rows of the functions that SVERIF-2 first skipped.
fn run_more<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let w = |n: usize| common::zeros::<T>(4 * n * n + 64);
    match f {
        "partial_trace" => {
            let keep = if v == "A" { Subsystem::A } else { Subsystem::B };
            let n = if v == "A" { i[0] } else { i[1] };
            let mut out = common::zeros::<T>(n * n);
            partial_trace(i[0], i[1], keep, &common::cm(a), &mut out)?;
            Ok(common::flat(&out))
        }
        "qubit_channel_kraus" => {
            let kind = match v {
                "BitFlip" => QubitChannel::BitFlip,
                "PhaseFlip" => QubitChannel::PhaseFlip,
                "BitPhaseFlip" => QubitChannel::BitPhaseFlip,
                "Depolarizing" => QubitChannel::Depolarizing,
                "AmplitudeDamping" => QubitChannel::AmplitudeDamping,
                _ => QubitChannel::PhaseDamping,
            };
            let mut out = common::zeros::<T>(16);
            let n = qubit_channel_kraus(kind, a[0], &mut out)?;
            Ok(common::flat(&out[..4 * n]))
        }
        "hermitian_eigen" => {
            let d = i[0];
            let mut values = vec![T::ZERO; d];
            let (mut v, mut work) = (common::zeros(d * d), common::zeros(d * d));
            hermitian_eigen(d, &common::cm(a), &mut values, &mut v, &mut work)?;
            Ok(values)
        }
        "psd_sqrt" => {
            let mut out = common::zeros::<T>(i[0] * i[0]);
            psd_sqrt(i[0], &common::cm(a), &mut out, &mut w(i[0]))?;
            Ok(common::flat(&out))
        }
        "kron" => {
            let (x, y) = common::split(a, 2 * i[0] * i[0]);
            let mut out = common::zeros::<T>((i[0] * i[1]).pow(2));
            kron(i[0], &common::cm(x), i[1], &common::cm(y), &mut out)?;
            Ok(common::flat(&out))
        }
        "apply_kraus" => {
            let d = i[0];
            let (k, rho) = common::split(a, a.len() - 2 * d * d);
            let mut out = common::zeros::<T>(d * d);
            apply_kraus(d, &common::cm(k), &common::cm(rho), &mut out, &mut w(d))?;
            Ok(common::flat(&out))
        }
        "choi_from_kraus" | "superoperator_from_kraus" => {
            let mut out = common::zeros::<T>(i[0].pow(4));
            if f == "choi_from_kraus" {
                choi_from_kraus(i[0], &common::cm(a), &mut out)?;
            } else {
                superoperator_from_kraus(i[0], &common::cm(a), &mut out)?;
            }
            Ok(common::flat(&out))
        }
        "ptm_from_kraus" => {
            let dim = 1_usize << i[0];
            let mut out = vec![T::ZERO; dim.pow(4)];
            ptm_from_kraus(i[0], &common::cm(a), &mut out, &mut w(dim * dim))?;
            Ok(out)
        }
        "haar_state" | "haar_unitary" => {
            let mut out = common::zeros::<T>(i[0] * i[0]);
            if f == "haar_state" {
                haar_state(i[0], a, &mut out)?;
                out.truncate(i[0]);
            } else {
                haar_unitary(i[0], a, &mut out)?;
            }
            Ok(common::flat(&out))
        }
        other => panic!("fresh point of an unknown function {other}"),
    }
}

/// Compares every fresh row with the oracle value; returns the number of rows checked.
fn fresh<T: Float>() -> usize {
    let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, cv, ci, ca, co) = (
        t.col("function"),
        t.col("variant"),
        t.col("ints"),
        t.col("args"),
        t.col("o"),
    );
    let mut failures = Vec::new();
    for r in &t.rows {
        let a = common::args::<T>(&r[ca]);
        let o = common::nums(&r[co]);
        let got = run::<T>(&r[cf], &r[cv], &common::ints(&r[ci]), &a);
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(e) => {
                failures.push(format!("{} {}: error {e:?}", r[cf], r[ca]));
                continue;
            }
        };
        let norm = a.iter().map(|v| v.to_f64().powi(2)).sum::<f64>().sqrt();
        let top = o.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        // The public docs and spec describe the direct formula's near-one conditioning.
        let amp = if r[cf] == "renyi_entropy" {
            renyi_amplification(a[0].to_f64())
        } else {
            1.0
        };
        let bound = amp * kmax::<T>(&r[cf]) * common::eps::<T>() * top.max(norm);
        let err = if y.len() == o.len() {
            y.iter()
                .zip(&o)
                .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()))
        } else {
            f64::INFINITY
        };
        if !common::within(err, bound) {
            failures.push(format!(
                "{} {} {}: error {err:e}, bound {bound:e}",
                r[cf], r[cv], r[ci]
            ));
        }
    }
    common::finish("fresh_points.tsv", &failures);
    t.rows.len()
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() >= 50);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 50);
}

fn rho2<T: Float>() -> Vec<Complex<T>> {
    let h = T::from_f64(0.5);
    let z = T::ZERO;
    vec![
        Complex::new(h, z),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::new(h, z),
    ]
}

fn name_of(e: Result<impl core::fmt::Debug, Error>) -> String {
    match e {
        Err(Error::InvalidInput { name, .. }) => name.to_string(),
        other => format!("not InvalidInput: {other:?}"),
    }
}

/// D3.4: renyi alpha = 0, negative, NaN and inf give `InvalidInput` alpha.
#[test]
fn renyi_alpha_errors() {
    let rho = &rho2::<f64>()[..4];
    for alpha in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut w = common::zeros(64);
        assert_eq!(
            name_of(renyi_entropy(2, alpha, rho, &mut w)),
            "alpha",
            "alpha {alpha}"
        );
    }
}

/// D3.4: alpha = 1 equals the von Neumann entropy, and 1 +- 1e-6 is continuous.
#[test]
fn renyi_alpha_one_is_continuous() {
    let rho = [
        Complex::new(0.7_f64, 0.0),
        Complex::zero(),
        Complex::zero(),
        Complex::new(0.3, 0.0),
    ];
    let mut w = common::zeros(64);
    let vn = von_neumann_entropy(2, &rho, &mut w).unwrap();
    for alpha in [1.0, 1.0 - 1e-6, 1.0 + 1e-6] {
        let r = renyi_entropy(2, alpha, &rho, &mut w).unwrap();
        assert!((r - vn).abs() < 1e-5, "alpha {alpha}: {r} against {vn}");
    }
}

/// Given an f32 order rounded to one, when evaluated, then the von Neumann path is exact.
#[test]
fn renyi_f32_order_rounds_to_one() {
    let rho = rho2::<f32>();
    let mut work = common::zeros(16);
    let vn = von_neumann_entropy(4, &rho, &mut work).unwrap();
    for alpha in [1.0_f32 - f32::EPSILON / 8.0, 1.0 + f32::EPSILON / 8.0] {
        assert_eq!(alpha.to_bits(), 1.0_f32.to_bits());
        let got = renyi_entropy(4, alpha, &rho, &mut work).unwrap();
        assert_eq!(got.to_bits(), vn.to_bits());
        assert_eq!(
            renyi_amplification(f64::from(alpha)).to_bits(),
            1.0_f64.to_bits()
        );
    }
}

/// D3.5: `shannon_entropy` of an empty slice, a negative entry and a NaN entry name `p`.
#[test]
fn shannon_errors() {
    assert_eq!(name_of(shannon_entropy::<f64>(&[])), "p");
    assert_eq!(name_of(shannon_entropy(&[0.5, -0.5, 1.0])), "p");
    assert_eq!(name_of(shannon_entropy(&[0.5, f64::NAN])), "p");
    assert_eq!(shannon_entropy(&[1.0, 0.0]).unwrap(), 0.0);
}

/// D3.1: d = 0 and d above `MAX_DIM` give `InvalidInput` d for purity.
#[test]
fn dimension_edges() {
    assert_eq!(name_of(purity::<f64>(0, &[])), "d");
    let big = vec![Complex::<f64>::zero(); 65 * 65];
    assert_eq!(name_of(purity(65, &big)), "d");
    let one = [Complex::new(1.0_f64, 0.0)];
    assert_eq!(purity(1, &one).unwrap(), 1.0);
}

/// D3.14: depolarize at p = 0, 1, -0.0 passes and p above 1 gives `InvalidInput` p.
#[test]
fn depolarize_p_edges() {
    let rho = rho2::<f64>();
    let mut out = common::zeros(16);
    for p in [0.0, 1.0, -0.0] {
        assert!(depolarize(4, p, &rho, &mut out).is_ok(), "p {p}");
    }
    assert_eq!(name_of(depolarize(4, 1.000_000_1, &rho, &mut out)), "p");
    depolarize(4, 1.0, &rho, &mut out).unwrap();
    assert!((out[0].re - 0.25).abs() < 1e-15);
}

/// D3.12: a too-short out slice gives `InvalidInput` out, a longer one keeps its tail.
#[test]
fn out_slice_lengths() {
    let rho = rho2::<f64>();
    let mut short = common::zeros(15);
    assert_eq!(name_of(depolarize(4, 0.5, &rho, &mut short)), "out");
    let mut long = vec![Complex::new(7.0_f64, 7.0); 19];
    depolarize(4, 0.5, &rho, &mut long).unwrap();
    assert!(
        long[16..]
            .iter()
            .all(|c| c.re.to_bits() == 7.0_f64.to_bits() && c.im.to_bits() == 7.0_f64.to_bits())
    );
}

/// D4.9: the partial trace of a Bell-diagonal-free product keeps the trace.
#[test]
fn partial_trace_keeps_trace() {
    let rho = rho2::<f64>();
    let mut out = common::zeros(4);
    partial_trace(2, 2, Subsystem::A, &rho, &mut out).unwrap();
    assert!((out[0].re + out[3].re - 1.0).abs() < 1e-15);
}

/// D2 statements: the fresh file holds a row for each function that SVERIF-2 skipped.
#[test]
fn fresh_file_covers_skipped_functions() {
    let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let cf = t.col("function");
    for name in [
        "hermitian_eigen",
        "psd_sqrt",
        "kron",
        "partial_trace",
        "qubit_channel_kraus",
        "apply_kraus",
        "choi_from_kraus",
        "superoperator_from_kraus",
        "ptm_from_kraus",
        "haar_state",
        "haar_unitary",
    ] {
        assert!(
            t.rows.iter().any(|r| r[cf] == name),
            "no fresh row for {name}"
        );
    }
}

/// The values that every float argument must refuse.
const BAD: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// A copy of `m` with entry `k` real part replaced by `v`.
fn bad_at(m: &[Complex<f64>], k: usize, v: f64) -> Vec<Complex<f64>> {
    let mut c = m.to_vec();
    c[k].re = v;
    c
}

/// D3.2, D3.3, D3.6 to D3.11: NaN, inf and -inf in any float argument name that argument.
#[test]
fn non_finite_inputs_name_the_argument() {
    let rho = rho2::<f64>();
    let rho1 = &rho[..4];
    let mut w = common::zeros::<f64>(256);
    let mut o = common::zeros::<f64>(64);
    let mut vals = [0.0_f64; 4];
    let mut vecs = common::zeros::<f64>(16);
    let mut tmp = common::zeros::<f64>(16);
    let mut real = [0.0_f64; 16];
    let id2 = [
        Complex::new(1.0, 0.0),
        Complex::zero(),
        Complex::zero(),
        Complex::new(1.0, 0.0),
    ];
    for v in BAD {
        let bad = bad_at(&rho, 0, v);
        let bad2 = bad_at(&id2, 0, v);
        let pairs: [(&str, String); 22] = [
            (
                "a",
                name_of(hermitian_eigenvalues(4, &bad, &mut vals, &mut w)),
            ),
            (
                "a",
                name_of(hermitian_eigen(4, &bad, &mut vals, &mut vecs, &mut w)),
            ),
            ("a", name_of(psd_sqrt(4, &bad, &mut o, &mut w))),
            ("a", name_of(kron(2, &bad2, 2, &id2, &mut o))),
            ("b", name_of(kron(2, &id2, 2, &bad2, &mut o))),
            (
                "rho",
                name_of(partial_trace(2, 2, Subsystem::A, &bad, &mut o)),
            ),
            (
                "p",
                name_of(qubit_channel_kraus(QubitChannel::BitFlip, v, &mut o)),
            ),
            (
                "kraus",
                name_of(apply_kraus(2, &bad2, &id2, &mut o, &mut w)),
            ),
            ("rho", name_of(apply_kraus(2, &id2, &bad2, &mut o, &mut w))),
            ("kraus", name_of(choi_from_kraus(2, &bad2, &mut o))),
            ("kraus", name_of(superoperator_from_kraus(2, &bad2, &mut o))),
            (
                "kraus",
                name_of(ptm_from_kraus(1, &bad2, &mut real, &mut w)),
            ),
            (
                "normals",
                name_of(haar_state(2, &[v, 0.0, 0.0, 0.0], &mut tmp)),
            ),
            ("normals", name_of(haar_unitary(2, &[v; 8], &mut tmp))),
            ("rho", name_of(purity(4, &bad))),
            ("rho", name_of(von_neumann_entropy(4, &bad, &mut w))),
            ("p", name_of(shannon_entropy(&[0.5, v]))),
            ("alpha", name_of(renyi_entropy(2, v, rho1, &mut w))),
            ("p", name_of(depolarize(4, v, &rho, &mut o))),
            ("rho", name_of(depolarize(4, 0.5, &bad, &mut o))),
            ("rho", name_of(negativity(2, 2, &bad, &mut w))),
            ("rho", name_of(concurrence(&bad, &mut w))),
        ];
        for (want, got) in pairs {
            assert_eq!(got, want, "value {v}");
        }
    }
}

/// D3.8: with two bad arguments the error names the first one in the order of the signature.
#[test]
fn first_bad_argument_is_named() {
    let rho = rho2::<f64>();
    let bad = bad_at(&rho, 0, f64::NAN);
    let mut o = common::zeros::<f64>(64);
    let mut w = common::zeros::<f64>(256);
    assert_eq!(name_of(depolarize(4, f64::NAN, &bad, &mut o)), "p");
    assert_eq!(name_of(depolarize(0, f64::NAN, &bad, &mut o)), "d");
    assert_eq!(
        name_of(renyi_entropy(2, f64::NAN, &bad[..4], &mut w)),
        "alpha"
    );
    let id2 = [
        Complex::new(1.0, 0.0),
        Complex::zero(),
        Complex::zero(),
        Complex::new(1.0, 0.0),
    ];
    let bad2 = bad_at(&id2, 0, f64::NAN);
    assert_eq!(name_of(kron(2, &bad2, 2, &bad2, &mut o)), "a");
    assert_eq!(name_of(kron(2, &id2, 2, &bad2, &mut o[..1])), "b");
}

/// D4: the Kronecker product of two states has trace one, and tracing a factor back out
/// returns the other one (partial trace of a product).
#[test]
fn kron_then_partial_trace_returns_factor() {
    let a = [
        Complex::new(0.5, 0.0),
        Complex::new(0.25, -0.125),
        Complex::new(0.25, 0.125),
        Complex::new(0.5, 0.0),
    ];
    let b = [
        Complex::new(0.25, 0.0),
        Complex::new(0.1, 0.05),
        Complex::new(0.1, -0.05),
        Complex::new(0.75, 0.0),
    ];
    let mut ab = common::zeros::<f64>(16);
    kron(2, &a, 2, &b, &mut ab).unwrap();
    let mut back = common::zeros::<f64>(4);
    partial_trace(2, 2, Subsystem::B, &ab, &mut back).unwrap();
    for (x, y) in back.iter().zip(&b) {
        assert!((x.re - y.re).abs() < 1e-15 && (x.im - y.im).abs() < 1e-15);
    }
    partial_trace(2, 2, Subsystem::A, &ab, &mut back).unwrap();
    for (x, y) in back.iter().zip(&a) {
        assert!((x.re - y.re).abs() < 1e-15 && (x.im - y.im).abs() < 1e-15);
    }
}

/// D4: every qubit channel is trace preserving: the Kraus operators satisfy sum K^dagger K = I.
#[test]
fn qubit_kraus_are_complete() {
    for kind in [
        QubitChannel::BitFlip,
        QubitChannel::PhaseFlip,
        QubitChannel::BitPhaseFlip,
        QubitChannel::Depolarizing,
        QubitChannel::AmplitudeDamping,
        QubitChannel::PhaseDamping,
    ] {
        let mut out = common::zeros::<f64>(16);
        let n = qubit_channel_kraus(kind, 0.3, &mut out).unwrap();
        let mut acc = [[0.0_f64; 2]; 2];
        for k in 0..n {
            for i in 0..2 {
                for j in 0..2 {
                    for r in 0..2 {
                        let (x, y) = (out[4 * k + 2 * r + i], out[4 * k + 2 * r + j]);
                        acc[i][j] += x.re * y.re + x.im * y.im;
                    }
                }
            }
        }
        assert!(
            (acc[0][0] - 1.0).abs() < 1e-14 && (acc[1][1] - 1.0).abs() < 1e-14,
            "{kind:?}"
        );
        assert!(acc[0][1].abs() < 1e-14, "{kind:?}");
    }
}

/// D4: a Haar state has norm one and a Haar unitary has unit columns.
#[test]
fn haar_outputs_are_normalised() {
    let mut s = common::zeros::<f64>(3);
    haar_state(3, &[0.3, -1.2, 0.8, 0.1, -0.5, 2.0], &mut s).unwrap();
    let n: f64 = s.iter().map(|z| z.re * z.re + z.im * z.im).sum();
    assert!((n - 1.0).abs() < 1e-14);
    let mut u = common::zeros::<f64>(4);
    haar_unitary(2, &[0.3, -1.2, 0.8, 0.1, -0.5, 2.0, 0.7, 1.1], &mut u).unwrap();
    for c in 0..2 {
        let n: f64 = (0..2)
            .map(|r| u[2 * r + c].re.powi(2) + u[2 * r + c].im.powi(2))
            .sum();
        assert!((n - 1.0).abs() < 1e-14);
    }
}

// ---- QINFO-SVERIF-FIX-R2-1: D3 error probes and D4 properties (finding F2) ----

type C = Complex<f64>;

fn c(re: f64, im: f64) -> C {
    Complex::new(re, im)
}

fn fd(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn diag(v: &[f64]) -> Vec<C> {
    let d = v.len();
    let mut m = vec![C::zero(); d * d];
    for (i, x) in v.iter().enumerate() {
        m[i * d + i] = c(*x, 0.0);
    }
    m
}

fn mat_mul(d: usize, a: &[C], b: &[C]) -> Vec<C> {
    let mut m = vec![C::zero(); d * d];
    for i in 0..d {
        for j in 0..d {
            let mut s = C::zero();
            for k in 0..d {
                s = s + a[i * d + k] * b[k * d + j];
            }
            m[i * d + j] = s;
        }
    }
    m
}

fn dagger(d: usize, a: &[C]) -> Vec<C> {
    let mut m = vec![C::zero(); d * d];
    for i in 0..d {
        for j in 0..d {
            m[j * d + i] = a[i * d + j].conj();
        }
    }
    m
}

fn trace(d: usize, a: &[C]) -> C {
    (0..d).fold(C::zero(), |s, i| s + a[i * d + i])
}

fn max_diff(a: &[C], b: &[C]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x.re - y.re).abs().max((x.im - y.im).abs()))
        .fold(0.0, f64::max)
}

/// A full-rank test state `A A^dagger / Tr` from a fixed deterministic matrix `A`
/// (a property input, not an oracle value).
fn state(d: usize, s: f64) -> Vec<C> {
    let mut a = vec![C::zero(); d * d];
    for i in 0..d {
        for j in 0..d {
            let (x, y) = (fd(i), fd(j));
            a[i * d + j] = c(
                libm::sin(1.3 * x + 0.7 * y + s) + if i == j { 1.5 } else { 0.0 },
                libm::cos(0.9 * x - 1.1 * y + 2.0 * s),
            );
        }
    }
    let m = mat_mul(d, &a, &dagger(d, &a));
    let t = trace(d, &m).re;
    m.iter().map(|z| c(z.re / t, z.im / t)).collect()
}

/// A unitary from `haar_unitary` with deterministic normals.
fn unitary(d: usize, s: f64) -> Vec<C> {
    let normals: Vec<f64> = (0..2 * d * d)
        .map(|k| libm::sin(fd(k) * 2.1 + s) + 0.3 * libm::cos(fd(k) * 0.37))
        .collect();
    let mut u = vec![C::zero(); d * d];
    haar_unitary(d, &normals, &mut u).unwrap();
    u
}

fn rotate(d: usize, u: &[C], rho: &[C]) -> Vec<C> {
    mat_mul(d, &mat_mul(d, u, rho), &dagger(d, u))
}

fn pure(v: &[C]) -> Vec<C> {
    let d = v.len();
    let mut m = vec![C::zero(); d * d];
    for i in 0..d {
        for j in 0..d {
            m[i * d + j] = v[i] * v[j].conj();
        }
    }
    m
}

fn bell() -> Vec<C> {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    pure(&[c(h, 0.0), C::zero(), C::zero(), c(h, 0.0)])
}

fn work() -> Vec<C> {
    common::zeros(4 * 64 * 64 + 64)
}

fn is_no_value<T: core::fmt::Debug>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

fn is_invalid<T: core::fmt::Debug>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

/// D3.6 (the "Cutoff" case): the crate has no `Cutoff` variant; the C7 cutoff
/// `c = 8 d eps max|lambda|` makes an eigenvalue below `-c` an `InvalidInput` of the matrix
/// argument, and one in `[-c, c]` counts as 0.
#[test]
fn cutoff_rejects_below_and_zeroes_inside() {
    let c2 = 16.0 * f64::EPSILON;
    let inside = diag(&[1.0, -c2 / 2.0]);
    let below = diag(&[1.0, -2.0 * c2]);
    let mut w = work();
    let mut out = common::zeros::<f64>(4);
    psd_sqrt(2, &inside, &mut out, &mut w).unwrap();
    assert!((out[0].re - 1.0).abs() < 1e-15 && out[3].re.abs() < 1e-300);
    assert_eq!(name_of(psd_sqrt(2, &below, &mut out, &mut w)), "a");
    assert!(von_neumann_entropy(2, &inside, &mut w).unwrap().abs() < 1e-15);
    assert_eq!(name_of(von_neumann_entropy(2, &below, &mut w)), "rho");
    assert!(renyi_entropy(2, 2.0, &inside, &mut w).unwrap().abs() < 1e-15);
    assert_eq!(name_of(renyi_entropy(2, 2.0, &below, &mut w)), "rho");
    let f = fidelity(2, &inside, &inside, &mut w).unwrap();
    assert!((f - 1.0).abs() < 1e-14, "{f}");
    assert!(is_invalid(&fidelity(2, &below, &inside, &mut w)));
    assert!(is_invalid(&fidelity(2, &diag(&[0.5, 0.5]), &below, &mut w)));
    let c4 = 32.0 * f64::EPSILON;
    let ok4 = diag(&[1.0, -c4 / 2.0, 0.0, 0.0]);
    let bad4 = diag(&[1.0, -2.0 * c4, 0.0, 0.0]);
    let r = concurrence(&ok4, &mut w).unwrap();
    assert!(r.abs() < 1e-12, "{r}");
    assert!(is_invalid(&concurrence(&bad4, &mut w)));
}

/// D3.8, D3.9: `NoValue` is reached from public calls: a zero Haar sample, dependent Haar
/// columns (a zero column), a zero trace norm in `log_negativity`, and `rho` outside the support of `sigma`.
/// The 64-sweep Jacobi limit is not reached by any input tried (no probe can force it).
#[test]
fn no_value_is_reachable() {
    let mut psi = common::zeros::<f64>(2);
    assert!(is_no_value(&haar_state(2, &[0.0; 4], &mut psi)));
    assert!(is_no_value(&haar_state(
        2,
        &[0.0, -0.0, 0.0, 0.0],
        &mut psi
    )));
    let mut u = common::zeros::<f64>(4);
    let same = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    assert!(is_no_value(&haar_unitary(2, &same, &mut u)));
    let mut w = work();
    let zero = vec![C::zero(); 16];
    assert!(is_no_value(&log_negativity(2, 2, &zero, &mut w)));
    let (r, s) = (diag(&[1.0, 0.0]), diag(&[0.0, 1.0]));
    assert!(is_no_value(&relative_entropy(2, &r, &s, &mut w)));
    // The other side of each branch gives a value.
    assert!(haar_state(2, &[0.0, 0.0, 1e-100, 0.0], &mut psi).is_ok());
    assert!(relative_entropy(2, &s, &diag(&[0.5, 0.5]), &mut w).is_ok());
    assert!(log_negativity(2, 2, &bell(), &mut w).is_ok());
}

/// D3.7: a Hermitian defect of 32 eps m passes, 128 eps m fails, and the lower triangle is used.
#[test]
fn hermitian_tolerance_edges() {
    let m = 0.5;
    let at = |e: f64| vec![c(m, 0.0), C::zero(), c(e, 0.0), c(m, 0.0)];
    let mut w = work();
    let mut vals = [0.0_f64; 2];
    hermitian_eigenvalues(2, &at(32.0 * f64::EPSILON * m), &mut vals, &mut w).unwrap();
    assert!(is_invalid(&hermitian_eigenvalues(
        2,
        &at(128.0 * f64::EPSILON * m),
        &mut vals,
        &mut w
    )));
    assert!(is_invalid(&von_neumann_entropy(
        2,
        &at(128.0 * f64::EPSILON * m),
        &mut w
    )));
    // Upper entry off by 32 eps m and lower 0: the lower triangle wins, so the result
    // equals that of the diagonal matrix.
    let upper = vec![
        c(m, 0.0),
        c(32.0 * f64::EPSILON * m, 0.0),
        C::zero(),
        c(m, 0.0),
    ];
    hermitian_eigenvalues(2, &upper, &mut vals, &mut w).unwrap();
    assert!((vals[0] - m).abs() < 1e-300 && (vals[1] - m).abs() < 1e-300);
}

/// D3.10: subnormal and largest finite scales give finite eigenvalues (or an error), never NaN
/// with Ok.
#[test]
fn extreme_scales_stay_finite() {
    let mut w = work();
    for s in [1e-310_f64, 1e300] {
        let a = [c(s, 0.0), c(s / 2.0, 0.0), c(s / 2.0, 0.0), c(s, 0.0)];
        let mut vals = [0.0_f64; 2];
        if hermitian_eigenvalues(2, &a, &mut vals, &mut w).is_ok() {
            assert!(vals.iter().all(|v| v.is_finite()), "{s}: {vals:?}");
            assert!((vals[1] - 1.5 * s).abs() <= 1e-12 * s, "{s}: {vals:?}");
        }
    }
    let mut w32 = common::zeros::<f32>(64);
    for s in [1e-40_f32, 1e38] {
        let a = [
            Complex::new(s, 0.0),
            Complex::new(s / 2.0, 0.0),
            Complex::new(s / 2.0, 0.0),
            Complex::new(s, 0.0),
        ];
        let mut vals = [0.0_f32; 2];
        if hermitian_eigenvalues(2, &a, &mut vals, &mut w32).is_ok() {
            assert!(vals.iter().all(|v| v.is_finite()), "{s}: {vals:?}");
            assert!((vals[1] - 1.5 * s).abs() <= 1e-5 * s, "{s}: {vals:?}");
        }
    }
}

/// D3.11: f32 entries near 2e19 (squares overflow f32) give the f64 eigenvalues within the
/// f32 tolerance, or an error.
#[test]
fn f32_square_overflow_is_handled() {
    let x = 2e19_f32;
    let a = [
        Complex::new(x, 0.0),
        Complex::new(x, 0.5 * x),
        Complex::new(x, -0.5 * x),
        Complex::new(-x, 0.0),
    ];
    let a64: Vec<C> = a
        .iter()
        .map(|z| c(f64::from(z.re), f64::from(z.im)))
        .collect();
    let (mut v32, mut v64) = ([0.0_f32; 2], [0.0_f64; 2]);
    hermitian_eigenvalues(2, &a64, &mut v64, &mut work()).unwrap();
    if hermitian_eigenvalues(2, &a, &mut v32, &mut common::zeros(64)).is_ok() {
        for (p, q) in v32.iter().zip(&v64) {
            let rel = (f64::from(*p) - q).abs() / q.abs();
            assert!(rel < 64.0 * f64::from(f32::EPSILON), "{p} against {q}");
        }
    }
}

/// D3.13: short or ragged kraus, ket and rho slices name the slice.
#[test]
fn slice_lengths_name_the_slice() {
    let rho = diag(&[0.5, 0.5]);
    let mut out = common::zeros::<f64>(4);
    let mut w = work();
    assert_eq!(
        name_of(apply_kraus(2, &[], &rho, &mut out, &mut w)),
        "kraus"
    );
    let ragged = vec![C::one(); 5];
    assert_eq!(
        name_of(apply_kraus(2, &ragged, &rho, &mut out, &mut w)),
        "kraus"
    );
    let mut big = common::zeros::<f64>(16);
    assert_eq!(name_of(choi_from_kraus(2, &ragged, &mut big)), "kraus");
    assert_eq!(name_of(choi_from_kraus::<f64>(2, &[], &mut big)), "kraus");
    let ket = vec![C::one(); 2];
    let mut d3 = common::zeros::<f64>(9);
    assert_eq!(name_of(density_from_ket(3, &ket, &mut d3)), "ket");
    assert_eq!(name_of(purity(2, &rho[..3])), "rho");
    assert_eq!(name_of(von_neumann_entropy(2, &rho[..3], &mut w)), "rho");
}

/// D3.15: `pauli_expectation` takes 1 to 6 paulis; `ptm_from_kraus` takes 1 to 3 qubits.
#[test]
fn pauli_and_ptm_count_edges() {
    let rho = diag(&[1.0, 0.0]);
    assert_eq!(name_of(pauli_expectation(&[], &rho)), "paulis");
    assert_eq!(name_of(pauli_expectation(&[Pauli::Z; 7], &rho)), "paulis");
    let z1 = pauli_expectation(&[Pauli::Z], &rho).unwrap();
    assert!((z1 - 1.0).abs() < 1e-15);
    let mut big = vec![C::zero(); 64 * 64];
    big[0] = C::one();
    let z6 = pauli_expectation(&[Pauli::Z; 6], &big).unwrap();
    assert!((z6 - 1.0).abs() < 1e-15);
    let mut w = work();
    for n in [0_usize, 4] {
        let mut out = vec![0.0_f64; 16];
        assert_eq!(
            name_of(ptm_from_kraus(n, &diag(&[1.0, 1.0]), &mut out, &mut w)),
            "n_qubits"
        );
    }
    for n in 1..=3_usize {
        let d: usize = 1 << n;
        let mut out = vec![0.0_f64; d.pow(4)];
        let id = diag(&vec![1.0; d]);
        ptm_from_kraus(n, &id, &mut out, &mut w).unwrap();
        assert!((out[0] - 1.0).abs() < 1e-14, "n {n}");
    }
}

/// D3.16: both sides of the branch switches: a diagonal input (no Jacobi rotation) and a dense
/// one; rank-deficient and full-rank inputs to fidelity and concurrence.
#[test]
fn branch_switches_both_sides() {
    let mut w = work();
    let mut vals = [0.0_f64; 3];
    hermitian_eigenvalues(3, &diag(&[0.3, 0.1, 0.6]), &mut vals, &mut w).unwrap();
    assert!((vals[0] - 0.1).abs() < 1e-16 && (vals[2] - 0.6).abs() < 1e-16);
    let dense = state(3, 0.4);
    hermitian_eigenvalues(3, &dense, &mut vals, &mut w).unwrap();
    assert!((vals.iter().sum::<f64>() - 1.0).abs() < 1e-14);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let (zero, plus) = (diag(&[1.0, 0.0]), pure(&[c(h, 0.0), c(h, 0.0)]));
    let f = fidelity(2, &zero, &plus, &mut w).unwrap();
    assert!((f - 0.5).abs() < 1e-14, "pure: {f}");
    let f = fidelity(2, &zero, &diag(&[0.5, 0.5]), &mut w).unwrap();
    assert!((f - 0.5).abs() < 1e-14, "mixed: {f}");
    let cb = concurrence(&bell(), &mut w).unwrap();
    assert!((cb - 1.0).abs() < 1e-12, "{cb}");
    let cm = concurrence(&diag(&[0.25; 4]), &mut w).unwrap();
    assert!(cm.abs() < 1e-12, "{cm}");
}

/// D3.17: the zero matrix and negative-zero entries give a value or an error, never NaN with
/// Ok; a negative zero gives the same result as a positive zero.
#[test]
fn zero_and_negative_zero_inputs() {
    let mut w = work();
    for z in [0.0_f64, -0.0] {
        let m2 = vec![c(z, z); 4];
        let m4 = vec![c(z, z); 16];
        let mut out = common::zeros::<f64>(16);
        let mut scalars = vec![
            purity(2, &m2),
            von_neumann_entropy(2, &m2, &mut w),
            renyi_entropy(2, 2.0, &m2, &mut w),
            fidelity(2, &m2, &m2, &mut w),
            trace_distance(2, &m2, &m2, &mut w),
            bures_distance(2, &m2, &m2, &mut w),
            negativity(2, 2, &m4, &mut w),
            concurrence(&m4, &mut w),
            entanglement_of_formation(&m4, &mut w),
        ];
        scalars.push(psd_sqrt(2, &m2, &mut out, &mut w).map(|()| out[0].re));
        for (k, r) in scalars.into_iter().enumerate() {
            if let Ok(v) = r {
                assert!(!v.is_nan(), "call {k} with zero {z}");
            }
        }
        let mut rho = diag(&[0.25, 0.75]);
        rho[1] = c(z, z);
        rho[2] = c(z, -z);
        let a = von_neumann_entropy(2, &rho, &mut w).unwrap();
        let b = von_neumann_entropy(2, &diag(&[0.25, 0.75]), &mut w).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

/// D4.1: eigenvalues are real, ascend, sum to the trace and multiply to the determinant.
#[test]
fn d4_1_eigenvalues() {
    let mut w = work();
    for s in [0.1, 0.7, 1.9] {
        let a = state(3, s);
        let mut vals = [0.0_f64; 3];
        let mut vecs = common::zeros::<f64>(9);
        hermitian_eigen(3, &a, &mut vals, &mut vecs, &mut w).unwrap();
        assert!(vals[0] <= vals[1] && vals[1] <= vals[2]);
        assert!((vals.iter().sum::<f64>() - trace(3, &a).re).abs() < 1e-14);
        let g = |i: usize, j: usize| a[i * 3 + j];
        let det = g(0, 0) * (g(1, 1) * g(2, 2) - g(1, 2) * g(2, 1))
            - g(0, 1) * (g(1, 0) * g(2, 2) - g(1, 2) * g(2, 0))
            + g(0, 2) * (g(1, 0) * g(2, 1) - g(1, 1) * g(2, 0));
        assert!((vals.iter().product::<f64>() - det.re).abs() < 1e-14);
        assert!(det.im.abs() < 1e-14);
    }
}

/// D4.2, D4.3, D4.4: purity, von Neumann and Renyi bounds, extremes and additivity.
#[test]
fn d4_2_to_4_purity_and_entropies() {
    let mut w = work();
    for d in [2_usize, 3, 4] {
        let rho = state(d, 0.3);
        let p = purity(d, &rho).unwrap();
        assert!(p >= 1.0 / fd(d) - 1e-14 && p <= 1.0 + 1e-14);
        let mixed = diag(&vec![1.0 / fd(d); d]);
        assert!((purity(d, &mixed).unwrap() - 1.0 / fd(d)).abs() < 1e-14);
        let mut v = vec![C::zero(); d];
        v[d - 1] = C::one();
        assert!((purity(d, &pure(&v)).unwrap() - 1.0).abs() < 1e-14);
        let s = von_neumann_entropy(d, &rho, &mut w).unwrap();
        assert!((-1e-14..=libm::log2(fd(d)) + 1e-14).contains(&s));
        assert!(von_neumann_entropy(d, &pure(&v), &mut w).unwrap().abs() < 1e-14);
        let smax = von_neumann_entropy(d, &mixed, &mut w).unwrap();
        assert!((smax - libm::log2(fd(d))).abs() < 1e-14);
        let mut last = f64::INFINITY;
        for alpha in [0.25, 0.5, 0.99, 1.0, 1.01, 2.0, 5.0] {
            let r = renyi_entropy(d, alpha, &rho, &mut w).unwrap();
            assert!(r <= last + 1e-13, "d {d} alpha {alpha}");
            last = r;
            let rm = renyi_entropy(d, alpha, &mixed, &mut w).unwrap();
            assert!((rm - libm::log2(fd(d))).abs() < 1e-13);
        }
    }
    let (a, b) = (state(2, 0.2), state(3, 1.1));
    let mut ab = common::zeros::<f64>(36);
    kron(2, &a, 3, &b, &mut ab).unwrap();
    let sab = von_neumann_entropy(6, &ab, &mut w).unwrap();
    let sum =
        von_neumann_entropy(2, &a, &mut w).unwrap() + von_neumann_entropy(3, &b, &mut w).unwrap();
    assert!((sab - sum).abs() < 1e-13);
}

/// D4.5: relative entropy is 0 on equal states, non-negative and additive.
#[test]
fn d4_5_relative_entropy() {
    let mut w = work();
    let (r, s) = (state(2, 0.2), state(2, 1.4));
    assert!(relative_entropy(2, &r, &r, &mut w).unwrap().abs() < 1e-13);
    let d1 = relative_entropy(2, &r, &s, &mut w).unwrap();
    assert!(d1 > 0.0);
    let (r2, s2) = (state(2, 0.9), state(2, 2.3));
    let d2 = relative_entropy(2, &r2, &s2, &mut w).unwrap();
    let (mut rr, mut ss) = (common::zeros::<f64>(16), common::zeros::<f64>(16));
    kron(2, &r, 2, &r2, &mut rr).unwrap();
    kron(2, &s, 2, &s2, &mut ss).unwrap();
    let d12 = relative_entropy(4, &rr, &ss, &mut w).unwrap();
    assert!((d12 - d1 - d2).abs() < 1e-12, "{d12} {d1} {d2}");
}

/// D4.6, D4.7, D4.8: fidelity, trace distance and Bures distance properties.
#[test]
fn d4_6_to_8_distances() {
    let mut w = work();
    let d = 3;
    let (r, s, t) = (state(d, 0.2), state(d, 1.4), state(d, 2.6));
    let u = unitary(d, 0.5);
    let f = fidelity(d, &r, &s, &mut w).unwrap();
    assert!((0.0..=1.0).contains(&f));
    assert!((f - fidelity(d, &s, &r, &mut w).unwrap()).abs() < 1e-13);
    assert!((fidelity(d, &r, &r, &mut w).unwrap() - 1.0).abs() < 1e-13);
    let fu = fidelity(d, &rotate(d, &u, &r), &rotate(d, &u, &s), &mut w).unwrap();
    assert!((f - fu).abs() < 1e-13);
    let td = |x: &[C], y: &[C], w: &mut Vec<C>| trace_distance(d, x, y, w).unwrap();
    let t_rs = td(&r, &s, &mut w);
    assert!((0.0..=1.0).contains(&t_rs));
    assert!((t_rs - td(&s, &r, &mut w)).abs() < 1e-15);
    assert!(t_rs <= td(&r, &t, &mut w) + td(&t, &s, &mut w) + 1e-15);
    let sf = libm::sqrt(f);
    assert!(1.0 - sf <= t_rs + 1e-14 && t_rs <= libm::sqrt(1.0 - f) + 1e-14);
    let bd = |x: &[C], y: &[C], w: &mut Vec<C>| bures_distance(d, x, y, w).unwrap();
    let b_rs = bd(&r, &s, &mut w);
    assert!(b_rs > 0.0 && (b_rs - bd(&s, &r, &mut w)).abs() < 1e-14);
    assert!(bd(&r, &r, &mut w) < 1e-7);
    assert!(b_rs <= bd(&r, &t, &mut w) + bd(&t, &s, &mut w) + 1e-14);
}

/// D4.10, D4.11, D4.12: partial transpose, negativity, concurrence and entanglement of formation.
#[test]
fn d4_10_to_12_entanglement() {
    let mut w = work();
    let rho = state(4, 0.8);
    let (mut once, mut twice) = (common::zeros::<f64>(16), common::zeros::<f64>(16));
    partial_transpose(2, 2, Subsystem::B, &rho, &mut once).unwrap();
    partial_transpose(2, 2, Subsystem::B, &once, &mut twice).unwrap();
    assert!(max_diff(&rho, &twice) < 1e-300);
    let (mut p1, mut p2) = (common::zeros::<f64>(4), common::zeros::<f64>(4));
    partial_trace(2, 2, Subsystem::A, &rho, &mut p1).unwrap();
    partial_trace(2, 2, Subsystem::A, &once, &mut p2).unwrap();
    assert!(max_diff(&p1, &p2) < 1e-15);
    let mut product = common::zeros::<f64>(16);
    kron(2, &state(2, 0.1), 2, &state(2, 0.6), &mut product).unwrap();
    assert!(negativity(2, 2, &product, &mut w).unwrap().abs() < 1e-14);
    let nb = negativity(2, 2, &bell(), &mut w).unwrap();
    assert!((nb - 0.5).abs() < 1e-14);
    for x in [&rho, &bell()] {
        let n = negativity(2, 2, x, &mut w).unwrap();
        let ln = log_negativity(2, 2, x, &mut w).unwrap();
        assert!((ln - libm::log2(1.0 + 2.0 * n)).abs() < 1e-13);
    }
    assert!((concurrence(&bell(), &mut w).unwrap() - 1.0).abs() < 1e-12);
    assert!(concurrence(&product, &mut w).unwrap().abs() < 1e-7);
    let mut last = (-1.0, -1.0);
    for p in [0.0, 0.3, 0.5, 0.7, 0.9, 1.0] {
        let mut m = bell()
            .iter()
            .map(|z| c(p * z.re, p * z.im))
            .collect::<Vec<_>>();
        for i in 0..4 {
            m[i * 4 + i] = m[i * 4 + i] + c((1.0 - p) / 4.0, 0.0);
        }
        let cc = concurrence(&m, &mut w).unwrap();
        let e = entanglement_of_formation(&m, &mut w).unwrap();
        assert!((0.0..=1.0 + 1e-12).contains(&cc) && (0.0..=1.0 + 1e-12).contains(&e));
        assert!(cc >= last.0 - 1e-12 && e >= last.1 - 1e-12, "p {p}");
        last = (cc, e);
    }
}

/// D4.13, D4.14: Bloch round trip and Pauli expectations.
#[test]
fn d4_13_14_bloch_and_pauli() {
    let rho = state(2, 0.7);
    let r = bloch_vector(&rho).unwrap();
    assert!(r.iter().map(|x| x * x).sum::<f64>() <= 1.0 + 1e-14);
    let mut back = common::zeros::<f64>(4);
    density_from_bloch(r, &mut back).unwrap();
    assert!(max_diff(&rho, &back) < 1e-15);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let rp = bloch_vector(&pure(&[c(h, 0.0), c(0.0, h)])).unwrap();
    assert!((rp.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-14);
    let x = pauli_expectation(&[Pauli::X], &rho).unwrap();
    let y = pauli_expectation(&[Pauli::Y], &rho).unwrap();
    let z = pauli_expectation(&[Pauli::Z], &rho).unwrap();
    assert!((x - r[0]).abs() < 1e-15 && (y - r[1]).abs() < 1e-15 && (z - r[2]).abs() < 1e-15);
    let rho4 = state(4, 1.3);
    let id = pauli_expectation(&[Pauli::I, Pauli::I], &rho4).unwrap();
    assert!((id - trace(4, &rho4).re).abs() < 1e-15);
    for p in [Pauli::X, Pauli::Y, Pauli::Z] {
        let e = pauli_expectation(&[p, Pauli::Z], &rho4).unwrap();
        assert!((-1.0..=1.0).contains(&e));
    }
}

/// D4.15, D4.16: `apply_kraus` keeps trace and positivity; depolarize at 0 and 1; the Choi
/// matrix of a trace-preserving channel traces to I over the output.
#[test]
fn d4_15_16_channels() {
    let mut w = work();
    let rho = state(2, 0.4);
    let mut k = common::zeros::<f64>(16);
    let n = qubit_channel_kraus(QubitChannel::AmplitudeDamping, 0.35, &mut k).unwrap();
    let mut out = common::zeros::<f64>(4);
    apply_kraus(2, &k[..4 * n], &rho, &mut out, &mut w).unwrap();
    assert!((trace(2, &out).re - 1.0).abs() < 1e-15);
    let mut vals = [0.0_f64; 2];
    hermitian_eigenvalues(2, &out, &mut vals, &mut w).unwrap();
    assert!(vals[0] >= -1e-15);
    let d = 3;
    let rho3 = state(d, 0.4);
    let mut o3 = common::zeros::<f64>(9);
    depolarize(d, 0.0, &rho3, &mut o3).unwrap();
    assert!(max_diff(&rho3, &o3) < 1e-15);
    depolarize(d, 1.0, &rho3, &mut o3).unwrap();
    assert!(max_diff(&diag(&[1.0 / 3.0; 3]), &o3) < 1e-15);
    let mut choi = common::zeros::<f64>(16);
    choi_from_kraus(2, &k[..4 * n], &mut choi).unwrap();
    let mut pt = common::zeros::<f64>(4);
    partial_trace(2, 2, Subsystem::A, &choi, &mut pt).unwrap();
    assert!(max_diff(&pt, &diag(&[1.0, 1.0])) < 1e-15);
}

/// D4.17, D4.18: Kraus to Choi round trip, the reshuffle between Choi and superoperator, and the
/// first PTM row of a trace-preserving channel.
#[test]
fn d4_17_18_representations() {
    let mut w = work();
    let mut k = common::zeros::<f64>(16);
    let n = qubit_channel_kraus(QubitChannel::Depolarizing, 0.4, &mut k).unwrap();
    let k = &k[..4 * n];
    let (mut j, mut s) = (common::zeros::<f64>(16), common::zeros::<f64>(16));
    choi_from_kraus(2, k, &mut j).unwrap();
    superoperator_from_kraus(2, k, &mut s).unwrap();
    for i in 0..2 {
        for jj in 0..2 {
            for kk in 0..2 {
                for l in 0..2 {
                    let a = s[(jj * 2 + i) * 4 + (l * 2 + kk)];
                    let b = j[(kk * 2 + i) * 4 + (l * 2 + jj)];
                    assert!(max_diff(&[a], &[b]) < 1e-15);
                }
            }
        }
    }
    let mut back = common::zeros::<f64>(64);
    let m = kraus_from_choi(2, &j, &mut back, &mut w).unwrap();
    let mut j2 = common::zeros::<f64>(16);
    choi_from_kraus(2, &back[..4 * m], &mut j2).unwrap();
    assert!(max_diff(&j, &j2) < 1e-14);
    let mut ptm = vec![0.0_f64; 16];
    ptm_from_kraus(1, k, &mut ptm, &mut w).unwrap();
    assert!((ptm[0] - 1.0).abs() < 1e-15 && ptm[1..4].iter().all(|x| x.abs() < 1e-15));
}

/// D4.19, D4.20: Haar unitaries are unitary and deterministic; spectral functions are
/// invariant under rotation, and f32 agrees with f64 within the f32 tolerance.
#[test]
fn d4_19_20_haar_and_invariance() {
    let d = 4;
    let u = unitary(d, 0.9);
    let g = mat_mul(d, &dagger(d, &u), &u);
    assert!(max_diff(&g, &diag(&[1.0; 4])) < 64.0 * f64::EPSILON);
    assert!(max_diff(&u, &unitary(d, 0.9)) < 1e-300);
    let mut w = work();
    let rho = state(d, 0.25);
    let rot = rotate(d, &u, &rho);
    let a = von_neumann_entropy(d, &rho, &mut w).unwrap();
    let b = von_neumann_entropy(d, &rot, &mut w).unwrap();
    assert!((a - b).abs() < 1e-13);
    assert!((purity(d, &rho).unwrap() - purity(d, &rot).unwrap()).abs() < 1e-14);
    let r2 = |x: &[C], w: &mut Vec<C>| renyi_entropy(d, 2.0, x, w).unwrap();
    assert!((r2(&rho, &mut w) - r2(&rot, &mut w)).abs() < 1e-13);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f32 copy of an f64 test state"
    )]
    let rho32: Vec<Complex<f32>> = rho
        .iter()
        .map(|z| Complex::new(z.re as f32, z.im as f32))
        .collect();
    let a32 = von_neumann_entropy(d, &rho32, &mut common::zeros(4 * d * d + 64)).unwrap();
    assert!((f64::from(a32) - a).abs() < 256.0 * f64::from(f32::EPSILON));
}
