//! Choi reshuffling and channel defects: routes O, X and P.
#[cfg(test)]
mod common;
use ricemath_qinfo::represent::{
    choi_from_kraus, choi_from_superoperator, superoperator_from_choi, superoperator_from_kraus,
    trace_preserving_defect, unital_defect,
};
use ricemath_qinfo::{Complex, Error, Float};
fn replay<T: Float>(text: &str) {
    let bits = |z: &Complex<T>| (z.re.to_f64().to_bits(), z.im.to_f64().to_bits());
    let mut counts = [0; 4];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let ints = common::sizes(r[3]);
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
            let err = got.unwrap_err();
            assert!(
                matches!(err, Error::InvalidInput { name, .. } if name == want),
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
                assert!((v.to_f64() - x).abs() <= bound + (x - o).abs(), "X: {line}");
            }
            assert_eq!(bits(out.last().unwrap()), bits(&sentinel));
        }
    }
    assert_eq!(counts, [29, 29, 28, 28]);
}
fn properties<T: Float>() {
    let bits = |z: &Complex<T>| (z.re.to_f64().to_bits(), z.im.to_f64().to_bits());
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
                k.clear();
                for v in 0..3 * d * d {
                    let re = T::from_usize(v % 7) / T::from_usize(8);
                    let im = -T::from_usize(v % 11) / T::from_usize(16);
                    k.push(Complex::new(re, im));
                }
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
            assert!(trace_preserving_defect(d, &j).is_ok() && unital_defect(d, &j).is_ok());
            superoperator_from_choi(d, &j, &mut s).unwrap();
            choi_from_superoperator(d, &s, &mut back).unwrap();
            assert!(j.iter().zip(&back).all(|(a, b)| bits(a) == bits(b)));
            superoperator_from_choi(d, &back, &mut j).unwrap();
            assert!(j.iter().zip(&s).all(|(a, b)| bits(a) == bits(b)));
            choi_from_kraus(d, &k, &mut j).unwrap();
            for defect_fn in [trace_preserving_defect, unital_defect] {
                let defect = defect_fn(d, &j).unwrap();
                assert!(defect >= T::ZERO);
                if n == 0 {
                    assert!(common::close(defect, T::ZERO, 32.0));
                }
            }
        }
    }
}
#[test]
fn oracle_replay_and_route_p() {
    replay::<f64>(include_str!("data/choi_superop.tsv"));
    replay::<f32>(include_str!("data/choi_superop_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
