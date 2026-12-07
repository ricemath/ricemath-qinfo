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
    Complex, Error, Float, Subsystem, bures_distance, concurrence, depolarize,
    entanglement_of_formation, fidelity, hermitian_eigenvalues, log_negativity, negativity,
    partial_trace, purity, relative_entropy, renyi_entropy, shannon_entropy, trace_distance,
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
        let got = run::<T>("renyi_entropy", &dims, &args).unwrap()[0].to_f64();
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
fn run<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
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
        let got = run::<T>(&r[cf], &common::ints(&r[ci]), &a);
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
