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
    if !repository_paths_available(&["spec"]) {
        return;
    }
    let source = std::fs::read_to_string(root().join("src/entropy.rs")).unwrap();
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
            std::fs::read_to_string(root().join("spec/entropy.yaml"))
                .unwrap()
                .contains(text),
            "missing spec guidance: {text}"
        );
    }
}

/// Given the plan, when read, then existing extensions appear in the present inventory.
#[test]
fn plan_lists_implemented_extensions() {
    if !repository_paths_available(&["PLAN.md"]) {
        return;
    }
    let plan = std::fs::read_to_string(root().join("PLAN.md")).unwrap();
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
        let dims = common::sizes(&row[ci]);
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
        let got = run::<T>(&r[cf], &r[cv], &common::sizes(&r[ci]), &a);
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

/// Coarse agreement of route X (numpy and scipy, float64) with route O: the `X_TOL` of
/// `tools/oracle/gen_fixtures.py`.
const X_TOL: f64 = 1e-6;

/// Given scipy was importable when the fresh rows were drawn, when the route X values are read,
/// then every row of a function with an X route has one, and it agrees with route O within
/// `X_TOL * scale` (scale as in `tools/oracle/gen_fixtures.py` `scale_of`).
#[test]
fn fresh_points_route_x() {
    let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, ca, co, cx) = (t.col("function"), t.col("args"), t.col("o"), t.col("x"));
    let (mut failures, mut checked) = (Vec::new(), 0_usize);
    for r in &t.rows {
        let no_x_route = r[cf] == "qubit_channel_kraus";
        if r[cx] == "-" {
            if !no_x_route {
                failures.push(format!("{} {}: no route X value", r[cf], r[ca]));
            }
            continue;
        }
        let (a, o, x) = (
            common::nums(&r[ca]),
            common::nums(&r[co]),
            common::nums(&r[cx]),
        );
        let skip = match r[cf].as_str() {
            "renyi_entropy" | "depolarize" => 1,
            "haar_state" | "haar_unitary" => a.len(),
            _ => 0,
        };
        let norm = a[skip..].iter().map(|v| v * v).sum::<f64>().sqrt();
        let scale = o.iter().fold(1.0_f64.max(norm), |m, v| m.max(v.abs()));
        let err = if x.len() == o.len() {
            x.iter()
                .zip(&o)
                .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()))
        } else {
            f64::INFINITY
        };
        if !common::within(err, X_TOL * scale) {
            failures.push(format!("{} {}: route X error {err:e}", r[cf], r[ca]));
        }
        checked += 1;
    }
    common::finish("fresh_points.tsv route X", &failures);
    assert!(checked >= 90, "only {checked} route X rows");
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

// Fix R2-2 (finding F2): checks of D1.8, D1.9, D6.4, D7.2, D7.4 and D7.5.

/// The repository root of the crate.
fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the files under `dir` with one of `exts`, skipping build and package folders.
fn files_under(dir: &std::path::Path, exts: &[&str], out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "target" | "node_modules" | "pkg" | ".venv") {
                files_under(&path, exts, out);
            }
        } else if path
            .extension()
            .is_some_and(|e| exts.iter().any(|x| e == *x))
        {
            out.push(path);
        }
    }
}

/// Returns the list of names of a `key: [a, b]` line of a spec.
fn spec_list(text: &str, key: &str) -> Vec<String> {
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("{key}:")))
        .unwrap_or_else(|| panic!("spec has no {key}"));
    let value = line.split_once(':').unwrap().1.trim();
    value
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Returns the spec files.
fn specs() -> Vec<(String, String)> {
    let mut paths = Vec::new();
    files_under(&root().join("spec"), &["yaml"], &mut paths);
    paths.sort();
    paths
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap();
            (p.display().to_string(), text)
        })
        .collect()
}

/// Takes any value that implements the core error trait.
fn as_core_error(e: &dyn core::error::Error) -> String {
    e.to_string()
}

/// Given src/{float,complex,error,types}.rs, when the item list is compared with D1.8, then
/// every type, method, operator, variant and constant of D1.8 exists.
#[test]
fn d1_8_core_items_exist() {
    let z = Complex::new(3.0_f64, -4.0);
    assert_eq!(Complex::real(2.0_f64), Complex::new(2.0, 0.0));
    assert_eq!(Complex::<f64>::zero() + Complex::one(), Complex::one());
    assert_eq!(z.conj(), Complex::new(3.0, 4.0));
    assert_eq!(z.norm_sqr(), 25.0);
    assert_eq!(z.abs(), 5.0);
    assert_eq!(z.scale(2.0), Complex::new(6.0, -8.0));
    assert!(z.is_finite());
    assert_eq!(z - z, Complex::zero());
    assert_eq!(z * Complex::one(), z);
    assert_eq!(-z, Complex::new(-3.0, 4.0));
    assert_eq!(ricemath_qinfo::MAX_DIM, 64);
    let invalid = Error::InvalidInput {
        name: "rho",
        reason: "r",
    };
    let none = Error::NoValue { reason: "r" };
    assert!(as_core_error(&invalid).contains("rho"));
    assert!(as_core_error(&none).starts_with("no value"));
    let _ = (Subsystem::A, Pauli::X, QubitChannel::Depolarizing);
    let float = std::fs::read_to_string(root().join("src/float.rs")).unwrap();
    assert!(float.contains("+ private::Sealed"));
    assert_eq!(float.matches("impl Sealed for").count(), 2);
    assert!(float.contains("impl Sealed for f32") && float.contains("impl Sealed for f64"));
    let error = std::fs::read_to_string(root().join("src/error.rs")).unwrap();
    assert!(error.contains("#[non_exhaustive]\npub enum Error"));
}

/// Given the spec files, when each `module` field is compared with D1.9, then every spec
/// names a public module of src/lib.rs that holds each function of the spec.
#[test]
fn d1_9_spec_modules_exist() {
    if !repository_paths_available(&["spec"]) {
        return;
    }
    let lib = std::fs::read_to_string(root().join("src/lib.rs")).unwrap();
    let all = specs();
    assert_eq!(all.len(), 21, "spec file count");
    for (path, text) in all {
        assert!(text.contains("\nstatus: implemented"), "{path}: status");
        let module = text
            .lines()
            .find_map(|l| l.strip_prefix("module:"))
            .unwrap_or_else(|| panic!("{path}: no module"))
            .trim();
        assert!(
            lib.contains(&format!("pub mod {module};")),
            "{path}: {module}"
        );
        let source = std::fs::read_to_string(root().join(format!("src/{module}.rs"))).unwrap();
        for name in spec_list(&text, "functions") {
            assert!(
                source.contains(&format!("pub fn {name}")),
                "{path}: {name} not in src/{module}.rs"
            );
        }
    }
}

/// Given D6.4, when each public function of src/ is read, then its doc has an Examples
/// section with a code block (the doctests run them).
#[test]
fn d6_4_every_public_function_has_an_example() {
    let mut paths = Vec::new();
    files_under(&root().join("src"), &["rs"], &mut paths);
    let mut count = 0;
    for path in paths {
        // Generated forms inherit the documentation of their plain functions.
        if path.starts_with(root().join("src/generated")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut doc = Vec::new();
            for prev in lines[..i].iter().rev() {
                let p = prev.trim_start();
                if p.starts_with("///") {
                    doc.push(p);
                } else if !p.starts_with("#[") {
                    break;
                }
            }
            let doc = doc.join("\n");
            assert!(
                doc.contains("# Examples") && doc.contains("```"),
                "{}:{}: no example",
                path.display(),
                i + 1
            );
            count += 1;
        }
    }
    assert!(count >= 63, "public functions found: {count}");
}

/// Given D7.2, when the oracle sources are read, then no import names the crate or a binding.
#[test]
fn d7_2_oracle_does_not_import_the_crate() {
    if !repository_paths_available(&["tools/oracle"]) {
        return;
    }
    let mut paths = Vec::new();
    files_under(&root().join("tools/oracle"), &["py"], &mut paths);
    assert!(paths.len() >= 3, "oracle files: {}", paths.len());
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let t = line.trim_start();
            if t.starts_with("import ") || t.starts_with("from ") {
                assert!(
                    !t.contains("ricemath") && !t.contains("qinfo"),
                    "{}: {t}",
                    path.display()
                );
            }
        }
    }
}

/// Given D7.4, when the tests of Rust, C, Go, Python and wasm are read, then no test is
/// ignored or skipped.
#[test]
fn d7_4_no_ignored_or_skipped_test() {
    if !repository_paths_available(&["capi", "go", "python", "wasm"]) {
        return;
    }
    // The markers are built at run time so that this file does not match itself.
    let markers = [
        format!("#[{}", "ignore"),
        format!("t.{}(", "Skip"),
        format!("t.{}Now(", "Skip"),
        format!("pytest.mark.{}", "skip"),
        format!("unittest.{}", "skip"),
        format!("it.{}(", "skip"),
        format!("test.{}(", "skip"),
        format!("describe.{}(", "skip"),
    ];
    let mut paths = Vec::new();
    for dir in ["tests", "capi", "go", "python", "wasm"] {
        files_under(
            &root().join(dir),
            &["rs", "c", "h", "go", "py", "js", "mjs", "ts"],
            &mut paths,
        );
    }
    assert!(paths.len() > 20, "files read: {}", paths.len());
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for m in &markers {
            assert!(!text.contains(m.as_str()), "{}: {m}", path.display());
        }
    }
}

/// Returns the (function, variant, case, ints, args) keys of the rows of a fixture file.
fn fixture_keys(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').take(5).collect::<Vec<_>>().join("\t"))
        .collect()
}

/// Given D7.5, when the fixtures are read, then the f64 and f32 files hold the same inputs
/// and every function of every spec has a row in both types.
#[test]
fn d7_5_fixtures_cover_every_spec_function() {
    if !repository_paths_available(&["spec"]) {
        return;
    }
    let mut pairs = vec![(
        std::fs::read_to_string(root().join("tests/fixtures/values.tsv")).unwrap(),
        std::fs::read_to_string(root().join("tests/fixtures/values_f32.tsv")).unwrap(),
    )];
    let mut data = Vec::new();
    files_under(&root().join("tests/data"), &["tsv"], &mut data);
    for path in data {
        let name = path.to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix("_f32.tsv") {
            pairs.push((
                std::fs::read_to_string(format!("{stem}.tsv")).unwrap(),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
    let mut covered = std::collections::BTreeSet::new();
    for (f64_text, f32_text) in &pairs {
        let keys = fixture_keys(f64_text);
        assert_eq!(keys, fixture_keys(f32_text), "f64 and f32 inputs differ");
        for key in keys {
            covered.insert(key.split('\t').next().unwrap().to_owned());
        }
    }
    let mut count = 0;
    for (path, text) in specs() {
        for name in spec_list(&text, "functions") {
            assert!(covered.contains(&name), "{path}: no fixture row for {name}");
            count += 1;
        }
    }
    assert_eq!(count, 54, "spec function count");
}

// ---- QINFO-SVERIF-FIX-R2-1: D3 error probes and D4 properties (finding F2) ----

type C = Complex<f64>;
const EPS: f64 = f64::EPSILON;

fn c(re: f64, im: f64) -> C {
    Complex::new(re, im)
}

fn fd(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn diag(v: &[f64]) -> Vec<C> {
    let n = v.len();
    (0..n * n)
        .map(|k| c(v[k / (n + 1)] * fd(usize::from(k % (n + 1) == 0)), 0.0))
        .collect()
}

fn trace(d: usize, a: &[C]) -> f64 {
    (0..d).map(|i| a[i * d + i].re).sum()
}

fn max_diff(a: &[C], b: &[C]) -> f64 {
    let e = |(x, y): (&C, &C)| (x.re - y.re).abs().max((x.im - y.im).abs());
    a.iter().zip(b).map(e).fold(0.0, f64::max)
}

fn work() -> Vec<C> {
    common::zeros(4 * 64 * 64 + 64)
}

/// A unitary from `haar_unitary` with deterministic normals (a property input, not an oracle value).
fn unitary(d: usize, s: f64) -> Vec<C> {
    let g = |k: usize| libm::sin(fd(k) * 2.1 + s) + 0.3 * libm::cos(fd(k) * 0.37);
    let mut u = common::zeros(d * d);
    haar_unitary(d, &(0..2 * d * d).map(g).collect::<Vec<_>>(), &mut u).unwrap();
    u
}

/// `u rho u^dagger`, through `apply_kraus` with the single Kraus operator `u`.
fn rotate(d: usize, u: &[C], rho: &[C]) -> Vec<C> {
    let mut out = common::zeros(d * d);
    apply_kraus(d, u, rho, &mut out, &mut work()).unwrap();
    out
}

/// A full-rank state with distinct eigenvalues `(i + 1 + sin s) / t` in a rotated basis.
fn state(d: usize, s: f64) -> Vec<C> {
    let t = fd(d * (d + 1) / 2) + fd(d) * libm::sin(s);
    let p: Vec<f64> = (0..d).map(|i| (fd(i) + 1.0 + libm::sin(s)) / t).collect();
    rotate(d, &unitary(d, s), &diag(&p))
}

fn pure(v: &[C]) -> Vec<C> {
    let n = v.len();
    (0..n * n).map(|k| v[k / n] * v[k % n].conj()).collect()
}

fn bell() -> Vec<C> {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    pure(&[c(h, 0.0), C::zero(), C::zero(), c(h, 0.0)])
}

fn is_no_value<T: core::fmt::Debug>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

fn is_invalid<T: core::fmt::Debug>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

/// D3.6 Cutoff: no `Cutoff` variant; eigenvalues below `-8 d eps max` are `InvalidInput`, above 0.
#[test]
fn cutoff_rejects_below_and_zeroes_inside() {
    let (inside, below) = (diag(&[1.0, -8.0 * EPS]), diag(&[1.0, -32.0 * EPS]));
    let mut w = work();
    let mut out = common::zeros::<f64>(4);
    psd_sqrt(2, &inside, &mut out, &mut w).unwrap();
    assert!((out[0].re - 1.0).abs() < 1e-15 && out[3].re.abs() < 1e-300);
    assert_eq!(name_of(psd_sqrt(2, &below, &mut out, &mut w)), "a");
    assert!(von_neumann_entropy(2, &inside, &mut w).unwrap().abs() < 1e-15);
    assert_eq!(name_of(von_neumann_entropy(2, &below, &mut w)), "rho");
    assert!(renyi_entropy(2, 2.0, &inside, &mut w).unwrap().abs() < 1e-15);
    assert_eq!(name_of(renyi_entropy(2, 2.0, &below, &mut w)), "rho");
    assert!((fidelity(2, &inside, &inside, &mut w).unwrap() - 1.0).abs() < 1e-14);
    assert!(is_invalid(&fidelity(2, &below, &inside, &mut w)));
    assert!(is_invalid(&fidelity(2, &diag(&[0.5, 0.5]), &below, &mut w)));
    let ok4 = diag(&[1.0, -16.0 * EPS, 0.0, 0.0]);
    let bad4 = diag(&[1.0, -64.0 * EPS, 0.0, 0.0]);
    assert!(concurrence(&ok4, &mut w).unwrap().abs() < 1e-12);
    assert!(is_invalid(&concurrence(&bad4, &mut w)));
}

/// D3.8, D3.9: `NoValue` from public calls (no input tried reaches the 64-sweep Jacobi limit).
#[test]
fn no_value_is_reachable() {
    let mut psi = common::zeros::<f64>(2);
    for n in [[0.0; 4], [0.0, -0.0, 0.0, 0.0]] {
        assert!(is_no_value(&haar_state(2, &n, &mut psi)));
    }
    let mut u = common::zeros::<f64>(4);
    let same = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    assert!(is_no_value(&haar_unitary(2, &same, &mut u)));
    let mut w = work();
    assert!(is_no_value(&log_negativity(2, 2, &[C::zero(); 16], &mut w)));
    let (r, s) = (diag(&[1.0, 0.0]), diag(&[0.0, 1.0]));
    assert!(is_no_value(&relative_entropy(2, &r, &s, &mut w)));
    assert!(haar_state(2, &[0.0, 0.0, 1e-100, 0.0], &mut psi).is_ok());
    assert!(relative_entropy(2, &s, &diag(&[0.5, 0.5]), &mut w).is_ok());
    assert!(log_negativity(2, 2, &bell(), &mut w).is_ok());
}

/// D3.7, D3.10, D3.11: Hermitian tolerance (32 eps m passes, 128 fails, lower triangle used),
/// and extreme scales.
#[test]
fn hermitian_tolerance_edges() {
    let m = 0.5;
    let at = |lo: f64, up: f64| [m, up * EPS * m, lo * EPS * m, m].map(|x| c(x, 0.0));
    let (mut w, mut v) = (work(), [0.0_f64; 2]);
    hermitian_eigenvalues(2, &at(32.0, 0.0), &mut v, &mut w).unwrap();
    let bad = at(128.0, 0.0);
    assert!(is_invalid(&hermitian_eigenvalues(2, &bad, &mut v, &mut w)));
    assert!(is_invalid(&von_neumann_entropy(2, &bad, &mut w)));
    hermitian_eigenvalues(2, &at(0.0, 32.0), &mut v, &mut w).unwrap();
    assert!((v[0] - m).abs() < 1e-300 && (v[1] - m).abs() < 1e-300);
    for s in [1e-310_f64, 1e300] {
        scaled_eigen(s, 1e-12, &mut work());
    }
    for s in [1e-40_f32, 1e38, 2e19] {
        scaled_eigen(s, 1e-5, &mut common::zeros(64));
    }
}

/// D3.10, D3.11: extreme scales and f32 squares that overflow never give NaN with Ok.
fn scaled_eigen<T: Float>(s: T, tol: f64, w: &mut [Complex<T>]) {
    let a = [s, s / T::TWO, s / T::TWO, s].map(|x| Complex::new(x, T::ZERO));
    let mut vals = [T::ZERO; 2];
    if hermitian_eigenvalues(2, &a, &mut vals, w).is_ok() {
        let (v, s) = (vals.map(Float::to_f64), s.to_f64());
        let ok = v.iter().all(|x| x.is_finite()) && (v[1] - 1.5 * s).abs() <= tol * s;
        assert!(ok, "{s} {v:?}");
    }
}

/// D3.13, D3.15: bad slice lengths name the slice; 1 to 6 paulis and 1 to 3 PTM qubits.
#[test]
fn slice_lengths_and_counts() {
    let rho = diag(&[0.5, 0.5]);
    let (mut out, mut big, mut d3) = (common::zeros(4), common::zeros(16), common::zeros(9));
    let mut w = work();
    for k in [&[][..], &[C::one(); 5][..]] {
        assert_eq!(name_of(apply_kraus(2, k, &rho, &mut out, &mut w)), "kraus");
        assert_eq!(name_of(choi_from_kraus(2, k, &mut big)), "kraus");
    }
    assert_eq!(name_of(density_from_ket(3, &[C::one(); 2], &mut d3)), "ket");
    assert_eq!(name_of(purity(2, &rho[..3])), "rho");
    assert_eq!(name_of(von_neumann_entropy(2, &rho[..3], &mut w)), "rho");
    assert_eq!(name_of(pauli_expectation(&[], &rho)), "paulis");
    assert_eq!(name_of(pauli_expectation(&[Pauli::Z; 7], &rho)), "paulis");
    let mut b64 = vec![C::zero(); 64 * 64];
    b64[0] = C::one();
    assert!((pauli_expectation(&[Pauli::Z; 6], &b64).unwrap() - 1.0).abs() < 1e-15);
    for n in 0..=4_usize {
        let (d, mut out): (usize, _) = (1 << n, vec![0.0_f64; 4096]);
        let (id, len) = (diag(&vec![1.0; d]), d.pow(4).min(4096));
        let r = ptm_from_kraus(n, &id, &mut out[..len], &mut w);
        let ok = (1..=3).contains(&n);
        let pass = ok && (out[0] - 1.0).abs() < 1e-14 || !ok && is_invalid(&r);
        assert!(pass, "n {n}");
    }
}

/// D3.16: both sides of the branch switches (diagonal input, rank-deficient and full rank).
#[test]
fn branch_switches_both_sides() {
    let (mut w, mut vals) = (work(), [0.0_f64; 3]);
    hermitian_eigenvalues(3, &diag(&[0.3, 0.1, 0.6]), &mut vals, &mut w).unwrap();
    assert!((vals[0] - 0.1).abs() < 1e-16 && (vals[2] - 0.6).abs() < 1e-16);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    for other in [pure(&[c(h, 0.0), c(h, 0.0)]), diag(&[0.5, 0.5])] {
        let f = fidelity(2, &diag(&[1.0, 0.0]), &other, &mut w).unwrap();
        assert!((f - 0.5).abs() < 1e-14, "{f}");
    }
    assert!(concurrence(&diag(&[0.25; 4]), &mut w).unwrap().abs() < 1e-12);
}

/// D3.17: zero and negative-zero inputs never give NaN with Ok; -0 gives the result of +0.
#[test]
fn zero_and_negative_zero_inputs() {
    let mut w = work();
    for z in [0.0_f64, -0.0] {
        let (m2, m4) = (vec![c(z, z); 4], vec![c(z, z); 16]);
        let scalars = [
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
        for (k, r) in scalars.into_iter().enumerate() {
            assert!(!r.is_ok_and(f64::is_nan), "call {k} with zero {z}");
        }
        let mut rho = diag(&[0.25, 0.75]);
        (rho[1], rho[2]) = (c(z, z), c(z, -z));
        let a = von_neumann_entropy(2, &rho, &mut w).unwrap();
        let b = von_neumann_entropy(2, &diag(&[0.25, 0.75]), &mut w).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

/// D4.1: eigenvalues are real, ascend, sum to the trace and multiply to the determinant.
#[test]
fn d4_1_eigenvalues() {
    let mut w = work();
    for (d, s) in [(2, 0.1), (3, 0.7), (4, 1.9)] {
        let a = state(d, s);
        let (mut vals, mut vecs) = (vec![0.0_f64; d], common::zeros::<f64>(d * d));
        hermitian_eigen(d, &a, &mut vals, &mut vecs, &mut w).unwrap();
        assert!(vals.windows(2).all(|p| p[0] <= p[1]));
        assert!((vals.iter().sum::<f64>() - trace(d, &a)).abs() < 1e-14);
        let t = fd(d * (d + 1) / 2) + fd(d) * libm::sin(s);
        let det: f64 = (0..d).map(|i| (fd(i) + 1.0 + libm::sin(s)) / t).product();
        assert!((vals.iter().product::<f64>() - det).abs() < 1e-14);
    }
}

/// D4.2 to D4.5: purity, von Neumann, Renyi and relative entropy bounds, extremes, additivity.
#[test]
fn d4_2_to_5_purity_and_entropies() {
    let mut w = work();
    for d in [2_usize, 3, 4] {
        let (rho, mixed) = (state(d, 0.3), diag(&vec![1.0 / fd(d); d]));
        let ln = libm::log2(fd(d));
        let p = purity(d, &rho).unwrap();
        assert!(p >= 1.0 / fd(d) - 1e-14 && p <= 1.0 + 1e-14);
        assert!((purity(d, &mixed).unwrap() - 1.0 / fd(d)).abs() < 1e-14);
        let v: Vec<C> = (0..d).map(|i| c(fd(i / (d - 1)), 0.0)).collect();
        assert!((purity(d, &pure(&v)).unwrap() - 1.0).abs() < 1e-14);
        let s = von_neumann_entropy(d, &rho, &mut w).unwrap();
        assert!((-1e-14..=ln + 1e-14).contains(&s));
        assert!(von_neumann_entropy(d, &pure(&v), &mut w).unwrap().abs() < 1e-14);
        assert!((von_neumann_entropy(d, &mixed, &mut w).unwrap() - ln).abs() < 1e-14);
        let mut last = f64::INFINITY;
        for alpha in [0.25, 0.5, 0.99, 1.0, 1.01, 2.0, 5.0] {
            let r = renyi_entropy(d, alpha, &rho, &mut w).unwrap();
            assert!(r <= last + 1e-13, "d {d} alpha {alpha}");
            last = r;
            assert!((renyi_entropy(d, alpha, &mixed, &mut w).unwrap() - ln).abs() < 1e-13);
        }
    }
    let (a, b, a2, b2) = (state(2, 0.2), state(2, 1.1), state(2, 0.9), state(2, 2.3));
    let (mut ab, mut ab2) = (common::zeros::<f64>(16), common::zeros::<f64>(16));
    kron(2, &a, 2, &a2, &mut ab).unwrap();
    kron(2, &b, 2, &b2, &mut ab2).unwrap();
    let mut s = |d, x: &[C]| von_neumann_entropy(d, x, &mut w).unwrap();
    assert!((s(4, &ab) - s(2, &a) - s(2, &a2)).abs() < 1e-13);
    let mut re = |d, x: &[C], y: &[C]| relative_entropy(d, x, y, &mut w).unwrap();
    assert!(re(2, &a, &a).abs() < 1e-13);
    let (d1, d2, d12) = (re(2, &a, &b), re(2, &a2, &b2), re(4, &ab, &ab2));
    assert!(d1 > 0.0 && (d12 - d1 - d2).abs() < 1e-12, "{d12} {d1} {d2}");
}

/// D4.6, D4.7, D4.8: fidelity, trace distance and Bures distance properties.
#[test]
fn d4_6_to_8_distances() {
    let (mut w, d) = (work(), 3);
    let (r, s, t, u) = (state(d, 0.2), state(d, 1.4), state(d, 2.6), unitary(d, 0.5));
    let f = fidelity(d, &r, &s, &mut w).unwrap();
    assert!((0.0..=1.0).contains(&f) && (f - fidelity(d, &s, &r, &mut w).unwrap()).abs() < 1e-13);
    assert!((fidelity(d, &r, &r, &mut w).unwrap() - 1.0).abs() < 1e-13);
    let fu = fidelity(d, &rotate(d, &u, &r), &rotate(d, &u, &s), &mut w).unwrap();
    assert!((f - fu).abs() < 1e-13);
    let td = |x: &[C], y: &[C], w: &mut Vec<C>| trace_distance(d, x, y, w).unwrap();
    let t_rs = td(&r, &s, &mut w);
    assert!((0.0..=1.0).contains(&t_rs) && (t_rs - td(&s, &r, &mut w)).abs() < 1e-15);
    assert!(t_rs <= td(&r, &t, &mut w) + td(&t, &s, &mut w) + 1e-15);
    assert!(1.0 - libm::sqrt(f) <= t_rs + 1e-14 && t_rs <= libm::sqrt(1.0 - f) + 1e-14);
    let bd = |x: &[C], y: &[C], w: &mut Vec<C>| bures_distance(d, x, y, w).unwrap();
    let b_rs = bd(&r, &s, &mut w);
    assert!(b_rs > 0.0 && (b_rs - bd(&s, &r, &mut w)).abs() < 1e-14 && bd(&r, &r, &mut w) < 1e-7);
    assert!(b_rs <= bd(&r, &t, &mut w) + bd(&t, &s, &mut w) + 1e-14);
}

/// D4.10, D4.11, D4.12: partial transpose, negativity, concurrence and entanglement of formation.
#[test]
fn d4_10_to_12_entanglement() {
    let (mut w, rho) = (work(), state(4, 0.8));
    let (mut once, mut twice) = (common::zeros::<f64>(16), common::zeros::<f64>(16));
    partial_transpose(2, 2, Subsystem::B, &rho, &mut once).unwrap();
    partial_transpose(2, 2, Subsystem::B, &once, &mut twice).unwrap();
    assert!(max_diff(&rho, &twice) < 1e-300);
    let mut product = common::zeros::<f64>(16);
    kron(2, &state(2, 0.1), 2, &state(2, 0.6), &mut product).unwrap();
    assert!(negativity(2, 2, &product, &mut w).unwrap().abs() < 1e-14);
    assert!((negativity(2, 2, &bell(), &mut w).unwrap() - 0.5).abs() < 1e-14);
    for x in [&rho, &bell()] {
        let n = negativity(2, 2, x, &mut w).unwrap();
        let ln = log_negativity(2, 2, x, &mut w).unwrap();
        assert!((ln - libm::log2(1.0 + 2.0 * n)).abs() < 1e-13);
    }
    assert!(concurrence(&product, &mut w).unwrap().abs() < 1e-7);
    let mut last = (-1.0, -1.0);
    for p in [0.0, 0.3, 0.5, 0.7, 0.9, 1.0] {
        let mut m: Vec<C> = bell().iter().map(|z| c(p * z.re, 0.0)).collect();
        (0..4).for_each(|i| m[i * 5].re += (1.0 - p) / 4.0);
        let cc = concurrence(&m, &mut w).unwrap();
        let e = entanglement_of_formation(&m, &mut w).unwrap();
        assert!((0.0..=1.0 + 1e-12).contains(&cc) && (0.0..=1.0 + 1e-12).contains(&e));
        assert!(cc >= last.0 - 1e-12 && e >= last.1 - 1e-12, "p {p}");
        last = (cc, e);
    }
}

/// D4.13 to D4.18: Bloch round trip, Pauli expectations, channel trace and positivity, depolarize
/// ends, Choi, superoperator and PTM.
#[test]
fn d4_13_to_18_bloch_pauli_channels() {
    let rho = state(2, 0.7);
    let r = bloch_vector(&rho).unwrap();
    assert!(r.iter().map(|x| x * x).sum::<f64>() <= 1.0 + 1e-14);
    let mut back = common::zeros::<f64>(4);
    density_from_bloch(r, &mut back).unwrap();
    assert!(max_diff(&rho, &back) < 1e-15);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let rp = bloch_vector(&pure(&[c(h, 0.0), c(0.0, h)])).unwrap();
    assert!((rp.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-14);
    let rho4 = state(4, 1.3);
    let id = pauli_expectation(&[Pauli::I, Pauli::I], &rho4).unwrap();
    assert!((id - trace(4, &rho4)).abs() < 1e-15);
    for (k, p) in [Pauli::X, Pauli::Y, Pauli::Z].into_iter().enumerate() {
        assert!((pauli_expectation(&[p], &rho).unwrap() - r[k]).abs() < 1e-15);
        assert!((-1.0..=1.0).contains(&pauli_expectation(&[p, Pauli::Z], &rho4).unwrap()));
    }

    let (mut w, mut k, mut out) = (work(), common::zeros::<f64>(16), common::zeros::<f64>(4));
    let n = qubit_channel_kraus(QubitChannel::AmplitudeDamping, 0.35, &mut k).unwrap();
    apply_kraus(2, &k[..4 * n], &state(2, 0.4), &mut out, &mut w).unwrap();
    let mut vals = [0.0_f64; 2];
    hermitian_eigenvalues(2, &out, &mut vals, &mut w).unwrap();
    assert!((trace(2, &out) - 1.0).abs() < 1e-15 && vals[0] >= -1e-15);
    let (rho3, mut o3) = (state(3, 0.4), common::zeros::<f64>(9));
    depolarize(3, 0.0, &rho3, &mut o3).unwrap();
    assert!(max_diff(&rho3, &o3) < 1e-15);
    depolarize(3, 1.0, &rho3, &mut o3).unwrap();
    assert!(max_diff(&diag(&[1.0 / 3.0; 3]), &o3) < 1e-15);
    let n = qubit_channel_kraus(QubitChannel::Depolarizing, 0.4, &mut k).unwrap();
    let k = &k[..4 * n];
    let (mut j, mut s, mut pt) = (common::zeros(16), common::zeros(16), common::zeros(4));
    choi_from_kraus(2, k, &mut j).unwrap();
    superoperator_from_kraus(2, k, &mut s).unwrap();
    partial_trace(2, 2, Subsystem::A, &j, &mut pt).unwrap();
    assert!(max_diff(&pt, &diag(&[1.0, 1.0])) < 1e-15);
    for q in 0..16_usize {
        let (i, jj, kk, l) = (q & 1, (q >> 1) & 1, (q >> 2) & 1, q >> 3);
        let a = s[(jj * 2 + i) * 4 + (l * 2 + kk)];
        assert!(max_diff(&[a], &[j[(kk * 2 + i) * 4 + (l * 2 + jj)]]) < 1e-15);
    }
    let (mut back, mut j2) = (common::zeros::<f64>(64), common::zeros::<f64>(16));
    let m = kraus_from_choi(2, &j, &mut back, &mut w).unwrap();
    choi_from_kraus(2, &back[..4 * m], &mut j2).unwrap();
    assert!(max_diff(&j, &j2) < 1e-14);
    let mut ptm = vec![0.0_f64; 16];
    ptm_from_kraus(1, k, &mut ptm, &mut w).unwrap();
    assert!((ptm[0] - 1.0).abs() < 1e-15 && ptm[1..4].iter().all(|x| x.abs() < 1e-15));
}

/// D4.19, D4.20: Haar unitaries are unitary and repeatable; spectra are rotation invariant.
#[test]
fn d4_19_20_haar_and_invariance() {
    let d = 4;
    let (u, id) = (unitary(d, 0.9), diag(&[1.0; 4]));
    assert!(max_diff(&rotate(d, &u, &id), &id) < 64.0 * EPS);
    assert!(max_diff(&u, &unitary(d, 0.9)) < 1e-300);
    let (mut w, rho) = (work(), state(d, 0.25));
    let rot = rotate(d, &u, &rho);
    let a = von_neumann_entropy(d, &rho, &mut w).unwrap();
    assert!((a - von_neumann_entropy(d, &rot, &mut w).unwrap()).abs() < 1e-13);
    assert!((purity(d, &rho).unwrap() - purity(d, &rot).unwrap()).abs() < 1e-14);
    let r2 = |x: &[C], w: &mut Vec<C>| renyi_entropy(d, 2.0, x, w).unwrap();
    assert!((r2(&rho, &mut w) - r2(&rot, &mut w)).abs() < 1e-13);
    let f = <f32 as Float>::from_f64;
    let rho32: Vec<Complex<f32>> = rho.iter().map(|z| Complex::new(f(z.re), f(z.im))).collect();
    let a32 = von_neumann_entropy(d, &rho32, &mut common::zeros(4 * d * d + 64)).unwrap();
    assert!((f64::from(a32) - a).abs() < 256.0 * f64::from(f32::EPSILON));
}

// ---- QINFO-SVERIF-FIX-R2-3: D5 binding replay and name coverage (finding F2) ----

/// Binding test folders: (binding, folder, file suffixes).
const BINDING_TESTS: [(&str, &str, &[&str]); 9] = [
    ("C library", "capi/tests", &[".rs", ".c"]),
    ("WebAssembly", "wasm/tests", &[".mjs"]),
    ("Python", "python/tests", &[".py"]),
    ("Go pure", "go", &["_test.go"]),
    ("Go cgo", "go/cgo", &["_test.go"]),
    ("Perl", "perl/t", &[".t"]),
    ("MATLAB", "matlab/tests", &[".m"]),
    ("Excel", "excel/tests", &[".ts"]),
    ("Excel XLL", "excel-xll/tests", &[".c", ".inc"]),
];

/// Names of the top-level `pub fn` items of `src/`, sorted.
fn public_functions() -> Vec<String> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(root().join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                if let Some(rest) = line.strip_prefix("pub fn ") {
                    let end = rest.find(|c: char| c != '_' && !c.is_ascii_alphanumeric());
                    names.push(rest[..end.unwrap_or(rest.len())].to_string());
                }
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

/// The text of all test files of one binding folder (no subfolders).
fn binding_text(folder: &str, suffixes: &[&str]) -> String {
    let mut text = String::new();
    for entry in std::fs::read_dir(root().join(folder)).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_file() && suffixes.iter().any(|s| name.ends_with(s)) {
            text.push_str(&std::fs::read_to_string(&path).unwrap());
        }
    }
    text
}

/// The report line that D5 expects for one binding.
fn d5_line(binding: &str, folder: &str, suffixes: &[&str], functions: &[String]) -> String {
    let text = binding_text(folder, suffixes);
    let list = |v: Vec<&str>| {
        if v.is_empty() {
            "none".to_string()
        } else {
            v.join(", ")
        }
    };
    // A binding may spell a name in camelCase (JavaScript) or upper case (Excel).
    let camel = |f: &str| {
        let mut out = String::new();
        for (i, part) in f.split('_').enumerate() {
            let mut chars = part.chars();
            match (i, chars.next()) {
                (0, Some(c)) => out.push(c),
                (_, Some(c)) => out.push(c.to_ascii_uppercase()),
                _ => {}
            }
            out.extend(chars);
        }
        out
    };
    let named = |f: &str| {
        text.contains(f) || text.contains(&camel(f)) || text.contains(&f.to_ascii_uppercase())
    };
    let fns: Vec<&str> = functions
        .iter()
        .map(String::as_str)
        .filter(|f| !named(f))
        .collect();
    let vars: Vec<&str> = ["InvalidInput", "NoValue"]
        .into_iter()
        .filter(|v| !text.contains(v) && !text.contains(&v.to_ascii_uppercase()))
        .collect();
    let effect = if fns.is_empty() && vars.is_empty() {
        "none"
    } else {
        "B (F2, missing check)"
    };
    format!(
        "- {binding} (`{folder}`): functions not named: {}; error variants not named: {}; grade effect: {effect}.",
        list(fns),
        list(vars)
    )
}

/// D5.1 to D5.13, F2: given each binding, when its test files are searched for the public
/// function names and the error variants, then the report lists each name not found, with the
/// grade effect.
#[test]
fn d5_binding_names_listed_in_report() {
    if !repository_paths_available(&[
        "docs/sverif",
        "capi",
        "wasm",
        "python",
        "go",
        "perl",
        "matlab",
        "excel",
        "excel-xll",
    ]) {
        return;
    }
    let functions = public_functions();
    assert!(
        functions.len() >= 50,
        "found {} public functions",
        functions.len()
    );
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    let section = report
        .split("## Fix R2-3")
        .nth(1)
        .expect("report has no Fix R2-3 section");
    let missing: Vec<String> = BINDING_TESTS
        .into_iter()
        .map(|(binding, folder, suffixes)| d5_line(binding, folder, suffixes, &functions))
        .filter(|line| !section.contains(line.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "report misses lines:\n{}",
        missing.join("\n")
    );
}

/// D5.11: given each binding, when its replay tests ran, then the report holds the count of
/// rows replayed.
#[test]
fn d5_report_holds_replay_counts() {
    if !repository_paths_available(&["docs/sverif"]) {
        return;
    }
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    let section = report
        .split("## Fix R2-3")
        .nth(1)
        .expect("report has no Fix R2-3 section");
    for (binding, _, _) in BINDING_TESTS {
        let line = section
            .lines()
            .find(|l| l.starts_with(&format!("| {binding} |")))
            .unwrap_or_else(|| panic!("no replay row for {binding}"));
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        assert!(cells.len() > 3, "{line}");
        assert!(
            cells[2].chars().next().is_some_and(|c| c.is_ascii_digit()),
            "no row count for {binding}: {line}"
        );
    }
}

// ---- QINFO-SVERIF-FIX-R3-3: named probes for the names that Fix R2-3 lists (finding F2) ----

/// Source folders of each binding (not the test folders), read by the probes.
const BINDING_SOURCES: [(&str, &[&str]); 9] = [
    ("C library", &["capi/src"]),
    ("WebAssembly", &["wasm/src", "wasm/tests"]),
    ("Python", &["python/pyrmathqinfo", "python/pyo3/src"]),
    ("Go pure", &["go"]),
    ("Go cgo", &["go/cgo"]),
    ("Perl", &["perl/lib"]),
    ("MATLAB", &["matlab/src", "matlab/pkg"]),
    ("Excel", &["excel/src"]),
    ("Excel XLL", &["excel-xll/src"]),
];

/// All text of the files below `dir` (recursive, files of 1 MB or less, text only).
fn tree_text(dir: &std::path::Path, out: &mut String) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd {
        let path = entry.unwrap().path();
        if path.is_dir() {
            tree_text(&path, out);
        } else if let Ok(t) = std::fs::read_to_string(&path) {
            if t.len() <= 1_000_000 {
                out.push_str(&t);
            }
        }
    }
}

/// The fixture rows of `values.tsv`: (function, error cell).
fn fixture_rows() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root().join("tests/fixtures/values.tsv")).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (
                c[0].to_string(),
                c.get(5).copied().unwrap_or("-").to_string(),
            )
        })
        .collect()
}

/// Split a report line into its function list and its error-variant list.
fn split_line(line: &str) -> (String, String) {
    let (_, rest) = line.split_once("functions not named: ").unwrap();
    let (fns, rest) = rest.split_once("; error variants not named: ").unwrap();
    let (vars, _) = rest.split_once("; grade effect").unwrap();
    (fns.to_string(), vars.to_string())
}

/// The report line after the named probes. A probe names a function when the binding source
/// spells it (snake, camel or upper case) or the replayed fixture stream holds a row for it
/// (stream bindings). It names an error variant when the fixture stream holds an error row with
/// that variant and the binding replays the stream.
fn d5_probed_line(binding: &str, folder: &str, suffixes: &[&str], functions: &[String]) -> String {
    let (fns, vars) = split_line(&d5_line(binding, folder, suffixes, functions));
    let dirs = BINDING_SOURCES
        .iter()
        .find(|(b, _)| *b == binding)
        .unwrap()
        .1;
    let mut src = String::new();
    for d in dirs {
        tree_text(&root().join(d), &mut src);
    }
    let rows = fixture_rows();
    let stream = matches!(binding, "WebAssembly" | "Excel");
    let camel = |f: &str| {
        let mut o = String::new();
        for (i, p) in f.split('_').enumerate() {
            let mut ch = p.chars();
            match (i, ch.next()) {
                (0, Some(c)) => o.push(c),
                (_, Some(c)) => o.push(c.to_ascii_uppercase()),
                _ => {}
            }
            o.extend(ch);
        }
        o
    };
    let keep = |list: &str, probe: &dyn Fn(&str) -> bool| -> Vec<String> {
        list.split(", ")
            .filter(|n| *n != "none" && !probe(n))
            .map(str::to_string)
            .collect()
    };
    let fns_left = keep(&fns, &|f| {
        src.contains(f)
            || src.contains(&camel(f))
            || src.contains(&f.to_ascii_uppercase())
            || (stream && rows.iter().any(|(r, _)| r == f))
    });
    let vars_left = keep(&vars, &|v| {
        stream && rows.iter().any(|(_, e)| e.contains(v))
    });
    let list = |v: Vec<String>| {
        if v.is_empty() {
            "none".to_string()
        } else {
            v.join(", ")
        }
    };
    let effect = if fns_left.is_empty() && vars_left.is_empty() {
        "none"
    } else {
        "B (F2, missing check)"
    };
    format!(
        "- {binding} (`{folder}`): functions not named: {}; error variants not named: {}; grade effect: {effect}.",
        list(fns_left),
        list(vars_left)
    )
}

fn entry_count(line: &str) -> usize {
    let (fns, vars) = split_line(line);
    [fns, vars]
        .iter()
        .flat_map(|s| s.split(", ").map(str::to_string).collect::<Vec<_>>())
        .filter(|n| n != "none")
        .count()
}

/// D5.1 to D5.13, F2: given the lists of Fix R2-3, when the named probes run on the binding
/// sources and the fixture stream, then the report lists the names that remain, and fewer
/// entries remain than in Fix R2-3.
#[test]
fn d5_named_probes_reduce_entries() {
    if !repository_paths_available(&[
        "docs/sverif",
        "capi",
        "wasm",
        "python",
        "go",
        "perl",
        "matlab",
        "excel",
        "excel-xll",
    ]) {
        return;
    }
    let functions = public_functions();
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    let section = report.split("## Fix R3-3").nth(1).unwrap_or_default();
    let (mut before, mut after, mut missing) = (0, 0, Vec::new());
    for (binding, folder, suffixes) in BINDING_TESTS {
        before += entry_count(&d5_line(binding, folder, suffixes, &functions));
        let line = d5_probed_line(binding, folder, suffixes, &functions);
        after += entry_count(&line);
        if !section.contains(line.as_str()) {
            missing.push(line);
        }
    }
    assert!(
        missing.is_empty(),
        "report misses lines:\n{}",
        missing.join("\n")
    );
    assert!(after < before, "entries before {before}, after {after}");
}

/// Public functions of src/ as (file, name, doc block).
fn public_fn_docs() -> Vec<(String, String, String)> {
    let mut paths = Vec::new();
    files_under(&root().join("src"), &["rs"], &mut paths);
    let mut out = Vec::new();
    for path in paths {
        // Generated forms inherit the documentation of their plain functions.
        if path.starts_with(root().join("src/generated")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            let Some(rest) = t
                .strip_prefix("pub fn ")
                .or_else(|| t.strip_prefix("pub const fn "))
            else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut doc = Vec::new();
            for prev in lines[..i].iter().rev() {
                let p = prev.trim_start();
                if p.starts_with("///") {
                    doc.push(p);
                } else if !p.starts_with("#[") {
                    break;
                }
            }
            doc.reverse();
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((file, name, doc.join("\n")));
        }
    }
    out
}

/// Given the doc block of each public function, when the test reads it, then it reports the
/// functions with no f32 statement (D6.3). The count is checked against docs/sverif/report.md.
#[test]
fn d6_3_functions_without_an_f32_statement_are_reported() {
    if !repository_paths_available(&["docs/sverif"]) {
        return;
    }
    let docs = public_fn_docs();
    assert!(docs.len() >= 63, "public functions found: {}", docs.len());
    let missing: Vec<String> = docs
        .iter()
        .filter(|(_, _, d)| !d.contains("f32"))
        .map(|(f, n, _)| format!("{f}::{n}"))
        .collect();
    println!(
        "D6.3: {} of {} public functions have no f32 statement: {}",
        missing.len(),
        docs.len(),
        missing.join(", ")
    );
    assert!(missing.is_empty(), "f32 guidance is required per function");
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    let line = format!(
        "{} of {} public functions have no f32 statement",
        missing.len(),
        docs.len()
    );
    assert!(report.contains(&line), "report.md does not record: {line}");
}

/// Given the doc block of each public function, when the test reads it, then it reports the
/// functions with no citation that names a source and a locator (D6.2).
#[test]
fn d6_2_functions_without_a_read_citation_are_reported() {
    if !repository_paths_available(&["docs/sverif"]) {
        return;
    }
    let docs = public_fn_docs();
    let sources = [
        "Nielsen", "Watrous", "Wilde", "Peres", "Uhlmann", "Wootters", "Mezzadri",
    ];
    let missing: Vec<String> = docs
        .iter()
        .filter(|(_, _, d)| {
            let cites = d.contains("# References") || sources.iter().any(|s| d.contains(s));
            !(cites && d.contains("locator"))
        })
        .map(|(f, n, _)| format!("{f}::{n}"))
        .collect();
    let line = format!(
        "{} of {} public functions have no citation with a locator",
        missing.len(),
        docs.len()
    );
    println!("D6.2: {line}");
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    assert!(report.contains(&line), "report.md does not record: {line}");
}

/// Given each spec summary, when it is compared with the docs of the spec functions, then the
/// words of the summary that no doc of those functions holds are reported (D6.6). The result
/// line is checked against docs/sverif/report.md.
#[test]
fn d6_6_spec_summary_is_compared_with_the_docs() {
    if !repository_paths_available(&["docs/sverif", "spec"]) {
        return;
    }
    let docs = public_fn_docs();
    let mut specs = Vec::new();
    files_under(&root().join("spec"), &["yaml"], &mut specs);
    let (mut yes, mut no) = (0, 0);
    for path in specs {
        let text = std::fs::read_to_string(&path).unwrap();
        let field = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key))
                .unwrap_or("")
                .trim()
                .trim_matches('"')
                .to_string()
        };
        let summary = field("summary:");
        let functions = field("functions:");
        let names: Vec<&str> = functions
            .trim_matches(|c| c == '[' || c == ']')
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if names.is_empty() || summary.is_empty() {
            continue;
        }
        for n in &names {
            assert!(
                docs.iter().any(|(_, f, _)| f == n),
                "{}: {n} has no public fn",
                path.display()
            );
        }
        let joined: String = docs
            .iter()
            .filter(|(_, n, _)| names.contains(&n.as_str()))
            .map(|(_, _, d)| d.to_lowercase())
            .collect::<Vec<_>>()
            .join("\n");
        let absent: Vec<String> = summary
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() >= 6)
            .filter(|w| !joined.contains(w))
            .map(str::to_string)
            .collect();
        if absent.is_empty() {
            yes += 1;
        } else {
            no += 1;
        }
        println!("D6.6 {}: absent summary words {absent:?}", path.display());
    }
    assert_eq!(
        no, 0,
        "spec summaries must agree with function documentation"
    );
    let line = format!("D6.6 summary check: {yes} specs match, {no} specs differ");
    println!("{line}");
    let report = std::fs::read_to_string(root().join("docs/sverif/report.md")).unwrap();
    assert!(report.contains(&line), "report.md does not record: {line}");
}

/// Repository audits have no input in a packaged crate; numerical tests remain active.
fn repository_paths_available(paths: &[&str]) -> bool {
    if let Some(path) = paths.iter().find(|path| !root().join(path).exists()) {
        println!("repository audit unavailable: {path} absent from CARGO_MANIFEST_DIR");
        return false;
    }
    true
}

/// Given the retained wide-tolerance findings, when their tests are read, then every bound
/// has a rounding rationale next to its use.
#[test]
fn d7_3_retained_tolerances_have_reasons() {
    for (file, reason) in [
        ("tests/eigen.rs", "Trace bound:"),
        ("tests/hs_jensen_shannon.rs", "Scaled norm bound:"),
        (
            "tests/mutants_3_concurrence_entropy.rs",
            "Entropy sum bound:",
        ),
    ] {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        assert!(text.contains(reason), "{file}: missing {reason}");
    }
}
