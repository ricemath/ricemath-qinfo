//! Bipartite entropy replay (O, X, errors) and state identities (P).
#[cfg(test)]
mod common;
use ricemath_qinfo::entropy::{conditional_entropy, mutual_information};
use ricemath_qinfo::{Complex, Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let i = common::ints(c[3]);
        let rho = common::cm(&common::args::<T>(c[4]));
        let mut work = common::zeros(i[2]);
        let result = match c[0] {
            "conditional_entropy" => conditional_entropy(i[0], i[1], &rho, &mut work),
            "mutual_information" => mutual_information(i[0], i[1], &rho, &mut work),
            other => panic!("unknown function {other}"),
        };
        if let Some(name) = c[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}: {result:?}"
            );
            counts[1] += 1;
        } else {
            assert_eq!(c[5], "-");
            let y = result.unwrap().to_f64();
            let o = common::num(c[6]);
            let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
            assert!(
                common::within((y - o).abs(), bound),
                "{} {}: {y} vs {o}, bound {bound}",
                c[0],
                c[2]
            );
            let x = common::num(c[9]);
            assert!(common::within((y - x).abs(), bound + (x - o).abs()));
            counts[0] += 1;
            counts[2] += 1;
        }
    }
    assert_eq!(counts, [20, 16, 20]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/bipartite_entropy.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/bipartite_entropy_f32.tsv"));
}

fn identities<T: Float>() {
    let mut rho = common::zeros(16);
    for i in [0, 3, 12, 15] {
        rho[i] = Complex::real(T::HALF);
    }
    let mut work = common::zeros(49);
    work[48] = Complex::one();
    let h = conditional_entropy(2, 2, &rho, &mut work).unwrap();
    let m = mutual_information(2, 2, &rho, &mut work).unwrap();
    assert!(common::within(
        (h.to_f64() + 1.0).abs(),
        64.0 * common::eps::<T>()
    ));
    assert!(common::within(
        (m.to_f64() - 2.0).abs(),
        64.0 * common::eps::<T>()
    ));
    assert_eq!(work[48], Complex::one());
    rho.fill(Complex::zero());
    for i in [0, 5, 10, 15] {
        rho[i] = Complex::real(T::from_f64(0.25));
    }
    assert!(common::within(
        mutual_information(2, 2, &rho, &mut work)
            .unwrap()
            .to_f64()
            .abs(),
        64.0 * common::eps::<T>()
    ));
}
#[test]
fn bell_and_product() {
    identities::<f32>();
    identities::<f64>();
}
#[test]
fn precision_agrees() {
    let text = include_str!("data/bipartite_entropy.tsv");
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        if c[5] != "-" {
            continue;
        }
        let i = common::ints(c[3]);
        let a = common::cm(&common::args::<f64>(c[4]));
        let b = common::cm(&common::args::<f32>(c[4]));
        for (x, y) in [
            (
                conditional_entropy(i[0], i[1], &a, &mut common::zeros(i[2])).unwrap(),
                conditional_entropy(i[0], i[1], &b, &mut common::zeros(i[2])).unwrap(),
            ),
            (
                mutual_information(i[0], i[1], &a, &mut common::zeros(i[2])).unwrap(),
                mutual_information(i[0], i[1], &b, &mut common::zeros(i[2])).unwrap(),
            ),
        ] {
            assert!(common::within(
                (x - f64::from(y)).abs(),
                64.0 * f64::from(f32::EPSILON) * common::num(c[7])
            ));
        }
    }
}
