//! Realignment and CCNR: independent reference replay and route P properties.
#[cfg(test)]
mod common;

use ricemath_qinfo::ppt::{ccnr_norm, realign};
use ricemath_qinfo::{Complex, Error, Float, purity};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let ints: Vec<usize> = r[3].split(';').map(|s| s.parse().unwrap()).collect();
        let (da, db) = (ints[0], ints[1]);
        let rho = common::cm(&common::args::<T>(r[4]));
        let sentinel = Complex::real(T::from_f64(17.0));
        let mut out = vec![sentinel; ints[2]];
        let got = if r[0] == "realign" {
            realign(da, db, &rho, &mut out).map(|()| common::flat(&out[..da * da * db * db]))
        } else {
            ccnr_norm(da, db, &rho, &mut out).map(|v| vec![v])
        };
        if let Some(want) = r[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}"
            );
            assert!(
                out.iter()
                    .all(|z| z.re.to_f64().to_bits() == sentinel.re.to_f64().to_bits())
            );
        } else {
            let y: Vec<_> = got.unwrap().iter().map(|v| v.to_f64()).collect();
            let (o, x) = (common::nums(r[6]), common::nums(r[9]));
            assert_eq!(y.len(), o.len());
            let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
            for ((y, o), x) in y.iter().zip(o).zip(x) {
                assert!(
                    common::within((y - o).abs(), bound),
                    "O: {line}: {y} vs {o}"
                );
                assert!(
                    common::within((y - x).abs(), bound + (x - o).abs()),
                    "X: {line}"
                );
            }
            assert_eq!(
                out.last().unwrap().re.to_f64().to_bits(),
                sentinel.re.to_f64().to_bits()
            );
        }
        count += 1;
    }
    assert_eq!(count, 56);
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let mut rho = [z; 16];
    rho[0] = Complex::one();
    let mut work = [z; 48];
    assert!(common::close(
        ccnr_norm(2, 2, &rho, &mut work).unwrap(),
        T::ONE,
        32.0
    ));
    for p in [1.0, 0.5] {
        rho.fill(z);
        for i in 0..4 {
            rho[i * 4 + i] = Complex::real(T::from_f64((1.0 - p) / 4.0));
        }
        for i in [0, 3, 12, 15] {
            rho[i].re = rho[i].re + T::from_f64(p / 2.0);
        }
        let norm = ccnr_norm(2, 2, &rho, &mut work).unwrap();
        assert!(norm > T::ONE);
        assert!(common::close(
            norm,
            T::from_f64((1.0 + 3.0 * p) / 2.0),
            32.0
        ));
        let mut out = [z; 16];
        realign(2, 2, &rho, &mut out).unwrap();
        let sum = out.iter().fold(T::ZERO, |s, v| s + v.norm_sqr());
        assert!(common::close(sum, purity(4, &rho).unwrap(), 32.0));
    }
    // Accepted Hermitian roundoff must use the lower triangle and real diagonal.
    rho[0].im = T::EPSILON;
    rho[3].re = rho[3].re + T::EPSILON;
    let mut out = [z; 16];
    realign(2, 2, &rho, &mut out).unwrap();
    assert_eq!(out[0].im.to_f64().to_bits(), T::ZERO.to_f64().to_bits());
    assert_eq!(out[5].re.to_f64().to_bits(), rho[12].re.to_f64().to_bits());
    for (da, db) in [(1, 1), (1, 64), (8, 8)] {
        let rho = vec![z; da * da * db * db];
        let mut out = vec![z; rho.len() + 2 * da * da * da * da];
        assert!(common::close(
            ccnr_norm(da, db, &rho, &mut out).unwrap(),
            T::ZERO,
            32.0
        ));
        realign(da, db, &rho, &mut out).unwrap();
    }
}

#[test]
fn replay_and_properties() {
    replay::<f64>(include_str!("data/realignment.tsv"));
    replay::<f32>(include_str!("data/realignment_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
