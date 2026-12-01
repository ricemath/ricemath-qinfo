//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num, nums};
use ricemath_qinfo::Float;

const PLAN: [&str; 31] = [
    "apply_kraus",
    "bloch_vector",
    "bures_distance",
    "choi_from_kraus",
    "concurrence",
    "density_from_bloch",
    "density_from_ket",
    "depolarize",
    "entanglement_of_formation",
    "fidelity",
    "haar_state",
    "haar_unitary",
    "hermitian_eigen",
    "hermitian_eigenvalues",
    "kraus_from_choi",
    "kron",
    "log_negativity",
    "negativity",
    "partial_trace",
    "partial_transpose",
    "pauli_expectation",
    "psd_sqrt",
    "ptm_from_kraus",
    "purity",
    "qubit_channel_kraus",
    "relative_entropy",
    "renyi_entropy",
    "shannon_entropy",
    "superoperator_from_kraus",
    "trace_distance",
    "von_neumann_entropy",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 32.0, "{}: {r:?}", t.name);
                let top = nums(&r[o]).iter().fold(1.0_f64, |m, v| m.max(v.abs()));
                assert!(num(&r[s]) >= top, "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row (or an error row when `error` is set) of `case`.
fn has_case(t: &Table, function: &str, case: &str, error: bool) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && (r[e] != "-") == error)
}

/// The hard cases of `PLAN.md` have rows in both files: eigenvalues of scaled (2^100 and
/// 2^-100), degenerate, nearly degenerate and zero matrices; square roots of pure and singular
/// states; entropies of rank-deficient states; the relative entropy outside the support; the
/// Bures distance of nearly equal states; Werner states at the separability edge.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        for case in ["scaled", "degenerate", "near", "zero", "rank1", "generic"] {
            assert!(
                has_case(&t, "hermitian_eigenvalues", case, false),
                "{n} {case}"
            );
        }
        assert!(has_case(&t, "psd_sqrt", "pure", false), "{n}");
        assert!(has_case(&t, "psd_sqrt", "singular", false), "{n}");
        assert!(has_case(&t, "von_neumann_entropy", "exact", false), "{n}");
        assert!(has_case(&t, "relative_entropy", "support", true), "{n}");
        assert!(has_case(&t, "relative_entropy", "support", false), "{n}");
        assert!(has_case(&t, "bures_distance", "near", false), "{n}");
        assert!(has_case(&t, "fidelity", "pure", false), "{n}");
        assert!(has_case(&t, "concurrence", "werner", false), "{n}");
        assert!(has_case(&t, "haar_unitary", "error", true), "{n}");
    }
}
