//! Multipartite partial trace and permutation: replay (O, X, errors) and properties (P).
#[cfg(test)]
mod common;
use ricemath_qinfo::composite::{partial_trace_multi, permute_subsystems};
use ricemath_qinfo::{Complex, Error, Float, MAX_DIM, Subsystem, partial_trace};

/// Run one data row; `ints` is `m;dims;keep` or `m;dims;perm`.
fn evaluate<T: Float>(
    function: &str,
    case: &str,
    ints: &[usize],
    args: &[T],
) -> Result<Vec<T>, Error> {
    let (dims, sel) = ints[1..].split_at(ints[0]);
    let rho = common::cm(args);
    // An error row may have bad dims: give it the largest output.
    let n = dims
        .iter()
        .try_fold(1_usize, |n, &d| n.checked_mul(d))
        .filter(|&n| n <= MAX_DIM)
        .unwrap_or(MAX_DIM);
    let mut out = common::zeros(n * n);
    match function {
        "partial_trace_multi" => {
            let keep: Vec<bool> = sel.iter().map(|&v| v == 1).collect();
            // The row `out-short` gets one entry less than the 2 x 2 result needs.
            let room = if case == "out-short" { 3 } else { n * n };
            let kept = partial_trace_multi(dims, &keep, &rho, &mut out[..room])?;
            Ok(common::flat(&out[..kept * kept]))
        }
        "permute_subsystems" => {
            permute_subsystems(dims, sel, &rho, &mut out)?;
            Ok(common::flat(&out))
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

fn replay<T: Float>(text: &str) {
    let mut counts = [[0; 2]; 2];
    let mut failures = Vec::new();
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let at = format!("{} case={} ints={}", c[0], c[2], c[3]);
        let got = evaluate::<T>(c[0], c[2], &common::ints(c[3]), &common::args(c[4]));
        let which = usize::from(c[0] == "permute_subsystems");
        if let Some(want) = c[5].strip_prefix("InvalidInput:") {
            counts[which][1] += 1;
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        assert_eq!(c[5], "-");
        counts[which][0] += 1;
        let y: Vec<f64> = got.unwrap().iter().map(|v| v.to_f64()).collect();
        let (o, x) = (common::nums(c[6]), common::nums(c[9]));
        let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
        if !common::within(max_diff(&y, &o), bound) {
            failures.push(format!("{at}: route O: {:e}", max_diff(&y, &o)));
        }
        if !common::within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
            failures.push(format!("{at}: route X: {:e}", max_diff(&y, &x)));
        }
    }
    common::finish("multipartite", &failures);
    // [value rows, error rows] of partial_trace_multi and of permute_subsystems.
    assert_eq!(counts, [[10, 5], [6, 3]]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/multipartite.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/multipartite_f32.tsv"));
}

/// A general complex matrix with distinct entries; the first one is `-0`.
fn sample<T: Float>(n: usize) -> Vec<Complex<T>> {
    let mut a: Vec<Complex<T>> = (0..n * n)
        .map(|i| {
            let v = T::from_usize(i);
            Complex::new(v / T::from_f64(7.0), T::ONE / (v + T::from_f64(3.0)))
        })
        .collect();
    a[0] = Complex::new(-T::ZERO, -T::ZERO);
    a
}

fn bits<T: Float>(a: &[Complex<T>]) -> Vec<u64> {
    common::flat(a)
        .iter()
        .map(|v| v.to_f64().to_bits())
        .collect()
}

fn properties<T: Float>() {
    let dims = [2, 3, 2];
    let rho = sample::<T>(12);
    let mut out = common::zeros(144);

    // Keep all: rho by bits.
    let kept = partial_trace_multi(&dims, &[true; 3], &rho, &mut out).unwrap();
    assert_eq!(kept, 12);
    assert_eq!(bits(&out), bits(&rho));

    // Keep none: dimension 1 and the trace.
    let kept = partial_trace_multi(&dims, &[false; 3], &rho, &mut out).unwrap();
    assert_eq!(kept, 1);
    let trace = (0..12).fold(Complex::zero(), |s, i| s + rho[i * 13]);
    assert_eq!(bits(&out[..1]), bits(&[trace]));

    // Two subsystems: partial_trace by bits.
    for (da, db) in [(3, 4), (4, 3), (12, 1), (1, 12)] {
        for (keep, which) in [([true, false], Subsystem::A), ([false, true], Subsystem::B)] {
            let mut want = common::zeros(144);
            partial_trace(da, db, which, &rho, &mut want).unwrap();
            let mut got = common::zeros(144);
            let kept = partial_trace_multi(&[da, db], &keep, &rho, &mut got).unwrap();
            assert_eq!(
                kept,
                if which == Subsystem::A { da } else { db },
                "{da} {db}"
            );
            assert_eq!(bits(&got), bits(&want), "{da} {db} {keep:?}");
        }
    }

    // A permutation and then its inverse: rho by bits.
    let (perm, inverse) = ([2, 0, 1], [1, 2, 0]);
    let moved_dims = perm.map(|p| dims[p]);
    let mut moved = common::zeros(144);
    permute_subsystems(&dims, &perm, &rho, &mut moved).unwrap();
    assert_ne!(bits(&moved), bits(&rho));
    permute_subsystems(&moved_dims, &inverse, &moved, &mut out).unwrap();
    assert_eq!(bits(&out), bits(&rho));

    // Many subsystems of dimension 1 are allowed.
    let mut ones = [1; 100];
    ones[50] = 12;
    let mut keep = [false; 100];
    keep[50] = true;
    assert_eq!(
        partial_trace_multi(&ones, &keep, &rho, &mut out).unwrap(),
        12
    );
    assert_eq!(bits(&out[1..]), bits(&rho[1..]));
}

#[test]
fn route_p() {
    properties::<f32>();
    properties::<f64>();
}
