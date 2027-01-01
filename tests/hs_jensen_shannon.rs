//! Hilbert-Schmidt and Jensen-Shannon distances: oracle replay and route P.
#[cfg(test)]
mod common;

use common::close;
use ricemath_qinfo::distance::{hilbert_schmidt_distance as hs, jensen_shannon_divergence as js};
use ricemath_qinfo::{Complex, Float};

fn properties<T: Float>() {
    let (z, one) = (Complex::zero(), Complex::one());
    let (rho, sigma) = ([one, z, z, z], [z, z, z, one]);
    let mut work = [z; 8];
    for (other, h, j) in [(&rho, T::ZERO, T::ZERO), (&sigma, T::TWO.sqrt(), T::ONE)] {
        assert!(close(hs(2, &rho, other).unwrap(), h, 16.0));
        assert!(close(js(2, &rho, other, &mut work).unwrap(), j, 16.0));
    }
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    assert!(text.starts_with("# tools/oracle/gen_hs_jensen_shannon.py; version 1;"));
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 10);
        let ints = common::sizes(r[3]);
        let a = common::args::<T>(r[4]);
        let (left, right) = a.split_at(2 * ints[1]);
        let (rho, sigma) = (common::cm(left), common::cm(right));
        let mut work = common::zeros::<T>(ints[2]);
        let got = match r[0] {
            "hilbert_schmidt_distance" => hs(ints[0], &rho, &sigma),
            "jensen_shannon_divergence" => js(ints[0], &rho, &sigma, &mut work),
            other => panic!("unknown function {other}"),
        };
        if let Some(want) = r[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(ricemath_qinfo::Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
        } else {
            let y = got.unwrap().to_f64();
            let (o, x) = (common::num(r[6]), common::num(r[9]));
            let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
            assert!(common::within((y - o).abs(), bound), "route O: {line}: {y}");
            assert!(
                common::within((y - x).abs(), bound + (x - o).abs()),
                "route X: {line}"
            );
            let h = hs(ints[0], &rho, &sigma).unwrap();
            let j = js(ints[0], &rho, &sigma, &mut work).unwrap().to_f64();
            let t =
                ricemath_qinfo::distance::trace_distance(ints[0], &rho, &sigma, &mut work).unwrap();
            assert!(j >= 0.0 && j <= 1.0 + bound);
            assert!(h.to_f64() <= 2.0 * t.to_f64() + bound);
        }
        count += 1;
    }
    assert_eq!(count, 50);
}

#[test]
fn replay_all() {
    replay::<f64>(include_str!("data/hs_jensen_shannon.tsv"));
    replay::<f32>(include_str!("data/hs_jensen_shannon_f32.tsv"));
}

#[test]
fn boundaries() {
    let (z, one) = (Complex::zero(), Complex::real(1.0_f64));
    let a = [one, z, z, z];
    let bad = [one, z, z, Complex::real(-0.125)];
    for (rho, sigma, n, want) in [
        (&a, &a, 7, "work"),
        (&bad, &a, 8, "rho"),
        (&a, &bad, 8, "sigma"),
    ] {
        let mut w = vec![z; n];
        assert!(
            matches!(js(2, rho, sigma, &mut w), Err(ricemath_qinfo::Error::InvalidInput { name, .. }) if name == want)
        );
    }
    for magnitude in [1e-300, 1e300] {
        let a = [Complex::real(magnitude), z, z, Complex::real(magnitude)];
        let h = hs(2, &a, &[z; 4]).unwrap();
        // Scaled norm bound: the scaled sum of two squares, square root, rescaling,
        // and division add rounding; k = 32 covers these operations at unit scale.
        assert!((h / magnitude - 2.0_f64.sqrt()).abs() <= 32.0 * f64::EPSILON);
    }
    let mut w = [Complex::real(7.0); 9];
    js(2, &a, &a, &mut w).unwrap();
    assert!(close(w[8].re, 7.0, 0.0));
}
