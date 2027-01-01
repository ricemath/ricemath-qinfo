//! Coverage of indexed C number forms and checked exact integer input.
use ricemath_qinfo::{Complex, ExactNumber};
use ricemath_qinfo_capi::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[cfg(test)]
mod common {}

#[test]
fn indexed_forms_are_exported_or_explained() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_qinfo.h")).unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let coverage = fs::read_to_string(root.join("docs/c-number-forms.tsv")).unwrap();
    let covered: BTreeSet<_> = coverage
        .lines()
        .skip(1)
        .map(|l| l.split('\t').next().unwrap())
        .collect();
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let name = row.get(1).unwrap();
        if header.contains(&format!(" rm_qinfo_{name}(")) {
            assert!(covered.contains(name), "missing coverage for {name}");
        }
    }
    for line in coverage.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let name = row.first().unwrap();
        for (column, suffix) in [(1, "f32"), (2, "ratio"), (3, "i64")] {
            if row.get(column) == Some(&"yes") {
                assert!(header.contains(&format!(" rm_qinfo_{name}_{suffix}(")));
            } else {
                assert!(
                    !row.get(4).unwrap().is_empty(),
                    "{name}_{suffix} needs a reason"
                );
            }
        }
    }
}

#[test]
fn scalar_ratio_examples_and_integer_forms_match_plain_calls() {
    let mut plain = [Complex::zero(); 16];
    let mut exact = plain;
    let mut count = 0;
    let quarter = RmRatio { num: 1, den: 4 };
    let eighth = RmRatio { num: 1, den: 8 };
    let half = RmRatio { num: 1, den: 2 };
    let detail = core::ptr::null_mut();
    // SAFETY: all buffers have the required length, are aligned and disjoint.
    unsafe {
        assert_eq!(
            rm_qinfo_pauli_channel_kraus(
                0.25,
                0.125,
                0.125,
                plain.as_mut_ptr(),
                16,
                &mut count,
                detail
            ),
            0
        );
        assert_eq!(
            rm_qinfo_pauli_channel_kraus_ratio(
                quarter,
                eighth,
                eighth,
                exact.as_mut_ptr(),
                16,
                &mut count,
                detail
            ),
            0
        );
        assert_eq!(plain, exact);
        assert_eq!(
            rm_qinfo_generalized_amplitude_damping_kraus(
                0.25,
                0.5,
                plain.as_mut_ptr(),
                16,
                &mut count,
                detail
            ),
            0
        );
        assert_eq!(
            rm_qinfo_generalized_amplitude_damping_kraus_ratio(
                quarter,
                half,
                exact.as_mut_ptr(),
                16,
                &mut count,
                detail
            ),
            0
        );
        assert_eq!(plain, exact);
        assert_eq!(
            rm_qinfo_qubit_channel_kraus(0, 0.25, plain.as_mut_ptr(), 16, &mut count, detail),
            0
        );
        assert_eq!(
            rm_qinfo_qubit_channel_kraus_ratio(
                0,
                quarter,
                exact.as_mut_ptr(),
                16,
                &mut count,
                detail
            ),
            0
        );
        assert_eq!(plain, exact);
        let rho = [
            Complex::one(),
            Complex::zero(),
            Complex::zero(),
            Complex::zero(),
        ];
        assert_eq!(
            rm_qinfo_depolarize(2, 0.25, rho.as_ptr(), 4, plain.as_mut_ptr(), 4, detail),
            0
        );
        assert_eq!(
            rm_qinfo_depolarize_ratio(2, quarter, rho.as_ptr(), 4, exact.as_mut_ptr(), 4, detail),
            0
        );
        assert_eq!(plain, exact);
        for p in [0, 1] {
            assert_eq!(
                rm_qinfo_pauli_channel_kraus_i64(
                    p,
                    0,
                    0,
                    exact.as_mut_ptr(),
                    16,
                    &mut count,
                    detail
                ),
                0
            );
            assert_eq!(
                rm_qinfo_generalized_amplitude_damping_kraus_i64(
                    p,
                    p,
                    exact.as_mut_ptr(),
                    16,
                    &mut count,
                    detail
                ),
                0
            );
            assert_eq!(
                rm_qinfo_qubit_channel_kraus_i64(0, p, exact.as_mut_ptr(), 16, &mut count, detail),
                0
            );
            assert_eq!(
                rm_qinfo_depolarize_i64(2, p, rho.as_ptr(), 4, exact.as_mut_ptr(), 4, detail),
                0
            );
        }
        let mixed = [
            Complex::real(0.5),
            Complex::zero(),
            Complex::zero(),
            Complex::real(0.5),
        ];
        let mut a = 0.0_f64;
        let mut b = 0.0_f64;
        assert_eq!(
            rm_qinfo_renyi_entropy(
                2,
                2.0,
                mixed.as_ptr(),
                4,
                plain.as_mut_ptr(),
                4,
                &mut a,
                detail
            ),
            0
        );
        assert_eq!(
            rm_qinfo_renyi_entropy_ratio(
                2,
                RmRatio { num: 2, den: 1 },
                mixed.as_ptr(),
                4,
                exact.as_mut_ptr(),
                4,
                &mut b,
                detail
            ),
            0
        );
        assert_eq!(a.to_bits(), b.to_bits());
        assert_eq!(
            rm_qinfo_renyi_entropy_i64(
                2,
                2,
                mixed.as_ptr(),
                4,
                exact.as_mut_ptr(),
                4,
                &mut b,
                detail
            ),
            0
        );
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn rounded_integer_ratio_and_pointer_errors_are_checked() {
    let mut out = [Complex::zero(); 16];
    let mut count = 73;
    let mut detail = RmQinfoErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: buffers and detail are valid; deliberate null is a checked error input.
    unsafe {
        let big = 9_007_199_254_740_993_i64;
        for value in [
            RmRatio { num: big, den: 1 },
            RmRatio { num: 1, den: 0 },
            RmRatio { num: -big, den: -1 },
        ] {
            let code = rm_qinfo_qubit_channel_kraus_ratio(
                0,
                value,
                out.as_mut_ptr(),
                16,
                &mut count,
                &mut detail,
            );
            assert_eq!(code, 513);
            assert_eq!(detail.code, code);
            assert_eq!(count, 73);
        }
        assert_eq!(
            rm_qinfo_qubit_channel_kraus_i64(0, big, out.as_mut_ptr(), 16, &mut count, &mut detail),
            513
        );
        assert_eq!(
            rm_qinfo_qubit_channel_kraus_i64(
                0,
                big,
                core::ptr::null_mut(),
                8,
                &mut count,
                &mut detail
            ),
            771
        );
        let mut single = [Complex::<f32>::zero(); 16];
        assert_ne!(
            rm_qinfo_qubit_channel_kraus_f32(
                0,
                f32::INFINITY,
                single.as_mut_ptr(),
                16,
                &mut count,
                &mut detail
            ),
            0
        );
    }
    assert!(big_input().to_f64().is_none());
}

fn big_input() -> i64 {
    9_007_199_254_740_993
}
