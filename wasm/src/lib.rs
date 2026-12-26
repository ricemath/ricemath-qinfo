//! Numbered WebAssembly calls. One instance per thread; a Rust panic is a trap.

use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_qinfo::{Complex, Float};
use ricemath_qinfo_capi::{self as c, RmQinfoErrorDetail};

/// Function numbers in C header order, covering all C functions.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 54] = [
    c"hermitian_eigenvalues", c"hermitian_eigen", c"psd_sqrt",
    c"density_from_ket", c"purity", c"kron",
    c"partial_trace", c"partial_transpose", c"negativity",
    c"log_negativity", c"shannon_entropy", c"von_neumann_entropy",
    c"renyi_entropy", c"relative_entropy", c"fidelity",
    c"trace_distance", c"bures_distance", c"concurrence",
    c"entanglement_of_formation", c"bloch_vector", c"density_from_bloch",
    c"pauli_expectation", c"qubit_channel_kraus", c"apply_kraus",
    c"depolarize", c"choi_from_kraus", c"superoperator_from_kraus",
    c"ptm_from_kraus", c"kraus_from_choi", c"haar_state",
    c"haar_unitary", c"gell_mann_vector",
    c"density_from_gell_mann", c"pauli_channel_kraus", c"generalized_amplitude_damping_kraus",
    c"process_fidelity", c"average_gate_fidelity", c"partial_trace_multi", c"permute_subsystems",
    c"concurrence_pure", c"i_concurrence", c"conditional_entropy", c"mutual_information",
    c"hilbert_schmidt_distance", c"jensen_shannon_divergence", c"realign", c"ccnr_norm", c"superoperator_from_choi", c"choi_from_superoperator", c"trace_preserving_defect", c"unital_defect", c"stinespring_from_kraus", c"kraus_from_stinespring", c"complementary_channel",
];
/// Malformed numbered call.
pub const RM_QINFO_WASM_BAD_CALL: i32 = 100;

#[rustfmt::skip]
fn zero_detail() -> RmQinfoErrorDetail {
    RmQinfoErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
fn bad(detail: &mut RmQinfoErrorDetail, reason: &str) -> i32 {
    *detail = zero_detail();
    detail.code = RM_QINFO_WASM_BAD_CALL;
    for (o, b) in detail.reason.iter_mut().zip(reason.bytes()) {
        *o = c_char::from_ne_bytes([b]);
    }
    RM_QINFO_WASM_BAD_CALL
}
/// Run a numbered C export with caller-owned lists; errors clear the result list.
/// # Usage
/// Integer arguments follow C order; complex arguments are real/imaginary pairs.
/// # Examples
/// ```
/// use ricemath_qinfo_capi::RmQinfoErrorDetail;
/// let mut detail = RmQinfoErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
///     expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
/// let mut out = Vec::new();
/// assert_eq!(ricemath_qinfo_wasm::call::<f64>(10, &[], &[0.5, 0.5], &mut out, &mut detail), 0);
/// assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`FUNCTION_NAMES`], [`RM_QINFO_WASM_BAD_CALL`].
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, ints: &[i32], args: &[f64], out: &mut Vec<f64>, detail: &mut RmQinfoErrorDetail) -> i32 {
    out.clear();
    if (32..=53).contains(&function) { return extra::<T>(function, ints, args, out, detail); }
    if function > 53 { return bad(detail, "unknown function"); }
    let count = match function { 10 | 17..=20 => 0, 21 => ints.len(), 5 | 8 | 9 => 2, 6 | 7 => 3, _ => 1 };
    if ints.len() != count { return bad(detail, "wrong integer count"); }
    let dims = match function { 5..=9 => 2, 21 | 22 => 0, _ => count };
    if ints.iter().take(dims).any(|d| *d < 0) { return bad(detail, "negative dimension"); }
    if (function == 20 && args.len() < 3) || (matches!(function, 22 | 24) && args.is_empty()) { return bad(detail, "missing real argument"); }
    if T::MANTISSA_DIGITS == 24 { dispatch32(function, ints, args, out, detail) }
    else { dispatch64(function, ints, args, out, detail) }
}
fn cm<T: Float>(a: &[f64]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .filter_map(|z| z.first().zip(z.get(1)))
        .map(|(re, im)| Complex::new(T::from_f64(*re), T::from_f64(*im)))
        .collect()
}

// Later core functions have no C export; keep their numbering after the original table.
#[rustfmt::skip]
fn extra<T: Float>(f: u32, ints: &[i32], args: &[f64], out: &mut Vec<f64>, detail: &mut RmQinfoErrorDetail) -> i32 {
    use ricemath_qinfo::{bloch, channel, composite, concurrence, distance, entropy, ppt, represent};
    let count = match f { 33 | 34 | 39 => 0, 35 | 36 | 40..=42 | 45 | 46 | 52 | 53 => 2, 37 | 38 => ints.len(), _ => 1 };
    if ints.len() != count || ints.iter().any(|v| *v < 0) { return bad(detail, "invalid integer arguments"); }
    let i: Vec<usize> = ints.iter().map(|v| usize::try_from(*v).unwrap_or(0)).collect();
    let d = i.first().copied().unwrap_or(0); let db = i.get(1).copied().unwrap_or(0);
    if matches!(f, 37 | 38) && (d > 64 || i.len() < 1 + d) { return bad(detail, "invalid subsystem lists"); }
    let real: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
    let a = cm::<T>(args);
    let mut matrix = vec![Complex::<T>::zero(); 64 * 64];
    let mut work = vec![Complex::<T>::zero(); 3 * 64 * 64];
    let scalar = |n| real.get(n).copied().unwrap_or(T::NAN);
    let outcome = match f {
        32 => bloch::density_from_gell_mann(d, &real, &mut matrix).map(|()| (None, d * d, false)),
        33 => channel::pauli_channel_kraus(scalar(0), scalar(1), scalar(2), &mut matrix).map(|n| (None, 4 * n, true)),
        34 => channel::generalized_amplitude_damping_kraus(scalar(0), scalar(1), &mut matrix).map(|n| (None, 4 * n, true)),
        35 | 36 => {
            let split = (2 * db).min(args.len());
            let (k, target) = args.split_at(split);
            let (k, target) = (cm::<T>(k), cm::<T>(target));
            (if f == 35 { channel::process_fidelity(d, &k, &target) } else { channel::average_gate_fidelity(d, &k, &target) }).map(|v| (Some(v), 0, false))
        }
        37 | 38 => {
            let (dims, sel) = i.get(1..).unwrap_or_default().split_at(d);
            if f == 37 {
                let keep: Vec<bool> = sel.iter().map(|v| *v == 1).collect();
                composite::partial_trace_multi(dims, &keep, &a, &mut matrix).map(|n| (None, n * n, false))
            } else { composite::permute_subsystems(dims, sel, &a, &mut matrix).map(|()| (None, a.len(), false)) }
        }
        39 => concurrence::concurrence_pure(&a).map(|v| (Some(v), 0, false)),
        40 => concurrence::i_concurrence(d, db, &a).map(|v| (Some(v), 0, false)),
        41 => entropy::conditional_entropy(d, db, &a, &mut work).map(|v| (Some(v), 0, false)),
        42 => entropy::mutual_information(d, db, &a, &mut work).map(|v| (Some(v), 0, false)),
        43 | 44 => {
            let (r, s) = args.split_at(d.saturating_mul(d).saturating_mul(2).min(args.len()));
            let (r, s) = (cm::<T>(r), cm::<T>(s));
            (if f == 43 { distance::hilbert_schmidt_distance(d, &r, &s) }
            else { distance::jensen_shannon_divergence(d, &r, &s, &mut work) }).map(|v| (Some(v), 0, false))
        }
        45 => ppt::realign(d, db, &a, &mut matrix).map(|()| (None, a.len(), false)),
        46 => ppt::ccnr_norm(d, db, &a, &mut work).map(|v| (Some(v), 0, false)),
        47 => represent::superoperator_from_choi(d, &a, &mut matrix).map(|()| (None, a.len(), false)),
        48 => represent::choi_from_superoperator(d, &a, &mut matrix).map(|()| (None, a.len(), false)),
        49 => represent::trace_preserving_defect(d, &a).map(|v| (Some(v), 0, false)),
        50 => represent::unital_defect(d, &a).map(|v| (Some(v), 0, false)),
        51 => represent::stinespring_from_kraus(d, &a, &mut matrix).map(|_| (None, a.len(), false)),
        52 => represent::kraus_from_stinespring(d, db, &a, &mut matrix).map(|()| (None, a.len(), false)),
        _ => {
            let (k, r) = args.split_at(db.saturating_mul(2).min(args.len()));
            represent::complementary_channel(d, &cm::<T>(k), &cm::<T>(r), &mut matrix, &mut work).map(|n| (None, n*n, false))
        }
    };
    *detail = zero_detail();
    match outcome {
        Ok((value, len, count)) => {
            if let Some(v) = value { out.push(v.to_f64()); }
            if count { out.push(4.0); }
            out.extend(matrix.iter().take(len).flat_map(|z| [z.re.to_f64(), z.im.to_f64()]));
            0
        }
        Err(error) => {
            let (code, field, reason) = match error {
                ricemath_qinfo::Error::InvalidInput { name, reason } => (1, name, reason),
                ricemath_qinfo::Error::NoValue { reason } => (2, "", reason),
                _ => (5, "", "unknown error"),
            };
            detail.code = code;
            for (o, b) in detail.field.iter_mut().zip(field.bytes()) { *o = c_char::from_ne_bytes([b]); }
            for (o, b) in detail.reason.iter_mut().zip(reason.bytes()) { *o = c_char::from_ne_bytes([b]); }
            code
        }
    }
}

// Each instantiation calls the corresponding concrete C exports, with identical layouts.
#[rustfmt::skip]
macro_rules! dispatch {
    ($name:ident, $t:ty, $ev:ident, $ee:ident, $sq:ident, $dk:ident, $pu:ident, $kr:ident, $tr:ident, $pt:ident, $ne:ident, $ln:ident, $sh:ident, $vn:ident, $re:ident, $rl:ident, $fi:ident, $td:ident, $bu:ident, $co:ident, $ef:ident, $bv:ident, $df:ident, $pe:ident, $qc:ident, $ak:ident, $de:ident, $ch:ident, $su:ident, $pm:ident, $kc:ident, $hs:ident, $hu:ident, $gm:ident) => {
        fn $name(f: u32, ints: &[i32], args: &[f64], out: &mut Vec<f64>, detail: &mut RmQinfoErrorDetail) -> i32 {
            let d = usize::try_from(ints.first().copied().unwrap_or(0)).unwrap_or(0);
            let db = usize::try_from(ints.get(1).copied().unwrap_or(0)).unwrap_or(0);
            let sub = ints.get(2).copied().unwrap_or(0);
            let dimension = if f == 27 { u32::try_from(d).ok().and_then(|shift| 1_usize.checked_shl(shift)).unwrap_or(usize::MAX) } else { d };
            let valid = matches!(f, 10 | 17..=22) || (dimension <= c::RM_QINFO_MAX_DIM && (!matches!(f, 5..=9) || db <= c::RM_QINFO_MAX_DIM));
            let n = if valid && !matches!(f, 10 | 17..=22) { dimension * dimension } else { 0 };
            let total = if valid { n * db * db } else { 0 };
            let input_size = d.saturating_mul(d).saturating_mul(2);
            let split = match f { 5 | 13..=16 => input_size, 12 | 24 => 1, 23 => args.len().saturating_sub(input_size), _ => args.len() };
            let (left, right) = args.split_at(split.min(args.len()));
            let a = cm::<$t>(if matches!(f, 12 | 24) { right } else { left }); let b = cm::<$t>(right);
            let real: Vec<$t> = args.iter().map(|v| <$t>::from_f64(*v)).collect();
            let output_len = if !valid { 0 } else { match f {
                1..=3 | 23 | 24 | 30 => n, 5 | 7 => total, 6 => if sub == 0 { n } else { db * db },
                20 => 4, 22 => 16, 25 | 26 | 28 => n * n, 29 => d, _ => 0 } };
            let work_len = match f { 0 | 1 | 11 | 12 | 23 => n, 2 | 15 => 2 * n, 8 | 9 => 2 * total, 13 | 27 => 3 * n, 14 | 16 => 4 * n, 17 | 18 => 64, 28 => 2 * n * n, _ => 0 };
            let mut matrix = vec![Complex::<$t>::zero(); output_len];
            let mut work = vec![Complex::<$t>::zero(); work_len];
            let mut values = vec![<$t>::ZERO; if valid { match f { 0 | 1 => d, 19 => 3, 27 => n * n, 31 => n.saturating_sub(1), _ => 0 } } else { 0 }];
            let mut value = <$t>::ZERO; let mut count = 0_usize;
            // SAFETY: vectors own aligned valid buffers of the stated lengths, and every mutable
            // buffer and detail is disjoint. Inputs remain alive throughout the C call.
            let code = unsafe { match f {
                0 => c::$ev(d, a.as_ptr(), a.len(), values.as_mut_ptr(), values.len(), work.as_mut_ptr(), work.len(), detail),
                1 => c::$ee(d, a.as_ptr(), a.len(), values.as_mut_ptr(), values.len(), matrix.as_mut_ptr(), matrix.len(), work.as_mut_ptr(), work.len(), detail),
                2 => c::$sq(d, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), work.as_mut_ptr(), work.len(), detail),
                3 => c::$dk(d, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                4 => c::$pu(d, a.as_ptr(), a.len(), &raw mut value, detail),
                5 => c::$kr(d, a.as_ptr(), a.len(), db, b.as_ptr(), b.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                6 => c::$tr(d, db, sub, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                7 => c::$pt(d, db, sub, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                8 => c::$ne(d, db, a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                9 => c::$ln(d, db, a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                10 => c::$sh(real.as_ptr(), real.len(), &raw mut value, detail),
                11 => c::$vn(d, a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                12 => c::$re(d, real.first().copied().unwrap_or(0.0), a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                13 => c::$rl(d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                14 => c::$fi(d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                15 => c::$td(d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                16 => c::$bu(d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                17 => c::$co(a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                18 => c::$ef(a.as_ptr(), a.len(), work.as_mut_ptr(), work.len(), &raw mut value, detail),
                19 => c::$bv(a.as_ptr(), a.len(), values.as_mut_ptr(), detail),
                20 => c::$df(real.as_ptr(), matrix.as_mut_ptr(), matrix.len(), detail),
                21 => c::$pe(ints.as_ptr(), ints.len(), a.as_ptr(), a.len(), &raw mut value, detail),
                22 => c::$qc(ints.first().copied().unwrap_or(0), real.first().copied().unwrap_or(0.0), matrix.as_mut_ptr(), matrix.len(), &raw mut count, detail),
                23 => c::$ak(d, a.as_ptr(), a.len(), b.as_ptr(), b.len(), matrix.as_mut_ptr(), matrix.len(), work.as_mut_ptr(), work.len(), detail),
                24 => c::$de(d, real.first().copied().unwrap_or(0.0), a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                25 => c::$ch(d, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                26 => c::$su(d, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                27 => c::$pm(d, a.as_ptr(), a.len(), values.as_mut_ptr(), values.len(), work.as_mut_ptr(), work.len(), detail),
                28 => c::$kc(d, a.as_ptr(), a.len(), matrix.as_mut_ptr(), matrix.len(), work.as_mut_ptr(), work.len(), &raw mut count, detail),
                29 => c::$hs(d, real.as_ptr(), real.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                30 => c::$hu(d, real.as_ptr(), real.len(), matrix.as_mut_ptr(), matrix.len(), detail),
                31 => c::$gm(d, a.as_ptr(), a.len(), values.as_mut_ptr(), values.len(), detail),
                _ => return bad(detail, "unknown function"),
            } };
            if code == 0 {
                out.extend(values.iter().map(|x| x.to_f64()));
                if matches!(f, 22 | 28) {
                    out.push(f64::from(u32::try_from(count).unwrap_or(0)));
                    matrix.truncate(count * if f == 22 { 4 } else { n });
                }
                out.extend(matrix.iter().flat_map(|z| [z.re.to_f64(), z.im.to_f64()]));
                if matches!(f, 4 | 8..=18 | 21) { out.push(value.to_f64()); }
            }
            code
        }
    };
}
#[rustfmt::skip]
dispatch!(dispatch64, f64, rm_qinfo_hermitian_eigenvalues, rm_qinfo_hermitian_eigen, rm_qinfo_psd_sqrt, rm_qinfo_density_from_ket, rm_qinfo_purity, rm_qinfo_kron, rm_qinfo_partial_trace, rm_qinfo_partial_transpose, rm_qinfo_negativity, rm_qinfo_log_negativity, rm_qinfo_shannon_entropy, rm_qinfo_von_neumann_entropy, rm_qinfo_renyi_entropy, rm_qinfo_relative_entropy, rm_qinfo_fidelity, rm_qinfo_trace_distance, rm_qinfo_bures_distance, rm_qinfo_concurrence, rm_qinfo_entanglement_of_formation, rm_qinfo_bloch_vector, rm_qinfo_density_from_bloch, rm_qinfo_pauli_expectation, rm_qinfo_qubit_channel_kraus, rm_qinfo_apply_kraus, rm_qinfo_depolarize, rm_qinfo_choi_from_kraus, rm_qinfo_superoperator_from_kraus, rm_qinfo_ptm_from_kraus, rm_qinfo_kraus_from_choi, rm_qinfo_haar_state, rm_qinfo_haar_unitary, rm_qinfo_gell_mann_vector);
#[rustfmt::skip]
dispatch!(dispatch32, f32, rm_qinfo_hermitian_eigenvalues_f32, rm_qinfo_hermitian_eigen_f32, rm_qinfo_psd_sqrt_f32, rm_qinfo_density_from_ket_f32, rm_qinfo_purity_f32, rm_qinfo_kron_f32, rm_qinfo_partial_trace_f32, rm_qinfo_partial_transpose_f32, rm_qinfo_negativity_f32, rm_qinfo_log_negativity_f32, rm_qinfo_shannon_entropy_f32, rm_qinfo_von_neumann_entropy_f32, rm_qinfo_renyi_entropy_f32, rm_qinfo_relative_entropy_f32, rm_qinfo_fidelity_f32, rm_qinfo_trace_distance_f32, rm_qinfo_bures_distance_f32, rm_qinfo_concurrence_f32, rm_qinfo_entanglement_of_formation_f32, rm_qinfo_bloch_vector_f32, rm_qinfo_density_from_bloch_f32, rm_qinfo_pauli_expectation_f32, rm_qinfo_qubit_channel_kraus_f32, rm_qinfo_apply_kraus_f32, rm_qinfo_depolarize_f32, rm_qinfo_choi_from_kraus_f32, rm_qinfo_superoperator_from_kraus_f32, rm_qinfo_ptm_from_kraus_f32, rm_qinfo_kraus_from_choi_f32, rm_qinfo_haar_state_f32, rm_qinfo_haar_unitary_f32, rm_qinfo_gell_mann_vector_f32);

struct State {
    ints: Vec<i32>,
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmQinfoErrorDetail,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { ints: Vec::new(), args: Vec::new(), out: Vec::new(), detail: zero_detail() }); }
fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_QINFO_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        c::rm_qinfo_error_kind_name(code)
    }
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            ints,
            args,
            out,
            detail,
        } = &mut *s;
        call::<T>(function, ints, args, out, detail)
    })
}
// Addresses remain valid until a later operation resizes their list; memory growth needs a new JS view.
#[rustfmt::skip]
macro_rules! exports {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr;)*) => {$(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )*};
}
#[rustfmt::skip]
exports! {
    rm_qinfo_wasm_ints(count: u32) -> u32, "Reset the integer list to count zeros; return its address.",
        STATE.with(|s| { let mut s = s.borrow_mut(); s.ints = vec![0; usize::try_from(count).unwrap_or(0)]; addr(s.ints.as_ptr()) });
    rm_qinfo_wasm_args(count: u32) -> u32, "Reset the f64 argument list to count zeros; return its address.",
        STATE.with(|s| { let mut s = s.borrow_mut(); s.args = vec![0.0; usize::try_from(count).unwrap_or(0)]; addr(s.args.as_ptr()) });
    rm_qinfo_wasm_call(function: u32) -> i32, "Call a function in f64 precision.", run::<f64>(function);
    rm_qinfo_wasm_call_f32(function: u32) -> i32, "Call a function in f32 precision, returning f64 values.", run::<f32>(function);
    rm_qinfo_wasm_result_ptr() -> u32, "Address of the last result list.", STATE.with(|s| addr(s.borrow().out.as_ptr()));
    rm_qinfo_wasm_result_len() -> u32, "Length of the last result list in f64 values.", STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    rm_qinfo_wasm_detail_ptr() -> u32, "Address of the last call's 208-byte C error detail.", STATE.with(|s| addr(core::ptr::from_ref(&s.borrow().detail)));
    rm_qinfo_wasm_function_count() -> u32, "Count of bound functions.", u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0);
    rm_qinfo_wasm_function_name(function: u32) -> u32, "Address of a static NUL-terminated function name, or zero.",
        usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |s| addr(s.as_ptr()));
    rm_qinfo_wasm_kind_name(code: i32) -> u32, "Address of the static NUL-terminated error kind name.", addr(kind_name(code));
    rm_qinfo_wasm_version() -> u32, "Address of the static NUL-terminated core version.", addr(c::rm_qinfo_version());
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_qinfo::{self as q, Complex, Float, Subsystem};
    fn flat<T: Float>(a: &[Complex<T>]) -> Vec<f64> { a.iter().flat_map(|z| [z.re.to_f64(), z.im.to_f64()]).collect() }
    fn bits(a: &[f64]) -> Vec<u64> { a.iter().map(|x| x.to_bits()).collect() }
    fn text(a: &[c_char]) -> String { a.iter().take_while(|x| **x != 0).map(|x| char::from(x.to_ne_bytes()[0])).collect() }
    fn valid<T: Float>() {
        let ket = [Complex::real(T::HALF.sqrt()), Complex::zero(), Complex::zero(), Complex::real(T::HALF.sqrt())];
        let mut rho = vec![Complex::zero(); 16]; q::density_from_ket(4, &ket, &mut rho).unwrap();
        let a = flat(&rho); let mut out = Vec::new(); let mut detail = zero_detail();
        for f in 0..14 {
            let (ints, args, count) = match f {
                0 => (vec![4], a.clone(), 4), 1 => (vec![4], a.clone(), 36),
                2 => (vec![4], a.clone(), 32), 3 => (vec![4], flat(&ket), 32),
                5 => (vec![4, 4], [a.clone(), a.clone()].concat(), 512),
                6 => (vec![2, 2, 0], a.clone(), 8), 7 => (vec![2, 2, 1], a.clone(), 32),
                8 | 9 => (vec![2, 2], a.clone(), 1), 10 => (vec![], vec![0.5, 0.5], 1),
                12 => (vec![4], [vec![2.0], a.clone()].concat(), 1),
                13 => (vec![4], [a.clone(), a.clone()].concat(), 1), _ => (vec![4], a.clone(), 1),
            };
            detail.code = 77; out.push(99.0);
            assert_eq!(call::<T>(f, &ints, &args, &mut out, &mut detail), 0, "function {f}");
            assert_eq!(out.len(), count); assert_eq!(detail, zero_detail());
            let mut matrix = vec![Complex::zero(); count / 2]; let mut work = vec![Complex::zero(); 16];
            let expected = match f {
                1 => { let mut values = vec![T::ZERO; 4]; matrix.resize(16, Complex::zero()); q::hermitian_eigen(4, &rho, &mut values, &mut matrix, &mut work).unwrap(); values.iter().map(|x| x.to_f64()).chain(flat(&matrix)).collect() },
                4 => vec![q::purity(4, &rho).unwrap().to_f64()],
                5 => { q::kron(4, &rho, 4, &rho, &mut matrix).unwrap(); flat(&matrix) },
                6 => { q::partial_trace(2, 2, Subsystem::A, &rho, &mut matrix).unwrap(); flat(&matrix) },
                11 => vec![q::von_neumann_entropy(4, &rho, &mut work).unwrap().to_f64()],
                _ => out.clone(),
            };
            assert_eq!(bits(&out), bits(&expected), "function {f}");
        }
    }
    // Given valid inputs, every new call returns the C layout and the core result bits.
    fn remaining<T: Float>() {
        let mut rho = vec![Complex::zero(); 4];
        q::density_from_bloch([T::from_f64(0.2), T::from_f64(-0.3), T::from_f64(0.4)], &mut rho).unwrap();
        let mut werner = vec![Complex::zero(); 16];
        for (i, z) in werner.iter_mut().enumerate() {
            *z = Complex::real(T::from_f64(if matches!(i, 0 | 15) { 0.7 * 0.5 + 0.075 } else if matches!(i, 3 | 12) { 0.7 * 0.5 } else if matches!(i, 5 | 10) { 0.075 } else { 0.0 }));
        }
        let mut kraus = vec![Complex::zero(); 16];
        q::qubit_channel_kraus(q::QubitChannel::Depolarizing, T::from_f64(0.3), &mut kraus).unwrap();
        let mut choi = vec![Complex::zero(); 16]; q::choi_from_kraus(2, &kraus, &mut choi).unwrap();
        let normals = vec![1.0, 2.0, -3.0, 4.0, 5.0, -6.0, 7.0, 8.0];
        let nr: Vec<_> = normals.iter().copied().map(T::from_f64).collect();
        let mut out = Vec::new(); let mut detail = zero_detail();
        for f in 14..31 {
            let (ints, args, len) = match f {
                14..=16 => (vec![2], [flat(&rho), flat(&rho)].concat(), 1),
                17 | 18 => (vec![], flat(&werner), 1), 19 => (vec![], flat(&rho), 3),
                20 => (vec![], vec![0.2, -0.3, 0.4, 99.0], 8), 21 => (vec![2], flat(&rho), 1),
                22 => (vec![3], vec![0.3], 33),
                23 => (vec![2], [flat(&kraus), flat(&rho)].concat(), 8),
                24 => (vec![2], [vec![0.3], flat(&rho)].concat(), 8),
                25 | 26 => (vec![2], flat(&kraus), 32), 27 => (vec![1], flat(&kraus), 16),
                28 => (vec![2], flat(&choi), 33), 29 => (vec![2], normals[..4].to_vec(), 4),
                _ => (vec![2], normals.clone(), 8),
            };
            out.push(99.0); detail.code = 77;
            assert_eq!(call::<T>(f, &ints, &args, &mut out, &mut detail), 0, "function {f}");
            assert_eq!(out.len(), len, "function {f}"); assert_eq!(detail, zero_detail());
            let mut work = vec![Complex::zero(); 64]; let mut matrix = vec![Complex::zero(); 16];
            let expected = match f {
                14 => vec![q::fidelity(2, &rho, &rho, &mut work[..16]).unwrap().to_f64()],
                15 => vec![q::trace_distance(2, &rho, &rho, &mut work[..8]).unwrap().to_f64()],
                16 => vec![q::bures_distance(2, &rho, &rho, &mut work[..16]).unwrap().to_f64()],
                17 => { let x = q::concurrence(&werner, &mut work).unwrap().to_f64(); assert!((x - 0.55).abs() < 1e-5); vec![x] },
                18 => vec![q::entanglement_of_formation(&werner, &mut work).unwrap().to_f64()],
                19 => q::bloch_vector(&rho).unwrap().map(T::to_f64).to_vec(),
                20 => { q::density_from_bloch([T::from_f64(0.2), T::from_f64(-0.3), T::from_f64(0.4)], &mut matrix[..4]).unwrap(); flat(&matrix[..4]) },
                21 => vec![q::pauli_expectation(&[q::Pauli::Y], &rho).unwrap().to_f64()],
                22 => [vec![4.0], flat(&kraus)].concat(),
                23 => { q::apply_kraus(2, &kraus, &rho, &mut matrix[..4], &mut work[..4]).unwrap(); flat(&matrix[..4]) },
                24 => { q::depolarize(2, T::from_f64(0.3), &rho, &mut matrix[..4]).unwrap(); flat(&matrix[..4]) },
                25 => flat(&choi),
                26 => { q::superoperator_from_kraus(2, &kraus, &mut matrix).unwrap(); flat(&matrix) },
                27 => { let mut r = vec![T::ZERO; 16]; q::ptm_from_kraus(1, &kraus, &mut r, &mut work[..12]).unwrap(); r.iter().map(|x| x.to_f64()).collect() },
                28 => { let count = q::kraus_from_choi(2, &choi, &mut matrix, &mut work[..32]).unwrap(); assert_eq!(count, 4); [vec![4.0], flat(&matrix[..count * 4])].concat() },
                29 => { q::haar_state(2, &nr[..4], &mut matrix[..2]).unwrap(); flat(&matrix[..2]) },
                _ => { q::haar_unitary(2, &nr, &mut matrix[..4]).unwrap(); flat(&matrix[..4]) },
            };
            assert_eq!(bits(&out), bits(&expected), "function {f}");
        }
    }
    #[test] fn remaining_f64() { remaining::<f64>(); }
    #[test] fn remaining_f32() { remaining::<f32>(); }
    fn remaining_errors<T: Float>() {
        let mut out = vec![42.0]; let mut d = zero_detail();
        for code in [9, -1] {
            assert_eq!(call::<T>(22, &[code], &[0.3], &mut out, &mut d), 257);
            assert_eq!(text(&d.field), "channel"); assert_eq!(out.len(), 0);
        }
        for (f, ints, args) in [(22, vec![3], vec![]), (24, vec![2], vec![]), (20, vec![], vec![0.0, 0.0])] {
            out.push(42.0); assert_eq!(call::<T>(f, &ints, &args, &mut out, &mut d), 100); assert_eq!(out.len(), 0);
        }
        for f in [14, 15, 16, 23, 24, 25, 26, 27, 28, 29, 30] {
            for dim in [65, i32::MAX] {
                assert_eq!(call::<T>(f, &[dim], &[0.3], &mut out, &mut d), 257, "function {f}"); assert_eq!(out.len(), 0);
            }
        }
        for codes in [vec![], vec![-1], vec![0; 7]] {
            assert_eq!(call::<T>(21, &codes, &[], &mut out, &mut d), 257); assert_eq!(out.len(), 0);
        }
    }
    // Given fewer operators, counted results omit unused output capacity in both precisions.
    fn counted<T: Float>() {
        let mut out = Vec::new(); let mut d = zero_detail();
        let mut k = vec![Complex::zero(); 16];
        let count = q::qubit_channel_kraus(q::QubitChannel::BitFlip, T::from_f64(0.3), &mut k).unwrap();
        assert_eq!(count, 2);
        assert_eq!(call::<T>(22, &[0], &[0.3], &mut out, &mut d), 0);
        assert_eq!(bits(&out), bits(&[vec![2.0], flat(&k[..8])].concat()));
        let identity = [Complex::one(), Complex::zero(), Complex::zero(), Complex::one()];
        let mut choi = vec![Complex::zero(); 16]; q::choi_from_kraus(2, &identity, &mut choi).unwrap();
        let mut work = vec![Complex::zero(); 32];
        assert_eq!(q::kraus_from_choi(2, &choi, &mut k, &mut work).unwrap(), 1);
        assert_eq!(call::<T>(28, &[2], &flat(&choi), &mut out, &mut d), 0);
        assert_eq!(bits(&out), bits(&[vec![1.0], flat(&k[..4])].concat()));
        assert_eq!(call::<T>(27, &[7], &[], &mut out, &mut d), 257);
        assert_eq!(out.len(), 0);
        for (f, args) in [(14, vec![1.0]), (23, vec![1.0]), (24, vec![0.3, 1.0])] {
            assert_ne!(call::<T>(f, &[2], &args, &mut out, &mut d), 0); assert_eq!(out.len(), 0);
        }
    }
    #[test] fn counted_f64() { counted::<f64>(); }
    #[test] fn counted_f32() { counted::<f32>(); }
    #[test] fn remaining_errors_f64() { remaining_errors::<f64>(); }
    #[test] fn remaining_errors_f32() { remaining_errors::<f32>(); }
    #[test] fn valid_f64() { valid::<f64>(); }
    #[test] fn valid_f32() { valid::<f32>(); }
    #[test] fn errors() {
        let mut out = vec![42.0]; let mut d = zero_detail();
        assert_eq!(call::<f64>(4, &[0], &[], &mut out, &mut d), 257);
        let mut direct = zero_detail(); let mut value = 0.0;
        // SAFETY: all pointers refer to live disjoint values; the empty input has length zero.
        unsafe { c::rm_qinfo_purity(0, [].as_ptr(), 0, &raw mut value, &raw mut direct); }
        assert_eq!(d, direct); assert_eq!(text(&d.field), "d"); assert_eq!(out.len(), 0);
        for (f, ints, reason) in [(54, vec![], "unknown function"), (4, vec![2, 2], "wrong integer count"), (4, vec![-1], "negative dimension")] {
            out.push(1.0); assert_eq!(call::<f64>(f, &ints, &[], &mut out, &mut d), 100);
            assert_eq!(out.len(), 0); assert_eq!(text(&d.reason), reason);
            let mut expected = zero_detail(); expected.code = 100;
            for (o, b) in expected.reason.iter_mut().zip(reason.bytes()) { *o = c_char::from_ne_bytes([b]); }
            assert_eq!(d, expected);
        }
        assert_eq!(call::<f32>(14, &[1], &[1.0, 0.0, 1.0, 0.0], &mut out, &mut d), 0);
        assert_eq!(call::<f64>(4, &[65], &[], &mut out, &mut d), 257);
        assert_eq!(call::<f64>(6, &[i32::MAX, i32::MAX, 0], &[], &mut out, &mut d), 257);
    }
    #[test] fn argument_edges() {
        let mut out = Vec::new(); let mut detail = zero_detail();
        let rho = [1.0, 0.0, 17.0]; // The unmatched last float is discarded.
        assert_eq!(call::<f64>(4, &[1], &rho, &mut out, &mut detail), 0);
        assert_eq!(bits(&out), bits(&[1.0]));
        assert_eq!(call::<f32>(4, &[1], &rho, &mut out, &mut detail), 0);
        assert_eq!(bits(&out), bits(&[1.0]));
        for (f, ints, args) in [(5, vec![1, 65], vec![1.0, 0.0]), (12, vec![1], vec![]), (13, vec![1], vec![1.0])] {
            assert_ne!(call::<f64>(f, &ints, &args, &mut out, &mut detail), 0); assert_eq!(out.len(), 0);
        }
    }
    #[test] fn names_and_metadata() {
        let header = include_str!("../../capi/include/ricemath_qinfo.h");
        let names: Vec<_> = header.lines().filter_map(|l| l.strip_prefix("int32_t rm_qinfo_")).filter_map(|l| l.split_once('(').map(|p| p.0)).filter(|s| !s.ends_with("_f32") && !s.starts_with("error_")).collect();
        // C-only exports may extend the header after the numbered functions.
        assert!(names.len() >= 32);
        assert_eq!(FUNCTION_NAMES.iter().take(32).map(|s| s.to_str().unwrap()).collect::<Vec<_>>(), names[..32]);
        // SAFETY: kind_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }.to_str().unwrap(), "bad_call");
        // SAFETY: the C library returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(c::rm_qinfo_version()) }.to_str().unwrap(), q::VERSION);
        assert_eq!(rm_qinfo_wasm_function_count(), 54); assert_eq!(rm_qinfo_wasm_function_name(54), 0);
    }
}
