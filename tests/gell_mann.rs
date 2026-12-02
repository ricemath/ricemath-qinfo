//! Gell-Mann replay (O, X, errors) and dimension-independent identities (P).
#[cfg(test)]
mod common;
use ricemath_qinfo::bloch::{density_from_gell_mann, gell_mann_vector};
use ricemath_qinfo::{Complex, Error, Float, bloch_vector, density_from_bloch, purity};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let i = common::ints(c[3]);
        let args = common::args::<T>(c[4]);
        let mut real = vec![T::ONE; i[1] + 1];
        let mut matrix = vec![Complex::one(); i[1] + 1];
        let result = match c[0] {
            "gell_mann_vector" => gell_mann_vector(i[0], &common::cm(&args), &mut real[..i[1]])
                .map(|()| real[..i[1]].to_vec()),
            "density_from_gell_mann" => density_from_gell_mann(i[0], &args, &mut matrix[..i[1]])
                .map(|()| common::flat(&matrix[..i[1]])),
            other => panic!("unknown function {other}"),
        };
        assert_eq!(real[i[1]].to_f64().to_bits(), 1.0_f64.to_bits());
        assert_eq!(matrix[i[1]], Complex::one());
        if let Some(name) = c[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}"
            );
            assert!(
                real.iter()
                    .all(|v| v.to_f64().to_bits() == 1.0_f64.to_bits())
            );
            assert!(matrix.iter().all(|v| *v == Complex::one()));
            counts[1] += 1;
        } else {
            assert_eq!(c[5], "-");
            let y = result.unwrap();
            let o = common::nums(c[6]);
            let x = common::nums(c[9]);
            assert_eq!(y.len(), o.len());
            assert_eq!(x.len(), o.len());
            let bound = common::num(c[8]) * common::eps::<T>() * common::num(c[7]);
            for ((y, o), x) in y.iter().zip(o).zip(x) {
                assert!(common::within((y.to_f64() - o).abs(), bound), "{line}: {y}");
                assert!(common::within(
                    (y.to_f64() - x).abs(),
                    bound + (x - o).abs()
                ));
            }
            counts[0] += 1;
        }
    }
    assert_eq!(counts, [38, 12]);
}
#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/gell_mann.tsv"));
    replay::<f32>(include_str!("data/gell_mann_f32.tsv"));
}

fn identities<T: Float>() {
    for d in [2, 3, 4, 8, 64] {
        let r: Vec<T> = (0..d * d - 1)
            .map(|i| T::from_usize(i % 7) / T::from_u32(32))
            .collect();
        let mut rho = common::zeros(d * d + 1);
        rho[d * d] = Complex::one();
        density_from_gell_mann(d, &r, &mut rho).unwrap();
        assert_eq!(rho[d * d], Complex::one());
        let mut back = vec![T::ONE; d * d];
        gell_mann_vector(d, &rho[..d * d], &mut back).unwrap();
        assert_eq!(back[d * d - 1].to_f64().to_bits(), 1.0_f64.to_bits());
        let bound = 256.0 * common::eps::<T>() * T::from_usize(d).to_f64();
        for (a, b) in r.iter().zip(&back) {
            assert!(common::within((a.to_f64() - b.to_f64()).abs(), bound));
        }
        let norm: f64 = r.iter().map(|v| v.to_f64().powi(2)).sum();
        let p = purity(d, &rho[..d * d]).unwrap().to_f64();
        assert!(common::within(
            (p - 1.0 / T::from_usize(d).to_f64() - norm / 2.0).abs(),
            bound
        ));
        if d == 2 {
            let old = bloch_vector(&rho[..4]).unwrap();
            for (a, b) in old.iter().zip(&r) {
                assert!(common::within((a.to_f64() - b.to_f64()).abs(), bound));
            }
            let mut old_rho = common::zeros(4);
            density_from_bloch([r[0], r[1], r[2]], &mut old_rho).unwrap();
            for (a, b) in old_rho.iter().zip(&rho) {
                assert!(common::within((*a - *b).abs().to_f64(), bound));
            }
        }
        let mut again = common::zeros(d * d);
        density_from_gell_mann(d, &back[..d * d - 1], &mut again).unwrap();
        for (a, b) in again.iter().zip(&rho) {
            assert!(common::within((*a - *b).abs().to_f64(), bound));
        }
    }
}
#[test]
fn round_trip_purity_and_qubit_convention() {
    identities::<f32>();
    identities::<f64>();
}
