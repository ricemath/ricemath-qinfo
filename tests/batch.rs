//! Tests of the batch functions: each lane has the bits and the error of the scalar function.

#[cfg(test)]
mod common;

use ricemath_qinfo::batch::{
    BatchError, batch_kernel, bloch_vector_batch, concurrence_pure_batch, density_from_bloch_batch,
};
use ricemath_qinfo::bloch::{bloch_vector, density_from_bloch};
use ricemath_qinfo::concurrence::concurrence_pure;
use ricemath_qinfo::{Complex, Error, Float};

const COUNTS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn bits<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}

/// The argument rows of one function in the fixture, with the wanted length.
fn fixture_rows<T: Float>(function: &str, len: usize) -> Vec<Vec<T>> {
    let t = common::Table::read::<T>();
    let (cf, ca) = (t.col("function"), t.col("args"));
    let rows: Vec<Vec<T>> = t
        .rows
        .iter()
        .filter(|r| r[cf] == function)
        .map(|r| common::args::<T>(&r[ca]))
        .filter(|a| a.len() == len)
        .collect();
    assert!(rows.len() >= 5, "{function}: few rows");
    rows
}

/// The ket rows (4 amplitudes) of the pure-state concurrence fixture.
fn pure_rows<T: Float>() -> Vec<Vec<T>> {
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("data/pure_concurrence.tsv")
    } else {
        include_str!("data/pure_concurrence_f32.tsv")
    };
    let rows: Vec<Vec<T>> = text
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .filter(|l| l.starts_with("concurrence_pure"))
        .map(|l| common::args::<T>(l.split('\t').nth(4).unwrap_or_default()))
        .filter(|a| a.len() == 8)
        .collect();
    assert!(rows.len() >= 5);
    rows
}

/// `n` lanes made by cycling the fixture rows, flat.
fn lanes<T: Float>(rows: &[Vec<T>], n: usize) -> Vec<T> {
    rows.iter().cycle().take(n).flatten().copied().collect()
}

fn same_status(a: &[Result<(), Error>], b: &[Result<(), Error>]) {
    assert_eq!(a, b);
}

fn check_bloch<T: Float>(flat: &[T], n: usize) {
    let rho = common::cm(flat);
    let mut out = vec![T::NAN; 3 * n];
    let mut status = vec![Ok(()); n];
    bloch_vector_batch(&rho, &mut out, &mut status).unwrap();
    for (i, s) in status.iter().enumerate() {
        match bloch_vector(&rho[4 * i..4 * i + 4]) {
            Ok(r) => {
                assert_eq!(*s, Ok(()));
                for k in 0..3 {
                    assert_eq!(bits(out[3 * i + k]), bits(r[k]), "lane {i}");
                }
            }
            Err(e) => {
                assert_eq!(*s, Err(e));
                assert!(out[3 * i..3 * i + 3].iter().all(|v| v.is_nan()));
            }
        }
    }
}

fn check_density<T: Float>(flat: &[T], n: usize) {
    let mut out = common::zeros::<T>(4 * n);
    let mut status = vec![Ok(()); n];
    density_from_bloch_batch(flat, &mut out, &mut status).unwrap();
    for (i, s) in status.iter().enumerate() {
        let mut one = common::zeros::<T>(4);
        let r = [flat[3 * i], flat[3 * i + 1], flat[3 * i + 2]];
        let want = density_from_bloch(r, &mut one);
        assert_eq!(*s, want, "lane {i}");
        if want.is_ok() {
            for k in 0..4 {
                assert_eq!(bits(out[4 * i + k].re), bits(one[k].re));
                assert_eq!(bits(out[4 * i + k].im), bits(one[k].im));
            }
        }
    }
}

fn check_concurrence<T: Float>(flat: &[T], n: usize) {
    let psi = common::cm(flat);
    let mut out = vec![T::NAN; n];
    let mut status = vec![Ok(()); n];
    concurrence_pure_batch(&psi, &mut out, &mut status).unwrap();
    for (i, s) in status.iter().enumerate() {
        match concurrence_pure(&psi[4 * i..4 * i + 4]) {
            Ok(c) => {
                assert_eq!(*s, Ok(()));
                assert_eq!(bits(out[i]), bits(c), "lane {i}");
            }
            Err(e) => assert_eq!((*s, out[i].is_nan()), (Err(e), true)),
        }
    }
}

fn fixture_lanes<T: Float>() {
    let rho = fixture_rows::<T>("bloch_vector", 8);
    let bloch = fixture_rows::<T>("density_from_bloch", 3);
    let psi = pure_rows::<T>();
    for n in COUNTS {
        check_bloch(&lanes(&rho, n), n);
        check_density(&lanes(&bloch, n), n);
        check_concurrence(&lanes(&psi, n), n);
    }
}

#[test]
fn fixture_lanes_f64() {
    fixture_lanes::<f64>();
}

#[test]
fn fixture_lanes_f32() {
    fixture_lanes::<f32>();
}

#[test]
fn bad_value_in_one_lane_only() {
    // Given 65 lanes with a NaN or an infinity in one lane, when run, then only that lane fails.
    let rows = fixture_rows::<f64>("density_from_bloch", 3);
    let good = rows
        .iter()
        .filter(|r| r.iter().all(|v| v.is_finite()))
        .count();
    assert!(good >= 1);
    let base: Vec<Vec<f64>> = rows
        .into_iter()
        .filter(|r| r.iter().all(|v| v.is_finite()))
        .collect();
    for bad in [f64::NAN, f64::INFINITY] {
        let mut flat = lanes(&base, 65);
        flat[3 * 30 + 1] = bad;
        check_density(&flat, 65);
        let mut out = common::zeros::<f64>(4 * 65);
        let mut status = vec![Ok(()); 65];
        density_from_bloch_batch(&flat, &mut out, &mut status).unwrap();
        let failed: Vec<usize> = (0..65).filter(|&i| status[i].is_err()).collect();
        assert_eq!(failed, vec![30]);
    }
    let mut psi = common::cm(&lanes(&pure_rows::<f64>(), 65));
    psi[4 * 7 + 2] = Complex::new(f64::NAN, 0.0);
    let mut out = vec![0.0; 65];
    let mut status = vec![Ok(()); 65];
    concurrence_pure_batch(&psi, &mut out, &mut status).unwrap();
    assert!(status[7].is_err());
    assert_eq!(status.iter().filter(|s| s.is_err()).count() >= 1, true);
    same_status(&status[8..9], &[concurrence_pure(&psi[32..36]).map(|_| ())]);
}

#[test]
fn length_errors_write_nothing() {
    // Given each wrong length, when run, then the length error comes and nothing is written.
    let mut status = vec![Ok(()); 3];
    let rho = common::zeros::<f64>(12);
    let mut out = vec![7.0; 9];
    let cases = [
        (11, 9, "rho", 11),
        (13, 9, "rho", 13),
        (12, 8, "out", 8),
        (12, 10, "out", 10),
    ];
    for (rho_len, out_len, name, got) in cases {
        let padded = common::zeros::<f64>(13);
        let mut wide = vec![7.0; 10];
        let r = bloch_vector_batch(&padded[..rho_len], &mut wide[..out_len], &mut status);
        assert!(
            matches!(r, Err(BatchError::Length { name: n, got: g, .. }) if n == name && g == got)
        );
        assert!(wide.iter().all(|v| *v == 7.0));
    }
    let mut dens = common::zeros::<f64>(12);
    let err = density_from_bloch_batch(&[0.0; 8], &mut dens, &mut status);
    assert_eq!(
        err,
        Err(BatchError::Length {
            name: "r",
            expected: 9,
            got: 8
        })
    );
    let err = density_from_bloch_batch(&[0.0; 9], &mut dens[..11], &mut status);
    assert_eq!(
        err,
        Err(BatchError::Length {
            name: "out",
            expected: 12,
            got: 11
        })
    );
    let mut one = vec![7.0; 2];
    let err = concurrence_pure_batch(&rho, &mut one, &mut status);
    assert_eq!(
        err,
        Err(BatchError::Length {
            name: "out",
            expected: 3,
            got: 2
        })
    );
    let err = concurrence_pure_batch(&rho[..8], &mut out[..3], &mut status);
    assert_eq!(
        err,
        Err(BatchError::Length {
            name: "psi",
            expected: 12,
            got: 8
        })
    );
    assert!(one.iter().all(|v| *v == 7.0));
    assert!(
        dens.iter()
            .all(|z| z.re.to_bits() == 0 && z.im.to_bits() == 0)
    );
    assert_eq!(batch_kernel(), "scalar");
}
