//! Concurrent C calls reproduce every result bit and error detail of a serial fixture run.
use ricemath_qinfo::{Complex, Float};
use ricemath_qinfo_capi::{self as c, RmQinfoErrorDetail};

#[cfg(test)]
mod common {
    use super::*;

    pub(super) fn junk() -> RmQinfoErrorDetail {
        RmQinfoErrorDetail {
            code: 90,
            set: 90,
            expected: 90,
            found: 90,
            index: 90,
            expected_value: 90.0,
            found_value: 90.0,
            field: [90; 32],
            reason: [90; 128],
        }
    }

    // Serialize fields individually: padding bytes are not part of the detail contract.
    pub(super) fn detail_bits(d: &RmQinfoErrorDetail) -> Vec<u64> {
        let mut bits = vec![
            u64::from(u32::from_ne_bytes(d.code.to_ne_bytes())),
            u64::from(d.set),
            d.expected,
            d.found,
            d.index,
            d.expected_value.to_bits(),
            d.found_value.to_bits(),
        ];
        bits.extend(
            d.field
                .iter()
                .chain(&d.reason)
                .map(|v| u64::from(v.to_ne_bytes()[0])),
        );
        bits
    }
}

macro_rules! call {
    ($detail:ident, $f:ident, $($args:expr),*) => {{
        // SAFETY: pointers refer to live, aligned, disjoint buffers with their actual lengths.
        unsafe { c::$f($($args),*, &raw mut $detail) }
    }};
}

#[rustfmt::skip]
macro_rules! threads {
    ($module:ident, $t:ty, $text:expr, $fidelity:ident, $renyi:ident, $relative:ident,
     $pauli:ident, $kraus:ident, $haar:ident) => {
        mod $module {
            use super::*;
            struct Row {
                function: &'static str,
                variant: &'static str,
                case: &'static str,
                error: &'static str,
                ints: Vec<usize>,
                args: Vec<$t>,
            }
            fn rows() -> Vec<Row> {
                let mut lines = $text.lines().filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).unwrap();
                lines.filter_map(|line| {
                    let fields: Vec<_> = line.split('\t').collect();
                    let function = *fields.get(col("function")).unwrap();
                    if !matches!(function, "fidelity" | "renyi_entropy" | "relative_entropy" |
                        "pauli_expectation" | "kraus_from_choi" | "haar_state") { return None; }
                    let ints = *fields.get(col("ints")).unwrap();
                    let args = *fields.get(col("args")).unwrap();
                    Some(Row { function, variant: *fields.get(col("variant")).unwrap(), case: *fields.get(col("case")).unwrap(),
                        error: *fields.get(col("error")).unwrap(),
                        ints: if ints == "-" { vec![] } else { ints.split(';').map(|n| { let v: u64 = n.parse().unwrap(); usize::try_from(v).expect("dimension does not fit usize on this target") }).collect() },
                        args: if args == "-" { vec![] } else { args.split(';').map(|n| <$t as Float>::from_f64(n.parse::<f64>().unwrap())).collect() },
                    })
                }).collect()
            }
            fn run(r: &Row) -> (i32, Vec<u64>, Vec<u64>) {
                let d = r.ints.first().copied().unwrap_or(0);
                let split = match r.function {
                    "renyi_entropy" => 1,
                    "fidelity" | "relative_entropy" => 2*d*d,
                    _ => r.args.len(),
                }.min(r.args.len());
                let (a, b) = r.args.split_at(split);
                let cm = |a: &[$t]| a.chunks_exact(2).map(|z| Complex::new(*z.first().unwrap(), *z.get(1).unwrap())).collect::<Vec<_>>();
                let (a, b) = (cm(a), cm(b));
                let marker = <$t>::NAN;
                let z = Complex::new(marker, marker);
                let (out_len, work_len) = match r.function {
                    "fidelity" => (0, 4*d*d),
                    "renyi_entropy" => (0, d*d),
                    "relative_entropy" => (0, 3*d*d),
                    "kraus_from_choi" => (d*d*d*d, 2*d*d*d*d),
                    "haar_state" => (d, 0),
                    _ => (0, 0),
                };
                let mut out = vec![z; out_len];
                let mut work = vec![z; work_len];
                let mut result = marker;
                let mut count = usize::MAX;
                let paulis: Vec<_> = if r.variant == "-" { vec![] } else {
                    r.variant.chars().map(|p| match p {
                        'I' => c::RM_QINFO_PAULI_I, 'X' => c::RM_QINFO_PAULI_X,
                        'Y' => c::RM_QINFO_PAULI_Y, 'Z' => c::RM_QINFO_PAULI_Z,
                        _ => panic!("bad Pauli"),
                    }).collect()
                };
                let mut detail = common::junk();
                let code = match r.function {
                    "fidelity" => call!(detail, $fidelity, d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut result),
                    "renyi_entropy" => call!(detail, $renyi, d, *r.args.first().unwrap(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut result),
                    "relative_entropy" => call!(detail, $relative, d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut result),
                    "pauli_expectation" => call!(detail, $pauli, paulis.as_ptr(), paulis.len(), a.as_ptr(), a.len(), &raw mut result),
                    "kraus_from_choi" => call!(detail, $kraus, d, a.as_ptr(), a.len(), out.as_mut_ptr(), out.len(), work.as_mut_ptr(), work.len(), &raw mut count),
                    "haar_state" => call!(detail, $haar, d, r.args.as_ptr(), r.args.len(), out.as_mut_ptr(), out.len()),
                    _ => unreachable!(),
                };
                let mut bits = vec![u64::from(result.to_bits()), u64::try_from(count).unwrap()];
                bits.extend(out.iter().chain(&work).flat_map(|z| [u64::from(z.re.to_bits()), u64::from(z.im.to_bits())]));
                (code, bits, common::detail_bits(&detail))
            }
            #[test]
            fn four_threads_match_serial() {
                let rows = rows();
                assert_eq!(rows.len(), 129);
                assert_eq!(rows.iter().filter(|r| r.error != "-").count(), 24);
                for (name, count, errors) in [("fidelity",15,4), ("renyi_entropy",67,7),
                    ("relative_entropy",10,4), ("pauli_expectation",21,3), ("kraus_from_choi",9,3), ("haar_state",7,3)] {
                    assert_eq!(rows.iter().filter(|r| r.function == name).count(), count);
                    assert_eq!(rows.iter().filter(|r| r.function == name && r.error != "-").count(), errors);
                }
                for name in ["relative_entropy", "haar_state"] {
                    assert!(rows.iter().any(|r| r.function == name && r.error == "NoValue"));
                }
                let serial: Vec<_> = rows.iter().map(run).collect();
                std::thread::scope(|scope| {
                    for thread in 0..4 {
                        let (rows, serial) = (&rows, &serial);
                        scope.spawn(move || {
                            for round in 0..3 {
                                for offset in 0..rows.len() {
                                    let i = (offset + thread * rows.len() / 4) % rows.len();
                                    let r = &rows[i];
                                    assert_eq!(run(r), serial[i], "{} {} {} round={round} thread={thread}", r.function, r.variant, r.case);
                                }
                            }
                        });
                    }
                });
            }
        }
    };
}
threads!(
    f64s,
    f64,
    include_str!("../../tests/fixtures/values.tsv"),
    rm_qinfo_fidelity,
    rm_qinfo_renyi_entropy,
    rm_qinfo_relative_entropy,
    rm_qinfo_pauli_expectation,
    rm_qinfo_kraus_from_choi,
    rm_qinfo_haar_state
);
threads!(
    f32s,
    f32,
    include_str!("../../tests/fixtures/values_f32.tsv"),
    rm_qinfo_fidelity_f32,
    rm_qinfo_renyi_entropy_f32,
    rm_qinfo_relative_entropy_f32,
    rm_qinfo_pauli_expectation_f32,
    rm_qinfo_kraus_from_choi_f32,
    rm_qinfo_haar_state_f32
);
