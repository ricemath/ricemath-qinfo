//! Choi reshuffling and channel defects: routes O, X and P.
#[cfg(test)]
mod common;
use ricemath_qinfo::represent::{
    choi_from_kraus, choi_from_superoperator, superoperator_from_choi, superoperator_from_kraus,
    trace_preserving_defect, unital_defect,
};
use ricemath_qinfo::{Complex, Error, Float};

fn bits<T: Float>(z: &Complex<T>) -> (u64, u64) {
    (z.re.to_f64().to_bits(), z.im.to_f64().to_bits())
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let ints = common::ints(r[3]);
        let a = common::cm(&common::args::<T>(r[4]));
        let sentinel = Complex::new(T::from_f64(17.0), T::from_f64(-19.0));
        let mut out = vec![sentinel; ints[1]];
        let index = match r[0] {
            "superoperator_from_choi" => 0,
            "choi_from_superoperator" => 1,
            "trace_preserving_defect" => 2,
            "unital_defect" => 3,
            _ => panic!("unknown function"),
        };
        counts[index] += 1;
        let got = match index {
            0 => superoperator_from_choi(ints[0], &a, &mut out)
                .map(|()| common::flat(&out[..ints[0].pow(4)])),
            1 => choi_from_superoperator(ints[0], &a, &mut out)
                .map(|()| common::flat(&out[..ints[0].pow(4)])),
            2 => trace_preserving_defect(ints[0], &a).map(|v| vec![v]),
            _ => unital_defect(ints[0], &a).map(|v| vec![v]),
        };
        if let Some(want) = r[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}"
            );
            assert!(out.iter().all(|z| bits(z) == bits(&sentinel)));
        } else {
            let y = got.unwrap();
            let (o, x) = (common::nums(r[6]), common::nums(r[9]));
            assert_eq!(y.len(), o.len());
            assert_eq!(y.len(), x.len());
            let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
            for ((v, o), x) in y.iter().zip(o).zip(x) {
                assert!(common::within((v.to_f64() - o).abs(), bound), "O: {line}");
                assert!(
                    common::within((v.to_f64() - x).abs(), bound + (x - o).abs()),
                    "X: {line}"
                );
            }
            if index < 2 && out.len() > ints[0].pow(4) {
                assert_eq!(bits(out.last().unwrap()), bits(&sentinel));
            }
        }
    }
    assert!(counts.iter().all(|n| *n >= 12));
}

fn properties<T: Float>() {
    for d in [1_usize, 2, 3, 4, 8] {
        let mut k = vec![Complex::zero(); d * d];
        for i in 0..d {
            k[i * d + (i + 1) % d] = Complex::new(T::ZERO, T::ONE);
        }
        let mut j = vec![Complex::zero(); d.pow(4)];
        let mut s = j.clone();
        let mut back = j.clone();
        for n in 0..2 {
            if n == 1 {
                k = (0..3 * d * d)
                    .map(|v| {
                        Complex::new(
                            T::from_usize(v % 7) / T::from_usize(8),
                            -T::from_usize(v % 11) / T::from_usize(16),
                        )
                    })
                    .collect();
            }
            choi_from_kraus(d, &k, &mut j).unwrap();
            superoperator_from_choi(d, &j, &mut s).unwrap();
            superoperator_from_kraus(d, &k, &mut back).unwrap();
            for (a, b) in s.iter().zip(&back) {
                assert!(common::close(a.re, b.re, 2.0) && common::close(a.im, b.im, 2.0));
            }
            for (n, v) in j.iter_mut().enumerate() {
                *v = Complex::new(T::from_usize(n), -T::from_usize(n + 1));
            }
            j[0].re = -T::ZERO;
            superoperator_from_choi(d, &j, &mut s).unwrap();
            choi_from_superoperator(d, &s, &mut back).unwrap();
            assert!(j.iter().zip(&back).all(|(a, b)| bits(a) == bits(b)));
            superoperator_from_choi(d, &back, &mut j).unwrap();
            assert!(j.iter().zip(&s).all(|(a, b)| bits(a) == bits(b)));
            choi_from_kraus(d, &k, &mut j).unwrap();
            for defect in [
                trace_preserving_defect(d, &j).unwrap(),
                unital_defect(d, &j).unwrap(),
            ] {
                assert!(defect >= T::ZERO);
                if n == 0 {
                    assert!(common::close(defect, T::ZERO, 32.0));
                }
            }
        }
    }
}
#[test]
fn oracle_replay() {
    replay::<f64>(include_str!("data/choi_superop.tsv"));
    replay::<f32>(include_str!("data/choi_superop_f32.tsv"));
}
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
