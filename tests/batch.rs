//! Tests of the batch functions: each lane has the bits and the error of the scalar function.

#[cfg(test)]
mod common;

use ricemath_qinfo::batch::{BatchError, batch_kernel, bloch_vector_batch, concurrence_pure_batch};
use ricemath_qinfo::bloch::bloch_vector;
use ricemath_qinfo::concurrence::concurrence_pure;
use ricemath_qinfo::{Error, Float};

const COUNTS: [usize; 13] = [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200];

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

/// Checks the status and the bits of each lane against the scalar result `want(i)`.
fn check<T: Float, const K: usize>(
    out: &[T],
    status: &[Result<(), Error>],
    want: impl Fn(usize) -> Result<[T; K], Error>,
) {
    for (i, s) in status.iter().enumerate() {
        match want(i) {
            Ok(r) => {
                assert_eq!(*s, Ok(()));
                for k in 0..K {
                    assert_eq!(bits(out[K * i + k]), bits(r[k]), "lane {i}");
                }
            }
            Err(e) => {
                assert_eq!(*s, Err(e));
                assert!(out[K * i..K * i + K].iter().all(|v| v.is_nan()));
            }
        }
    }
}

fn check_bloch<T: Float>(flat: &[T], n: usize) {
    let rho = common::cm(flat);
    let mut out = vec![T::NAN; 3 * n];
    let mut status = vec![Ok(()); n];
    bloch_vector_batch(&rho, &mut out, &mut status).unwrap();
    check(&out, &status, |i| bloch_vector(&rho[4 * i..4 * i + 4]));
}

fn check_concurrence<T: Float>(flat: &[T], n: usize) {
    let psi = common::cm(flat);
    let mut out = vec![T::NAN; n];
    let mut status = vec![Ok(()); n];
    concurrence_pure_batch(&psi, &mut out, &mut status).unwrap();
    check(&out, &status, |i| {
        concurrence_pure(&psi[4 * i..4 * i + 4]).map(|c| [c])
    });
}

fn fixture_lanes<T: Float>() {
    let rho = fixture_rows::<T>("bloch_vector", 8);
    let psi = pure_rows::<T>();
    for n in COUNTS {
        check_bloch(&lanes(&rho, n), n);
        check_concurrence(&lanes(&psi, n), n);
    }
}

#[test]
fn fixture_lanes_f64_f32() {
    fixture_lanes::<f64>();
    fixture_lanes::<f32>();
}

#[test]
fn bad_value_in_one_lane_only() {
    // Given 65 lanes with a NaN or an infinity in one lane, when run, then only that lane fails.
    for bad in [f64::NAN, f64::INFINITY] {
        let mut flat = lanes(&pure_rows::<f64>(), 65);
        flat[2 * (4 * 7 + 2)] = bad;
        check_concurrence(&flat, 65);
        let psi = common::cm(&flat);
        let mut out = vec![0.0; 65];
        let mut status = vec![Ok(()); 65];
        concurrence_pure_batch(&psi, &mut out, &mut status).unwrap();
        assert_eq!(status.iter().filter(|s| s.is_err()).count(), 1);
        assert!(status[7].is_err());
    }
}

#[test]
fn length_errors_write_nothing() {
    // Given each wrong length, when run, then the length error comes and nothing is written.
    let mut st = vec![Ok(()); 3];
    let z = common::zeros::<f64>(13);
    let mut o = [7.0_f64; 13];
    let got = [
        bloch_vector_batch(&z[..11], &mut o[..9], &mut st),
        bloch_vector_batch(&z[..13], &mut o[..9], &mut st),
        bloch_vector_batch(&z[..12], &mut o[..8], &mut st),
        bloch_vector_batch(&z[..12], &mut o[..10], &mut st),
        concurrence_pure_batch(&z[..8], &mut o[..3], &mut st),
        concurrence_pure_batch(&z[..12], &mut o[..2], &mut st),
    ];
    let want = [
        ("rho", 12, 11),
        ("rho", 12, 13),
        ("out", 9, 8),
        ("out", 9, 10),
        ("psi", 12, 8),
        ("out", 3, 2),
    ];
    for (g, (name, expected, got)) in got.into_iter().zip(want) {
        assert_eq!(
            g,
            Err(BatchError::Length {
                name,
                expected,
                got
            })
        );
    }
    assert!(o.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
}

/// Given the feature and CPU, when dispatch runs, then its name matches the selected kernel.
#[test]
fn selected_kernel() {
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let expected = if std::is_x86_feature_detected!("avx2")
        && option_env!("RICEMATH_QINFO_FORCE_SCALAR").is_none()
    {
        "avx2"
    } else {
        expected
    };
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = if option_env!("RICEMATH_QINFO_FORCE_SCALAR").is_none() {
        "neon"
    } else {
        expected
    };
    assert_eq!(batch_kernel(), expected);
}

fn edge_lanes<T: Float>() {
    // Given finite extremes and varied mantissas, when batched, then scalar bits and errors hold.
    let mut flat: Vec<T> = (0..1024_u32)
        .map(|i| T::from_u32((i * 7919) % 1009) / T::from_f64(503.0) - T::ONE)
        .collect();
    check_concurrence(&flat, 128);
    for scale in [
        T::ZERO,
        -T::ZERO,
        T::MIN_POSITIVE,
        T::MIN_POSITIVE * T::EPSILON,
        T::MAX,
    ] {
        flat.fill(scale);
        check_concurrence(&flat, 128);
    }
    for bad in [T::NAN, T::INFINITY] {
        for part in 0..8 {
            let mut psi = lanes(&pure_rows::<T>(), 17);
            psi[8 * 7 + part] = bad;
            check_concurrence(&psi, 17);
            let mut rho = lanes(&fixture_rows::<T>("bloch_vector", 8), 17);
            rho[8 * 7 + part] = bad;
            check_bloch(&rho, 17);
        }
    }
}

#[test]
fn extremes_and_invalid_parts() {
    edge_lanes::<f64>();
    edge_lanes::<f32>();
}
