//! Independent reference replay and Stinespring properties for both precisions.
#[cfg(test)]
mod common;
use ricemath_qinfo::represent::{
    complementary_channel, kraus_from_stinespring, stinespring_from_kraus,
};
use ricemath_qinfo::{Complex, Error, Float, QubitChannel};

fn run<T: Float>(f: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let (d, n) = (i[0], i[1]);
    let z = common::cm(a);
    let mut out = common::zeros(i[4]);
    let mut work = common::zeros(i[5]);
    match f {
        "stinespring_from_kraus" => assert_eq!(stinespring_from_kraus(d, &z, &mut out)?, n),
        "kraus_from_stinespring" => kraus_from_stinespring(d, n, &z, &mut out)?,
        "complementary_channel" => {
            let (k, rho) = z.split_at(i[2]);
            assert_eq!(complementary_channel(d, k, rho, &mut out, &mut work)?, n);
        }
        _ => panic!("unknown function {f}"),
    }
    Ok(common::flat(&out))
}

fn replay<T: Float>() {
    let source = if T::MANTISSA_DIGITS == 53 {
        include_str!("data/stinespring.tsv")
    } else {
        include_str!("data/stinespring_f32.tsv")
    };
    let mut counts = (0, 0, 0);
    for line in source.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let got = run(c[0], &common::ints(c[3]), &common::args::<T>(c[4]));
        if c[5] != "-" {
            counts.1 += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput {name, ..})
                if Some(name) == c[5].strip_prefix("InvalidInput:")),
                "{line}: {got:?}"
            );
            continue;
        }
        counts.0 += 1;
        let y = got.unwrap();
        let o = common::nums(c[6]);
        let x = common::nums(c[9]);
        assert_eq!(y.len(), o.len());
        assert_eq!(x.len(), o.len());
        let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
        let gap = x
            .iter()
            .zip(&o)
            .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        for ((v, o), x) in y.iter().zip(o).zip(x) {
            assert!(common::within((v.to_f64() - o).abs(), bound), "O: {line}");
            assert!(
                common::within((v.to_f64() - x).abs(), bound + gap),
                "X: {line}"
            );
        }
        counts.2 += 1;
    }
    assert_eq!(counts, (15, 10, 15));
}

fn properties<T: Float>() {
    for channel in [QubitChannel::AmplitudeDamping, QubitChannel::Depolarizing] {
        let mut k = common::zeros(16);
        let n = ricemath_qinfo::channel::qubit_channel_kraus(channel, T::from_f64(0.3), &mut k)
            .unwrap();
        k.truncate(n * 4);
        let mut v = common::zeros(n * 4 + 1);
        v[n * 4] = Complex::one();
        assert_eq!(stinespring_from_kraus(2, &k, &mut v).unwrap(), n);
        assert!(common::close(v[n * 4].re, T::ONE, 0.0));
        let mut back = common::zeros(n * 4);
        kraus_from_stinespring(2, n, &v[..n * 4], &mut back).unwrap();
        for (a, b) in common::flat(&k).iter().zip(common::flat(&back)) {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        for i in 0..2 {
            for j in 0..2 {
                let sum = (0..2 * n).fold(Complex::zero(), |s, r| {
                    s + v[r * 2 + i].conj() * v[r * 2 + j]
                });
                assert!(common::close(
                    sum.re,
                    if i == j { T::ONE } else { T::ZERO },
                    16.0
                ));
                assert!(common::close(sum.im, T::ZERO, 16.0));
            }
        }
        let rho = [
            Complex::real(T::from_f64(0.25)),
            Complex::new(T::ZERO, T::from_f64(0.125)),
            Complex::new(T::ZERO, T::from_f64(-0.125)),
            Complex::real(T::from_f64(0.75)),
        ];
        let mut out = common::zeros(n * n + 1);
        out[n * n] = Complex::one();
        let mut work = common::zeros(n * 4 + 1);
        work[n * 4] = Complex::one();
        complementary_channel(2, &k, &rho, &mut out, &mut work).unwrap();
        let tr = (0..n).fold(Complex::zero(), |s, m| s + out[m * n + m]);
        assert!(common::close(tr.re, T::ONE, 16.0) && common::close(tr.im, T::ZERO, 16.0));
        assert!(common::close(out[n * n].re, T::ONE, 0.0));
        assert!(common::close(work[n * 4].re, T::ONE, 0.0));
    }
}

#[test]
fn replay_f64() {
    replay::<f64>();
}
#[test]
fn replay_f32() {
    replay::<f32>();
}
#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}
