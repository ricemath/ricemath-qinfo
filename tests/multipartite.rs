//! Multipartite partial trace and permutation: replay (O, X, errors) and properties (P).
#[cfg(test)]
mod common;
use ricemath_qinfo::composite::{partial_trace_multi, permute_subsystems};
use ricemath_qinfo::{Complex, Error, Float, Subsystem, partial_trace};

/// Run one data row; `ints` is `m;dims;keep` or `m;dims;perm`.
fn evaluate<T: Float>(name: &str, case: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let (dims, sel) = i[1..].split_at(i[0]);
    let rho = common::cm(a);
    let mut out = common::zeros(64 * 64);
    let len = if name == "partial_trace_multi" {
        let keep: Vec<bool> = sel.iter().map(|&v| v == 1).collect();
        // The row `out-short` gets one entry less than the 2 x 2 result needs.
        let room = if case == "out-short" { 3 } else { out.len() };
        let kept = partial_trace_multi(dims, &keep, &rho, &mut out[..room])?;
        kept * kept
    } else {
        assert_eq!(name, "permute_subsystems");
        permute_subsystems(dims, sel, &rho, &mut out)?;
        rho.len()
    };
    Ok(common::flat(&out[..len]))
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b);
    pairs.fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let at = format!("{} case={} ints={}", c[0], c[2], c[3]);
        let got = evaluate::<T>(c[0], c[2], &common::ints(c[3]), &common::args(c[4]));
        if let Some(want) = c[5].strip_prefix("InvalidInput:") {
            counts[1] += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{at}: expected {want}, got {got:?}"
            );
            continue;
        }
        assert_eq!(c[5], "-");
        counts[0] += 1;
        let y: Vec<f64> = got.unwrap().iter().map(|v| v.to_f64()).collect();
        let (o, x) = (common::nums(c[6]), common::nums(c[9]));
        let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
        assert!(common::within(max_diff(&y, &o), bound), "{at}: route O");
        let x_bound = bound + max_diff(&x, &o);
        assert!(common::within(max_diff(&y, &x), x_bound), "{at}: route X");
    }
    assert_eq!(counts, [16, 8]);
}

#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/multipartite.tsv"));
    replay::<f32>(include_str!("data/multipartite_f32.tsv"));
}

fn bits<T: Float>(a: &[Complex<T>]) -> Vec<u64> {
    let parts = common::flat(a);
    parts.iter().map(|v| v.to_f64().to_bits()).collect()
}

fn properties<T: Float>() {
    // A general matrix with distinct entries; the first one is -0.
    let mut rho: Vec<Complex<T>> = (0..144)
        .map(|i| {
            let v = T::from_usize(i);
            Complex::new(v / T::from_f64(7.0), T::ONE / (v + T::ONE))
        })
        .collect();
    rho[0] = Complex::new(-T::ZERO, -T::ZERO);
    let dims = [2, 3, 2];
    let mut out = common::zeros(144);

    // Keep all: rho by bits.
    let kept = partial_trace_multi(&dims, &[true; 3], &rho, &mut out);
    assert_eq!(kept.unwrap(), 12);
    assert_eq!(bits(&out), bits(&rho));

    // Keep none: dimension 1 and the trace.
    let kept = partial_trace_multi(&dims, &[false; 3], &rho, &mut out);
    assert_eq!(kept.unwrap(), 1);
    let trace = (0..12).fold(Complex::zero(), |s, i| s + rho[i * 13]);
    assert_eq!(bits(&out[..1]), bits(&[trace]));

    // Two subsystems: partial_trace by bits.
    for (da, db) in [(3, 4), (4, 3), (12, 1), (1, 12)] {
        for (which, keep, d) in [
            (Subsystem::A, [true, false], da),
            (Subsystem::B, [false, true], db),
        ] {
            let (mut want, mut got) = (common::zeros(144), common::zeros(144));
            partial_trace(da, db, which, &rho, &mut want).unwrap();
            let kept = partial_trace_multi(&[da, db], &keep, &rho, &mut got);
            assert_eq!(kept.unwrap(), d);
            assert_eq!(bits(&got), bits(&want), "{da} {db} {keep:?}");
        }
    }

    // A permutation and then its inverse: rho by bits.
    let (perm, inverse) = ([2, 0, 1], [1, 2, 0]);
    let mut moved = common::zeros(144);
    permute_subsystems(&dims, &perm, &rho, &mut moved).unwrap();
    assert_ne!(bits(&moved), bits(&rho));
    permute_subsystems(&perm.map(|p| dims[p]), &inverse, &moved, &mut out).unwrap();
    assert_eq!(bits(&out), bits(&rho));

    // Many subsystems of dimension 1 are allowed.
    let (mut ones, mut keep) = ([1; 100], [false; 100]);
    (ones[50], keep[50]) = (12, true);
    let kept = partial_trace_multi(&ones, &keep, &rho, &mut out);
    assert_eq!(kept.unwrap(), 12);
    // Entry 0 is a sum from 0 here, so its -0 becomes +0 (as in `partial_trace`).
    assert_eq!(bits(&out[1..]), bits(&rho[1..]));
}

#[test]
fn route_p() {
    properties::<f32>();
    properties::<f64>();
}
