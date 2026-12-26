//! Replay routes O and X and route P properties for pure-state concurrence.
#[cfg(test)]
mod common;

use ricemath_qinfo::concurrence::{concurrence_pure, i_concurrence};
use ricemath_qinfo::{Complex, Error, Float};

fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let i = common::sizes(c[3]);
        let args = common::args::<T>(c[4]);
        let psi = common::cm(&args);
        let result = match c[0] {
            "concurrence_pure" => concurrence_pure(&psi),
            "i_concurrence" => i_concurrence(i[0], i[1], &psi),
            other => panic!("unknown function {other}"),
        };
        if let Some(name) = c[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}: {result:?}"
            );
        } else {
            let y = result.unwrap().to_f64();
            let o = common::num(c[6]);
            let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
            assert!(common::within((y - o).abs(), bound), "{line}: {y}");
            let x = common::num(c[9]);
            assert!(common::within((y - x).abs(), bound + (x - o).abs()));
        }
        rows += 1;
    }
    assert!(rows >= 20);
}

#[test]
fn replay_fixtures() {
    replay::<f64>(include_str!("data/pure_concurrence.tsv"));
    replay::<f32>(include_str!("data/pure_concurrence_f32.tsv"));
}

fn properties<T: Float>() {
    let mut bell = [Complex::zero(); 4];
    bell[0] = Complex::real(T::ONE / T::from_usize(2).sqrt());
    bell[3] = bell[0];
    let c = concurrence_pure(&bell).unwrap();
    assert!(common::close(c, T::ONE, 64.0));
    let mut product = [Complex::zero(); 6];
    product[1] = Complex::one();
    assert!(common::close(
        i_concurrence(2, 3, &product).unwrap(),
        T::ZERO,
        64.0
    ));
    assert!(common::close(i_concurrence(2, 2, &bell).unwrap(), c, 64.0));
    let swapped = [bell[0], bell[2], bell[1], bell[3]];
    assert!(common::close(concurrence_pure(&swapped).unwrap(), c, 64.0));
    let phase = Complex::new(T::ZERO, T::ONE);
    let phased: Vec<_> = bell.iter().map(|z| *z * phase).collect();
    assert!(common::close(concurrence_pure(&phased).unwrap(), c, 64.0));
}

#[test]
fn identities_and_edges() {
    properties::<f32>();
    properties::<f64>();
    assert!(matches!(
        i_concurrence::<f64>(0, 1, &[]),
        Err(Error::InvalidInput { name: "da", .. })
    ));
    assert!(matches!(
        i_concurrence::<f64>(2, 0, &[]),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        i_concurrence::<f64>(64, 2, &[]),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        concurrence_pure::<f64>(&[]),
        Err(Error::InvalidInput { name: "psi", .. })
    ));
}
