//! Stateless C interface to `ricemath-qinfo`: each function takes caller memory (pointer and length,
//! passed to the core without a copy) and returns an `i32` code, 0 on success, else
//! `kind + 256 * (k + 1)` (see [`error_code`]). No error record, thread-local or allocation.
//! Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

#[rustfmt::skip]
mod number_forms;
pub use number_forms::{
    RmRatio, rm_qinfo_depolarize_i64, rm_qinfo_depolarize_ratio,
    rm_qinfo_generalized_amplitude_damping_kraus_i64,
    rm_qinfo_generalized_amplitude_damping_kraus_ratio, rm_qinfo_pauli_channel_kraus_i64,
    rm_qinfo_pauli_channel_kraus_ratio, rm_qinfo_qubit_channel_kraus_i64,
    rm_qinfo_qubit_channel_kraus_ratio, rm_qinfo_renyi_entropy_i64, rm_qinfo_renyi_entropy_ratio,
};

use core::ffi::c_char;

use ricemath_qinfo::{Complex, Error, Pauli, QubitChannel, Subsystem};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a
// firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

macro_rules! codes {
    ($($doc:literal $n:ident = $v:literal;)*) => { $(#[doc = $doc] pub const $n: i32 = $v;)* };
}
codes! {
    "Status kind: success." RM_QINFO_OK = 0;
    "Status kind: an input is not valid (`Error::InvalidInput`)." RM_QINFO_INVALID_INPUT = 1;
    "Status kind: the value does not exist (`Error::NoValue`)." RM_QINFO_NO_VALUE = 2;
    "Status kind: a pointer argument is null." RM_QINFO_NULL_POINTER = 3;
    "Status kind: the core panicked." RM_QINFO_PANIC = 4;
    "Status kind: an error of a kind this library does not know (`Error` is `#[non_exhaustive]`)." RM_QINFO_UNKNOWN_ERROR = 5;
    "Subsystem code: the first factor." RM_QINFO_SUBSYSTEM_A = 0;
    "Subsystem code: the second factor." RM_QINFO_SUBSYSTEM_B = 1;
    "Pauli code: identity." RM_QINFO_PAULI_I = 0;
    "Pauli code: X." RM_QINFO_PAULI_X = 1;
    "Pauli code: Y." RM_QINFO_PAULI_Y = 2;
    "Pauli code: Z." RM_QINFO_PAULI_Z = 3;
    "Channel code: bit flip." RM_QINFO_CHANNEL_BIT_FLIP = 0;
    "Channel code: phase flip." RM_QINFO_CHANNEL_PHASE_FLIP = 1;
    "Channel code: bit-phase flip." RM_QINFO_CHANNEL_BIT_PHASE_FLIP = 2;
    "Channel code: depolarizing." RM_QINFO_CHANNEL_DEPOLARIZING = 3;
    "Channel code: amplitude damping." RM_QINFO_CHANNEL_AMPLITUDE_DAMPING = 4;
    "Channel code: phase damping." RM_QINFO_CHANNEL_PHASE_DAMPING = 5;
}
/// The largest dimension of the core.
pub const RM_QINFO_MAX_DIM: usize = ricemath_qinfo::MAX_DIM;

/// The entry of `table` at a code, or `None` for an unknown code.
fn at<E: Copy>(table: &[E], code: i32) -> Option<E> {
    usize::try_from(code)
        .ok()
        .and_then(|i| table.get(i).copied())
}

/// The subsystem of a code, or `None` for an unknown code.
#[must_use]
pub fn subsystem_of(code: i32) -> Option<Subsystem> {
    at(&[Subsystem::A, Subsystem::B], code)
}
/// The Pauli operator of a code, or `None` for an unknown code.
#[must_use]
pub fn pauli_of(code: i32) -> Option<Pauli> {
    at(&[Pauli::I, Pauli::X, Pauli::Y, Pauli::Z], code)
}
/// The qubit channel of a code, or `None` for an unknown code.
#[must_use]
#[rustfmt::skip]
pub fn channel_of(code: i32) -> Option<QubitChannel> {
    use QubitChannel::{AmplitudeDamping as Ad, BitFlip, BitPhaseFlip as Bp, Depolarizing, PhaseDamping as Pd, PhaseFlip};
    at(&[BitFlip, PhaseFlip, Bp, Depolarizing, Ad, Pd], code)
}

/// `kind`, plus `256 * (k + 1)` when `name` is at position `k` of `inputs`.
fn code_at(kind: i32, inputs: &[&str], name: Option<&str>) -> i32 {
    name.and_then(|n| inputs.iter().position(|x| *x == n))
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|p| p.checked_mul(256))
        .map_or(kind, |offset| kind + offset)
}

/// The status code of an error: `kind + 256 * (k + 1)`, `k` the position of its input name in
/// `inputs` (the C argument names), or `kind` alone when there is no such name.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => code_at(RM_QINFO_INVALID_INPUT, inputs, Some(name)),
        Error::NoValue { .. } => RM_QINFO_NO_VALUE,
        _ => RM_QINFO_UNKNOWN_ERROR,
    }
}
/// One buffer for `precheck`: name, address, entry count, entry size in bytes, mutability.
type Buf = (&'static str, usize, usize, usize, bool);

/// Bits of `RmQinfoErrorDetail::set`: the number is valid only if its bit is set.
macro_rules! bits {
    ($($doc:literal $n:ident = $v:literal;)*) => { $(#[doc = $doc] pub const $n: u32 = $v;)* };
}
bits! {
    "`set` bit: `expected` is valid." RM_QINFO_DETAIL_EXPECTED = 1;
    "`set` bit: `found` is valid." RM_QINFO_DETAIL_FOUND = 2;
    "`set` bit: `index` is valid." RM_QINFO_DETAIL_INDEX = 4;
    "`set` bit: `expected_value` is valid." RM_QINFO_DETAIL_EXPECTED_VALUE = 8;
    "`set` bit: `found_value` is valid." RM_QINFO_DETAIL_FOUND_VALUE = 16;
}

/// The caller-owned error detail of a failed call. The library stores nothing between calls.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmQinfoErrorDetail {
    /// The status code, the same as the return value; 0 on success.
    pub code: i32,
    /// Bits `RM_QINFO_DETAIL_*`: which of the numbers below are valid.
    pub set: u32,
    /// The expected count; valid only with `RM_QINFO_DETAIL_EXPECTED`.
    pub expected: u64,
    /// The found count; valid only with `RM_QINFO_DETAIL_FOUND`.
    pub found: u64,
    /// The index of the entry; valid only with `RM_QINFO_DETAIL_INDEX`.
    pub index: u64,
    /// The expected value; valid only with `RM_QINFO_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// The found value; valid only with `RM_QINFO_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// The core name of the input, UTF-8, NUL-terminated, empty if none.
    pub field: [c_char; 32],
    /// The reason, UTF-8, NUL-terminated, empty on success.
    pub reason: [c_char; 128],
}

/// A small error record: the code, the core name and the reason (static text).
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// The fault of a core error: its code (see [`error_code`]), its input name and its reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// The text as UTF-8, cut at a character boundary to at most `N - 1` bytes; 0 after it.
fn copy_text<const N: usize>(s: &str) -> [c_char; N] {
    let mut n = s.len().min(N.saturating_sub(1));
    while !s.is_char_boundary(n) {
        n = n.saturating_sub(1);
    }
    let mut out = [0; N];
    for (o, b) in out.iter_mut().zip(s.as_bytes().iter().take(n)) {
        *o = c_char::from_ne_bytes([*b]);
    }
    out
}

impl Fault {
    /// The detail struct of this fault: all zero except the code and the two texts.
    #[must_use]
    pub fn detail(&self) -> RmQinfoErrorDetail {
        RmQinfoErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: copy_text(self.field),
            reason: copy_text(self.reason),
        }
    }
}

/// The fault of a C-layer check.
fn c_fault(kind: i32, names: &[&str], name: &'static str, reason: &'static str) -> Fault {
    Fault {
        code: code_at(kind, names, Some(name)),
        field: name,
        reason,
    }
}

/// Rules 1 to 3 of every function: null pointers, byte sizes, overlap of mutable buffers.
fn precheck(names: &[&str], bufs: &[Buf]) -> Result<(), Fault> {
    let bytes = |b: &Buf| {
        b.2.checked_mul(b.3)
            .filter(|n| *n <= isize::MAX.unsigned_abs())
    };
    if let Some(b) = bufs.iter().find(|b| b.1 == 0) {
        return Err(c_fault(
            RM_QINFO_NULL_POINTER,
            names,
            b.0,
            "the pointer is null",
        ));
    }
    if let Some(b) = bufs.iter().find(|b| bytes(b).is_none()) {
        return Err(c_fault(
            RM_QINFO_INVALID_INPUT,
            names,
            b.0,
            "the length is too large",
        ));
    }
    for (i, r) in bufs.iter().enumerate().filter(|(_, r)| r.4) {
        let n = bytes(r).unwrap_or(0);
        let hit = bufs.iter().enumerate().any(|(j, o)| {
            let m = bytes(o).unwrap_or(0);
            j != i && n > 0 && m > 0 && r.1 < o.1.saturating_add(m) && o.1 < r.1.saturating_add(n)
        });
        if hit {
            return Err(c_fault(
                RM_QINFO_INVALID_INPUT,
                names,
                r.0,
                "the buffer overlaps another buffer",
            ));
        }
    }
    Ok(())
}

/// Rule 5: the core call; a panic gives `RM_QINFO_PANIC` (with `std`).
fn run<R>(names: &[&str], f: impl FnOnce() -> Result<R, Error>) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: RM_QINFO_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let r = f();
    r.map_err(|e| fault_of(&e, names))
}

/// The last action of each export: writes `detail` once (if not null; never reads it), returns the code.
fn finish(result: Result<(), Fault>, detail: *mut RmQinfoErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_QINFO_OK,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: `detail` is non-null; the caller guarantees it is aligned and writable.
        unsafe { detail.write(fault.detail()) }
    }
    fault.code
}

/// A shared slice of caller memory; the caller guarantees pointer and length (see `export!`).
unsafe fn view<'a, E>(p: *const E, len: usize) -> &'a [E] {
    // SAFETY: the caller of this function guarantees the pointer and length (see above).
    unsafe { core::slice::from_raw_parts(p, len) }
}
/// A mutable slice of caller memory; the caller guarantees pointer, length and no overlap.
unsafe fn view_mut<'a, E>(p: *mut E, len: usize) -> &'a mut [E] {
    // SAFETY: the caller of this function guarantees the pointer and length (see above).
    unsafe { core::slice::from_raw_parts_mut(p, len) }
}
/// Writes one scalar result. The caller guarantees `p` is non-null, aligned and writable.
unsafe fn put<E>(p: *mut E, v: E) {
    // SAFETY: the caller of this function guarantees the pointer (see above).
    unsafe { p.write(v) }
}
/// The entry size of a pointer.
const fn esz<E>(_: *const E) -> usize {
    size_of::<E>()
}

/// The C pointer type, the slice call and the mutability of a buffer kind.
#[rustfmt::skip]
macro_rules! kty {
    (cin, $t:ty) => { *const Complex<$t> }; (cout, $t:ty) => { *mut Complex<$t> };
    (rin, $t:ty) => { *const $t }; (rout, $t:ty) => { *mut $t }; (uin, $t:ty) => { *const usize };
}
#[rustfmt::skip]
macro_rules! kview {
    (cin, $a:ident, $l:ident) => { view($a, $l) }; (rin, $a:ident, $l:ident) => { view($a, $l) };
    (uin, $a:ident, $l:ident) => { view($a, $l) };
    (cout, $a:ident, $l:ident) => { view_mut($a, $l) }; (rout, $a:ident, $l:ident) => { view_mut($a, $l) };
}
#[rustfmt::skip]
macro_rules! kmut {
    (cin) => { false }; (rin) => { false }; (uin) => { false }; (cout) => { true }; (rout) => { true };
}

/// One line of `export!` makes the f64 function and the `_f32` function. Argument kinds: `dim`,
/// `real`, `subsystem`, `channel`, `vec3`, `paulis`, `flags`, `cin`, `cout`, `rin`, `rout`, `uin`;
/// results: `unit`, `value`, `vec3`, `count`. A line has the form
/// `export!("<doc>", rm_qinfo_<name>, rm_qinfo_<name>_f32, <module>::<name>, (<kind> <arg> [<len>], ...) -> <result>);`
#[rustfmt::skip]
macro_rules! export {
    ($doc:literal, $n64:ident, $n32:ident, $m:ident :: $f:ident, ($($args:tt)*) -> $res:ident) => {
        export!(@go f64, $doc, $n64, $m, $f, $res, [] [] [] [] [] $($args)*);
        export!(@go f32, $doc, $n32, $m, $f, $res, [] [] [] [] [] $($args)*);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] dim $d:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $d: usize,] [$($nm)* stringify!($d),]
            [$($bf)*] [$($cv)*] [$($ca)* $d,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] real $a:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: $t,] [$($nm)* stringify!($a),]
            [$($bf)*] [$($cv)*] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] subsystem $a:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: i32,] [$($nm)* stringify!($a),]
            [$($bf)*] [$($cv)* let $a = subsystem_of($a).ok_or_else(|| c_fault(RM_QINFO_INVALID_INPUT, &[$($nm)* stringify!($a)], stringify!($a), "the code is not 0 or 1"))?;] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] channel $a:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: i32,] [$($nm)* stringify!($a),]
            [$($bf)*] [$($cv)* let $a = channel_of($a).ok_or_else(|| c_fault(RM_QINFO_INVALID_INPUT, &[$($nm)* stringify!($a)], stringify!($a), "the code is not 0 to 5"))?;] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] vec3 $a:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: *const $t,] [$($nm)* stringify!($a),]
            [$($bf)* (stringify!($a), $a.addr(), 3, size_of::<$t>(), false),]
            [$($cv)*
                // SAFETY: precheck validated the pointer; caller provides three readable scalars.
                let $a = unsafe { *$a.cast::<[$t; 3]>() };
            ] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] paulis $a:ident $l:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: *const i32, $l: usize,] [$($nm)* stringify!($a), stringify!($l),]
            [$($bf)* (stringify!($a), $a.addr(), $l, size_of::<i32>(), false),]
            [$($cv)*
                let bad = || c_fault(RM_QINFO_INVALID_INPUT, &[$($nm)* stringify!($a)], stringify!($a), "must contain 1 to 6 codes, each 0 to 3");
                if !(1..=6).contains(&$l) { return Err(c_fault(RM_QINFO_INVALID_INPUT, &[$($nm)* stringify!($a)], stringify!($a), "must have 1 to 6 entries")); }
                let mut converted = [Pauli::I; 6];
                // SAFETY: precheck validated the pointer and size; caller provides readable codes.
                for (dst, code) in converted.iter_mut().zip(unsafe { view($a, $l) }) {
                    *dst = pauli_of(*code).ok_or_else(bad)?;
                }
                let $a = converted.get(..$l).ok_or_else(bad)?;
            ] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] flags $a:ident $l:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res, [$($p)* $a: *const i32, $l: usize,] [$($nm)* stringify!($a), stringify!($l),]
            [$($bf)* (stringify!($a), $a.addr(), $l, size_of::<i32>(), false),]
            [$($cv)*
                let bad = || c_fault(RM_QINFO_INVALID_INPUT, &[$($nm)* stringify!($a)], stringify!($a), "must have at most 64 entries, each 0 or 1");
                let mut converted = [false; 64];
                // SAFETY: precheck validated the pointer and size; caller provides readable codes.
                for (dst, code) in converted.iter_mut().zip(unsafe { view($a, $l) }) {
                    *dst = match *code { 0 => false, 1 => true, _ => return Err(bad()) };
                }
                let $a = converted.get(..$l).ok_or_else(bad)?;
            ] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] $k:ident $a:ident $l:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res,
            [$($p)* $a: kty!($k, $t), $l: usize,] [$($nm)* stringify!($a), stringify!($l),]
            [$($bf)* (stringify!($a), $a.addr(), $l, esz($a), kmut!($k)),]
            // SAFETY: `precheck` ran first: non-null, byte size within `isize`, no overlap.
            [$($cv)* let $a = unsafe { kview!($k, $a, $l) };] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, unit,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        export!(@fn $t, $doc, $n, [$($p)*] [$($nm)*] [$($bf)*] [$($cv)*]
            |v| { let _: () = v; }, ricemath_qinfo::$m::$f::<$t>($($ca)*));
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, value,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        export!(@fn $t, $doc, $n, [$($p)* result: *mut $t,] [$($nm)* "result",]
            [$($bf)* ("result", result.addr(), 0, 0, false),] [$($cv)*]
            |v| {
                // SAFETY: `result` is non-null and the caller guarantees it is writable.
                unsafe { put(result, v) }
            }, ricemath_qinfo::$m::$f::<$t>($($ca)*));
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, count,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        export!(@fn $t, $doc, $n, [$($p)* count: *mut usize,] [$($nm)* "count",]
            [$($bf)* ("count", count.addr(), 0, 0, false),] [$($cv)*]
            |v: usize| {
                // SAFETY: the output pointer is non-null; caller provides writable result storage.
                unsafe { put(count, v) }
            }, ricemath_qinfo::$m::$f::<$t>($($ca)*));
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, vec3,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        export!(@fn $t, $doc, $n, [$($p)* result: *mut $t,] [$($nm)* "result",]
            [$($bf)* ("result", result.addr(), 3, size_of::<$t>(), true),] [$($cv)*]
            |v: [$t; 3]| {
                // SAFETY: the output pointer is non-null; caller provides writable result storage.
                unsafe { put(result.cast::<[$t; 3]>(), v) }
            }, ricemath_qinfo::$m::$f::<$t>($($ca)*));
    };
    (@fn $t:ty, $doc:literal, $n:ident, [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] $sink:expr, $call:expr) => {
        #[doc = $doc]
        /// After an error the output buffers may hold partial values, as in the Rust API; a scalar
        /// `result` is written only on success.
        ///
        /// # Safety
        /// Each pointer must be null or aligned and valid for its length; mutable buffers writable.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another
        /// argument (not checked); one struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($p)* detail: *mut RmQinfoErrorDetail) -> i32 {
            let names: &[&str] = &[$($nm)*];
            let r = precheck(names, &[$($bf)*]).and_then(|()| {
                $($cv)*
                run(names, || $call).map(|v| $sink(v))
            });
            finish(r, detail)
        }
    };
}
export!("Eigenvalues of a Hermitian `d` x `d` matrix `a` (row-major), ascending; `work` holds `d * d` entries.",
    rm_qinfo_hermitian_eigenvalues, rm_qinfo_hermitian_eigenvalues_f32, eigen::hermitian_eigenvalues,
    (dim d, cin a a_len, rout values values_len, cout work work_len) -> unit);
export!("Eigenvalues and eigenvectors (columns) of a Hermitian matrix; `vectors` and `work` hold `d * d` entries.",
    rm_qinfo_hermitian_eigen, rm_qinfo_hermitian_eigen_f32, eigen::hermitian_eigen,
    (dim d, cin a a_len, rout values values_len, cout vectors vectors_len, cout work work_len) -> unit);
export!("Square root of a positive semidefinite matrix; `out` holds `d * d` and `work` `2 * d * d` entries.",
    rm_qinfo_psd_sqrt, rm_qinfo_psd_sqrt_f32, eigen::psd_sqrt,
    (dim d, cin a a_len, cout out out_len, cout work work_len) -> unit);
export!("Density matrix `|ket><ket|` of a ket of length `d`; `out` holds `d * d` entries.",
    rm_qinfo_density_from_ket, rm_qinfo_density_from_ket_f32, state::density_from_ket,
    (dim d, cin ket ket_len, cout out out_len) -> unit);
export!("Purity `tr(rho^2)` of a density matrix.",
    rm_qinfo_purity, rm_qinfo_purity_f32, state::purity,
    (dim d, cin rho rho_len) -> value);
export!("Kronecker product of two matrices into `out`, dimensionless.", rm_qinfo_kron, rm_qinfo_kron_f32, composite::kron, (dim da, cin a a_len, dim db, cin b b_len, cout out out_len) -> unit);
export!("Partial trace; dimensionless result.", rm_qinfo_partial_trace, rm_qinfo_partial_trace_f32, composite::partial_trace, (dim da, dim db, subsystem keep, cin rho rho_len, cout out out_len) -> unit);
export!("Partial transpose; dimensionless result.", rm_qinfo_partial_transpose, rm_qinfo_partial_transpose_f32, ppt::partial_transpose, (dim da, dim db, subsystem which, cin rho rho_len, cout out out_len) -> unit);
export!("Negativity of a bipartite matrix, dimensionless.", rm_qinfo_negativity, rm_qinfo_negativity_f32, ppt::negativity, (dim da, dim db, cin rho rho_len, cout work work_len) -> value);
export!("Log negativity of a bipartite matrix, in bits.", rm_qinfo_log_negativity, rm_qinfo_log_negativity_f32, ppt::log_negativity, (dim da, dim db, cin rho rho_len, cout work work_len) -> value);
export!("Shannon entropy in bits.", rm_qinfo_shannon_entropy, rm_qinfo_shannon_entropy_f32, entropy::shannon_entropy, (rin p p_len) -> value);
export!("Von Neumann entropy in bits.", rm_qinfo_von_neumann_entropy, rm_qinfo_von_neumann_entropy_f32, entropy::von_neumann_entropy, (dim d, cin rho rho_len, cout work work_len) -> value);
export!("Renyi entropy in bits.", rm_qinfo_renyi_entropy, rm_qinfo_renyi_entropy_f32, entropy::renyi_entropy, (dim d, real alpha, cin rho rho_len, cout work work_len) -> value);
export!("Relative entropy of two matrices, in bits.", rm_qinfo_relative_entropy, rm_qinfo_relative_entropy_f32, entropy::relative_entropy, (dim d, cin rho rho_len, cin sigma sigma_len, cout work work_len) -> value);
export!("Fidelity of two matrices, dimensionless.", rm_qinfo_fidelity, rm_qinfo_fidelity_f32, distance::fidelity, (dim d, cin rho rho_len, cin sigma sigma_len, cout work work_len) -> value);
export!("Trace distance of two matrices, dimensionless.", rm_qinfo_trace_distance, rm_qinfo_trace_distance_f32, distance::trace_distance, (dim d, cin rho rho_len, cin sigma sigma_len, cout work work_len) -> value);
export!("Bures distance of two matrices, dimensionless.", rm_qinfo_bures_distance, rm_qinfo_bures_distance_f32, distance::bures_distance, (dim d, cin rho rho_len, cin sigma sigma_len, cout work work_len) -> value);
export!("Concurrence of two qubits, dimensionless.", rm_qinfo_concurrence, rm_qinfo_concurrence_f32, concurrence::concurrence, (cin rho rho_len, cout work work_len) -> value);
export!("Entanglement of formation of two qubits, in bits.", rm_qinfo_entanglement_of_formation, rm_qinfo_entanglement_of_formation_f32, concurrence::entanglement_of_formation, (cin rho rho_len, cout work work_len) -> value);
export!("Bloch vector in three dimensionless coordinates; `result` holds three scalars.", rm_qinfo_bloch_vector, rm_qinfo_bloch_vector_f32, bloch::bloch_vector, (cin rho rho_len) -> vec3);
export!("Qubit density matrix from three dimensionless coordinates at `r`; `out` holds four complex entries.", rm_qinfo_density_from_bloch, rm_qinfo_density_from_bloch_f32, bloch::density_from_bloch, (vec3 r, cout out out_len) -> unit);
export!("Expectation of a Pauli string, dimensionless; `paulis` holds 1 to 6 integer codes.", rm_qinfo_pauli_expectation, rm_qinfo_pauli_expectation_f32, bloch::pauli_expectation, (paulis paulis paulis_len, cin rho rho_len) -> value);
export!("Qubit channel Kraus operators, dimensionless; returns the operator count.", rm_qinfo_qubit_channel_kraus, rm_qinfo_qubit_channel_kraus_f32, channel::qubit_channel_kraus, (channel channel, real p, cout out out_len) -> count);
export!("Kraus channel output matrix, dimensionless; `out` and `work` each hold `d * d` entries.", rm_qinfo_apply_kraus, rm_qinfo_apply_kraus_f32, channel::apply_kraus, (dim d, cin kraus kraus_len, cin rho rho_len, cout out out_len, cout work work_len) -> unit);
export!("Depolarized output matrix, dimensionless; `out` holds `d * d` entries.", rm_qinfo_depolarize, rm_qinfo_depolarize_f32, channel::depolarize, (dim d, real p, cin rho rho_len, cout out out_len) -> unit);
export!("Choi matrix from Kraus operators, dimensionless; `out` holds `d^4` complex entries.", rm_qinfo_choi_from_kraus, rm_qinfo_choi_from_kraus_f32, represent::choi_from_kraus, (dim d, cin kraus kraus_len, cout out out_len) -> unit);
export!("Superoperator from Kraus operators, dimensionless; `out` holds `d^4` complex entries.", rm_qinfo_superoperator_from_kraus, rm_qinfo_superoperator_from_kraus_f32, represent::superoperator_from_kraus, (dim d, cin kraus kraus_len, cout out out_len) -> unit);
export!("Pauli transfer matrix, dimensionless; `out` holds `d^4` real entries for `d = 2^n_qubits`.", rm_qinfo_ptm_from_kraus, rm_qinfo_ptm_from_kraus_f32, represent::ptm_from_kraus, (dim n_qubits, cin kraus kraus_len, rout out out_len, cout work work_len) -> unit);
export!("Kraus operators from a Choi matrix, dimensionless; returns the operator count.", rm_qinfo_kraus_from_choi, rm_qinfo_kraus_from_choi_f32, represent::kraus_from_choi, (dim d, cin choi choi_len, cout out out_len, cout work work_len) -> count);
export!("Haar state from `2 * d` normal samples; `out` holds `d` dimensionless complex amplitudes.", rm_qinfo_haar_state, rm_qinfo_haar_state_f32, haar::haar_state, (dim d, rin normals normals_len, cout out out_len) -> unit);
export!("Haar unitary from `2 * d * d` normal samples; `out` holds `d * d` dimensionless complex entries.", rm_qinfo_haar_unitary, rm_qinfo_haar_unitary_f32, haar::haar_unitary, (dim d, rin normals normals_len, cout out out_len) -> unit);
export!("Gell-Mann vector of a `d` x `d` matrix, dimensionless; `out` holds `d * d - 1` real entries.", rm_qinfo_gell_mann_vector, rm_qinfo_gell_mann_vector_f32, bloch::gell_mann_vector, (dim d, cin rho rho_len, rout out out_len) -> unit);
export!("Density matrix from a Gell-Mann vector `r` of `d * d - 1` coordinates; `out` holds `d * d` entries.", rm_qinfo_density_from_gell_mann, rm_qinfo_density_from_gell_mann_f32, bloch::density_from_gell_mann, (dim d, rin r r_len, cout out out_len) -> unit);
export!("Pauli channel Kraus operators, dimensionless; returns the operator count.", rm_qinfo_pauli_channel_kraus, rm_qinfo_pauli_channel_kraus_f32, channel::pauli_channel_kraus, (real px, real py, real pz, cout out out_len) -> count);
export!("Generalized amplitude damping Kraus operators, dimensionless; returns the operator count.", rm_qinfo_generalized_amplitude_damping_kraus, rm_qinfo_generalized_amplitude_damping_kraus_f32, channel::generalized_amplitude_damping_kraus, (real gamma, real p, cout out out_len) -> count);
export!("Process fidelity of a Kraus channel and a target, dimensionless.", rm_qinfo_process_fidelity, rm_qinfo_process_fidelity_f32, channel::process_fidelity, (dim d, cin kraus kraus_len, cin target target_len) -> value);
export!("Average gate fidelity of a Kraus channel and a target, dimensionless.", rm_qinfo_average_gate_fidelity, rm_qinfo_average_gate_fidelity_f32, channel::average_gate_fidelity, (dim d, cin kraus kraus_len, cin target target_len) -> value);
export!("Partial trace over several subsystems, dimensionless; `keep` holds one 0 or 1 code for each subsystem; returns the output dimension.", rm_qinfo_partial_trace_multi, rm_qinfo_partial_trace_multi_f32, composite::partial_trace_multi, (uin dims dims_len, flags keep keep_len, cin rho rho_len, cout out out_len) -> count);
export!("Permutation of subsystems of a matrix, dimensionless.", rm_qinfo_permute_subsystems, rm_qinfo_permute_subsystems_f32, composite::permute_subsystems, (uin dims dims_len, uin perm perm_len, cin rho rho_len, cout out out_len) -> unit);
export!("Concurrence of a two-qubit pure state, dimensionless.", rm_qinfo_concurrence_pure, rm_qinfo_concurrence_pure_f32, concurrence::concurrence_pure, (cin psi psi_len) -> value);
export!("I-concurrence of a bipartite pure state, dimensionless.", rm_qinfo_i_concurrence, rm_qinfo_i_concurrence_f32, concurrence::i_concurrence, (dim da, dim db, cin psi psi_len) -> value);
export!("Conditional entropy of a bipartite matrix, in bits.", rm_qinfo_conditional_entropy, rm_qinfo_conditional_entropy_f32, entropy::conditional_entropy, (dim da, dim db, cin rho rho_len, cout work work_len) -> value);
export!("Mutual information of a bipartite matrix, in bits.", rm_qinfo_mutual_information, rm_qinfo_mutual_information_f32, entropy::mutual_information, (dim da, dim db, cin rho rho_len, cout work work_len) -> value);
export!("Hilbert-Schmidt distance of two matrices, dimensionless.", rm_qinfo_hilbert_schmidt_distance, rm_qinfo_hilbert_schmidt_distance_f32, distance::hilbert_schmidt_distance, (dim d, cin rho rho_len, cin sigma sigma_len) -> value);
export!("Jensen-Shannon divergence of two matrices, in bits.", rm_qinfo_jensen_shannon_divergence, rm_qinfo_jensen_shannon_divergence_f32, distance::jensen_shannon_divergence, (dim d, cin rho rho_len, cin sigma sigma_len, cout work work_len) -> value);
export!("Realigned matrix of a bipartite matrix, dimensionless.", rm_qinfo_realign, rm_qinfo_realign_f32, ppt::realign, (dim da, dim db, cin rho rho_len, cout out out_len) -> unit);
export!("CCNR norm of a bipartite matrix, dimensionless.", rm_qinfo_ccnr_norm, rm_qinfo_ccnr_norm_f32, ppt::ccnr_norm, (dim da, dim db, cin rho rho_len, cout work work_len) -> value);
export!("Superoperator from a Choi matrix, dimensionless; `out` holds `d^4` complex entries.", rm_qinfo_superoperator_from_choi, rm_qinfo_superoperator_from_choi_f32, represent::superoperator_from_choi, (dim d, cin choi choi_len, cout out out_len) -> unit);
export!("Choi matrix from a superoperator, dimensionless; `out` holds `d^4` complex entries.", rm_qinfo_choi_from_superoperator, rm_qinfo_choi_from_superoperator_f32, represent::choi_from_superoperator, (dim d, cin superop superop_len, cout out out_len) -> unit);
export!("Trace-preserving defect of a Choi matrix, dimensionless.", rm_qinfo_trace_preserving_defect, rm_qinfo_trace_preserving_defect_f32, represent::trace_preserving_defect, (dim d, cin choi choi_len) -> value);
export!("Unital defect of a Choi matrix, dimensionless.", rm_qinfo_unital_defect, rm_qinfo_unital_defect_f32, represent::unital_defect, (dim d, cin choi choi_len) -> value);
export!("Stinespring isometry from Kraus operators, dimensionless; returns the operator count.", rm_qinfo_stinespring_from_kraus, rm_qinfo_stinespring_from_kraus_f32, represent::stinespring_from_kraus, (dim d, cin kraus kraus_len, cout out out_len) -> count);
export!("Kraus operators from a Stinespring isometry of `n` blocks, dimensionless.", rm_qinfo_kraus_from_stinespring, rm_qinfo_kraus_from_stinespring_f32, represent::kraus_from_stinespring, (dim d, dim n, cin v v_len, cout out out_len) -> unit);
export!("Complementary channel output matrix, dimensionless; returns the output dimension.", rm_qinfo_complementary_channel, rm_qinfo_complementary_channel_f32, represent::complementary_channel, (dim d, cin kraus kraus_len, cin rho rho_len, cout out out_len, cout work work_len) -> count);
/// The kind of a status code (`code & 255`).
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_qinfo_error_kind(code: i32) -> i32 {
    code & 255
}
/// The static name of the kind of a status code, or `"unknown"`.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_qinfo_error_kind_name(code: i32) -> *const c_char {
    let names = [
        c"ok",
        c"invalid_input",
        c"no_value",
        c"null_pointer",
        c"panic",
        c"unknown_error",
    ];
    at(&names, code & 255).unwrap_or(c"unknown").as_ptr()
}

const CORE_VERSION: &core::ffi::CStr = c"0.2.0";

/// The version of the core library, a static string.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_qinfo_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use core::ffi::CStr;
    use core::ptr::{null, null_mut};
    use super::*;
    use ricemath_qinfo::{eigen, state};
    macro_rules! call {
        ($f:expr, $($a:expr),*) => {
            // SAFETY: live arrays with the stated lengths, or arguments rejected before any read.
            unsafe { $f($($a),*, null_mut()) }
        };
    }
    macro_rules! calld {
        ($f:expr, $($a:expr),*) => {
            // SAFETY: as `call!`; the last argument is a live detail struct or null.
            unsafe { $f($($a),*) }
        };
    }
    fn junk() -> RmQinfoErrorDetail {
        RmQinfoErrorDetail { code: -1, set: 99, expected: 9, found: 9, index: 9, expected_value: 9.0, found_value: 9.0, field: [0x41; 32], reason: [0x42; 128] }
    }
    fn zero() -> RmQinfoErrorDetail { Fault { code: 0, field: "", reason: "" }.detail() }
    fn bytes<const N: usize>(a: &[c_char; N]) -> [u8; N] {
        let mut o = [0u8; N];
        for (x, y) in o.iter_mut().zip(a) { *x = y.to_ne_bytes()[0]; }
        o
    }
    fn txt<const N: usize>(a: &[c_char; N]) -> &'static str {
        let b = bytes(a);
        let n = b.iter().position(|x| *x == 0).unwrap();
        assert!(b[n..].iter().all(|x| *x == 0));
        String::from_utf8(b[..n].to_vec()).unwrap().leak()
    }
    fn chk(d: &RmQinfoErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!((d.code, d.set, txt(&d.field), txt(&d.reason)), (code, 0, field, reason));
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    }
    macro_rules! suite {
        ($m:ident, $t:ty, $ev:ident, $ee:ident, $sq:ident, $dk:ident, $pu:ident) => {
            mod $m {
                use super::*;
                type T = $t;
                type C = Complex<T>;
                fn c(re: f32, im: f32) -> C { Complex::new(T::from(re), T::from(im)) }
                fn same(a: &[C], b: &[C]) {
                    for (x, y) in a.iter().zip(b) {
                        assert_eq!((x.re.to_bits(), x.im.to_bits()), (y.re.to_bits(), y.im.to_bits()));
                    }
                }
                fn h() -> [C; 4] { [c(2.0, 0.0), c(1.0, -1.0), c(1.0, 1.0), c(3.0, 0.0)] }
                fn mm() -> [C; 4] { [c(0.75, 0.0), c(0.0, 0.25), c(0.0, -0.25), c(0.25, 0.0)] }
                #[test]
                fn bits_equal_core() {
                    let (a, m, k) = (h(), mm(), [c(0.6, 0.0), c(0.0, 0.8)]);
                    let (mut v1, mut v2, mut w1, mut w2) = ([0.0; 2], [0.0; 2], [C::default(); 8], [C::default(); 8]);
                    let (mut e1, mut e2) = ([C::default(); 4], [C::default(); 4]);
                    let (pa, pm, pk) = (a.as_ptr(), m.as_ptr(), k.as_ptr());
                    let (pv, pe, pw) = (v2.as_mut_ptr(), e2.as_mut_ptr(), w2.as_mut_ptr());
                    assert!(eigen::hermitian_eigenvalues(2, &a, &mut v1, &mut w1[..4]).is_ok());
                    assert_eq!(call!($ev, 2, pa, 4, pv, 2, pw, 4), 0);
                    assert_eq!(v1.map(T::to_bits), v2.map(T::to_bits));
                    assert!(eigen::hermitian_eigen(2, &a, &mut v1, &mut e1, &mut w1[..4]).is_ok());
                    assert_eq!(call!($ee, 2, pa, 4, pv, 2, pe, 4, pw, 4), 0);
                    assert_eq!(v1.map(T::to_bits), v2.map(T::to_bits));
                    same(&e1, &e2);
                    assert!(eigen::psd_sqrt(2, &m, &mut e1, &mut w1).is_ok());
                    assert_eq!(call!($sq, 2, pm, 4, pe, 4, pw, 8), 0);
                    same(&e1, &e2);
                    assert!(state::density_from_ket(2, &k, &mut e1).is_ok());
                    assert_eq!(call!($dk, 2, pk, 2, pe, 4), 0);
                    same(&e1, &e2);
                    let (p1, mut p2) = (state::purity(2, &m), 7.5);
                    assert!(p1.is_ok());
                    assert_eq!(call!($pu, 2, pm, 4, &raw mut p2), 0);
                    assert_eq!(p1.map(T::to_bits), Ok(p2.to_bits()));
                }
                #[test]
                fn details() {
                    let (a, m, mut p): ([C; 4], [C; 4], T) = (h(), mm(), 7.5);
                    let (pa, pm, rp) = (a.as_ptr(), m.as_ptr(), &raw mut p);
                    let mut d = junk();
                    assert_eq!(calld!($pu, 0, pm, 4, rp, &raw mut d), 257);
                    chk(&d, 257, "d", "must be in 1 ..= MAX_DIM");
                    d = junk();
                    assert_eq!(calld!($pu, 2, pm, 4, null_mut(), &raw mut d), 1027);
                    chk(&d, 1027, "result", "the pointer is null");
                    let (mut v, mut w) = ([0.0; 2], [C::default(); 4]);
                    let (pv, pw) = (v.as_mut_ptr(), w.as_mut_ptr());
                    d = junk();
                    assert_eq!(calld!($ev, 2, pa, 4, pv, 2, pw, 3, &raw mut d), 1537);
                    chk(&d, 1537, "work", "is too short");
                    let mut dg = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-1.0, 0.0)];
                    let (mut o, mut w8) = ([C::default(); 4], [C::default(); 8]);
                    let (po, pw8, pd) = (o.as_mut_ptr(), w8.as_mut_ptr(), dg.as_mut_ptr());
                    d = junk();
                    assert_eq!(calld!($sq, 2, pd, 4, po, 4, pw8, 8, &raw mut d), 513);
                    chk(&d, 513, "a", "has a negative eigenvalue");
                    d = junk();
                    assert_eq!(calld!($sq, 2, pd, 4, pd, 4, pw8, 8, &raw mut d), 1025);
                    chk(&d, 1025, "out", "the buffer overlaps another buffer");
                    // A null detail gives the same codes.
                    assert_eq!(calld!($pu, 0, pm, 4, rp, null_mut()), 257);
                    assert_eq!(calld!($pu, 2, pm, 4, null_mut(), null_mut()), 1027);
                    assert_eq!(calld!($ev, 2, pa, 4, pv, 2, pw, 3, null_mut()), 1537);
                    assert_eq!(calld!($sq, 2, pd, 4, po, 4, pw8, 8, null_mut()), 513);
                    assert_eq!(calld!($sq, 2, pd, 4, pd, 4, pw8, 8, null_mut()), 1025);
                    assert_eq!(p.to_bits(), T::to_bits(7.5));
                    // A success clears an earlier error.
                    d = junk();
                    assert_eq!(calld!($pu, 0, pm, 4, rp, &raw mut d), 257);
                    assert_eq!(calld!($pu, 2, pm, 4, rp, &raw mut d), 0);
                    assert_eq!(d, zero());
                }
                #[test]
                fn codes() {
                    let (a, m, mut p) = (h(), mm(), 7.5);
                    let (pa, pm, rp) = (a.as_ptr(), m.as_ptr(), &raw mut p);
                    let mut bad = m;
                    bad[1] = c(0.0, 0.5);
                    let got = [call!($pu, 0, pm, 4, rp), call!($pu, 2, pm, 3, rp), call!($pu, 2, bad.as_ptr(), 4, rp)];
                    assert_eq!(got, [257, 513, 513]);
                    let got = [call!($pu, 2, pm, 4, null_mut()), call!($pu, 2, null(), 4, rp), call!($pu, 2, null(), 0, rp)];
                    assert_eq!(got, [1027, 515, 515]);
                    let (mut v, mut w) = ([0.0; 2], [C::default(); 4]);
                    let (pv, pw) = (v.as_mut_ptr(), w.as_mut_ptr());
                    assert_eq!([call!($ev, 2, pa, 4, pv, 2, pw, 3), call!($ev, 2, pa, 4, pv, 1, pw, 4)], [1537, 1025]);
                    let mut d = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-1.0, 0.0)];
                    let (mut o, mut w8, k) = ([C::default(); 4], [C::default(); 8], [c(0.6, 0.0), c(0.0, 0.8)]);
                    let (po, pw8, pd) = (o.as_mut_ptr(), w8.as_mut_ptr(), d.as_mut_ptr());
                    assert_eq!(call!($sq, 2, pd, 4, po, 4, pw8, 8), 513);
                    assert_eq!(call!($dk, 2, k.as_ptr(), 2, po, 3), 1025);
                    assert_eq!(call!($sq, 2, pd, 4, pd, 4, pw8, 8), 1025);
                    assert_eq!(p.to_bits(), T::to_bits(7.5));
                }
            }
        };
    }
    suite!(f64s, f64, rm_qinfo_hermitian_eigenvalues, rm_qinfo_hermitian_eigen, rm_qinfo_psd_sqrt, rm_qinfo_density_from_ket, rm_qinfo_purity);
    suite!(f32s, f32, rm_qinfo_hermitian_eigenvalues_f32, rm_qinfo_hermitian_eigen_f32, rm_qinfo_psd_sqrt_f32, rm_qinfo_density_from_ket_f32, rm_qinfo_purity_f32);
    #[test]
    fn detail_layout() {
        use core::mem::offset_of as off;
        assert_eq!(size_of::<RmQinfoErrorDetail>(), 208);
        let o = [off!(RmQinfoErrorDetail, code), off!(RmQinfoErrorDetail, set), off!(RmQinfoErrorDetail, expected), off!(RmQinfoErrorDetail, found), off!(RmQinfoErrorDetail, index), off!(RmQinfoErrorDetail, expected_value), off!(RmQinfoErrorDetail, found_value), off!(RmQinfoErrorDetail, field), off!(RmQinfoErrorDetail, reason)];
        assert_eq!(o, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_QINFO_DETAIL_EXPECTED, RM_QINFO_DETAIL_FOUND, RM_QINFO_DETAIL_INDEX, RM_QINFO_DETAIL_EXPECTED_VALUE, RM_QINFO_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }
    #[test]
    fn fault_codes() {
        let f = fault_of(&Error::NoValue { reason: "the Jacobi iteration did not converge" }, &[]);
        let d = f.detail();
        chk(&d, 2, "", "the Jacobi iteration did not converge");
        let inputs = ["d", "rho", "rho_len", "result"];
        let e = |name| Error::InvalidInput { name, reason: "has the wrong length" };
        let d = fault_of(&e("rho"), &inputs).detail();
        chk(&d, 513, "rho", "has the wrong length");
        chk(&fault_of(&e("x"), &inputs).detail(), 1, "x", "has the wrong length");
    }
    #[test]
    fn text_copy() {
        const A: &str = "aaaaaaaaaa";
        let n31 = concat!("aaaaaaaaaa", "aaaaaaaaaa", "aaaaaaaaaa", "a");
        let n32 = concat!("aaaaaaaaaa", "aaaaaaaaaa", "aaaaaaaaaa", "aa");
        let n40 = concat!("aaaaaaaaaa", "aaaaaaaaaa", "aaaaaaaaaa", "aaaaaaaaaa");
        let mb = concat!("aaaaaaaaaa", "aaaaaaaaaa", "aaaaaaaaaa", "é", "aaaa");
        assert_eq!(A.len(), 10);
        for (t, want) in [(n31, 31), (n32, 31), (n40, 31), (mb, 30)] {
            let d = Fault { code: 1, field: t, reason: t }.detail();
            assert_eq!(txt(&d.field).len(), want);
            assert_eq!(txt(&d.reason), t);
            assert_eq!(bytes(&d.field)[31], 0);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail() {
        let mut d = junk();
        let r = run(&[], || -> Result<(), Error> { panic!("test") });
        assert_eq!(finish(r, &raw mut d), 4);
        chk(&d, 4, "", "the library had an internal error");
    }
    #[cfg(feature = "std")]
    #[test]
    fn threads_have_own_details() {
        std::thread::scope(|s| {
            for i in 0..4 {
                s.spawn(move || {
                    for _ in 0..200 {
                        let m = [Complex::new(1.0_f64, 0.0); 4];
                        let mut p = 7.5;
                        let mut d = junk();
                        let (code, field) = if i % 2 == 0 {
                            (calld!(rm_qinfo_purity, 0, m.as_ptr(), 4, &raw mut p, &raw mut d), "d")
                        } else {
                            (calld!(rm_qinfo_purity, 2, m.as_ptr(), 4, null_mut(), &raw mut d), "result")
                        };
                        assert_eq!(code, if i % 2 == 0 { 257 } else { 1027 });
                        assert_eq!((d.code, txt(&d.field)), (code, field));
                    }
                });
            }
        });
    }
    #[test]
    fn layout() {
        assert_eq!((size_of::<Complex<f64>>(), core::mem::offset_of!(Complex<f64>, im)), (16, 8));
        assert_eq!((size_of::<Complex<f32>>(), core::mem::offset_of!(Complex<f32>, im)), (8, 4));
    }
    #[test]
    fn converters() {
        for code in [-1, 99] {
            assert!(subsystem_of(code).is_none() && pauli_of(code).is_none() && channel_of(code).is_none());
        }
        assert_eq!((subsystem_of(0), subsystem_of(1)), (Some(Subsystem::A), Some(Subsystem::B)));
        assert_eq!((pauli_of(0), pauli_of(1), pauli_of(2), pauli_of(3)), (Some(Pauli::I), Some(Pauli::X), Some(Pauli::Y), Some(Pauli::Z)));
        assert_eq!((channel_of(0), channel_of(3), channel_of(5)), (Some(QubitChannel::BitFlip), Some(QubitChannel::Depolarizing), Some(QubitChannel::PhaseDamping)));
        assert_eq!((channel_of(1), channel_of(2), channel_of(4)), (Some(QubitChannel::PhaseFlip), Some(QubitChannel::BitPhaseFlip), Some(QubitChannel::AmplitudeDamping)));
        assert_eq!(RM_QINFO_MAX_DIM, ricemath_qinfo::MAX_DIM);
    }
    fn text(p: *const c_char) -> &'static str {
        // SAFETY: the library returns pointers to static NUL-terminated strings.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }
    #[test]
    fn kinds_and_names() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(rm_qinfo_error_kind(1537), 1);
        for (i, want) in (0..).zip(["ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"]) {
            assert_eq!(text(rm_qinfo_error_kind_name(i)), want);
        }
        assert_eq!(text(rm_qinfo_error_kind_name(99)), "unknown");
        assert_eq!(text(rm_qinfo_version()), ricemath_qinfo::VERSION);
    }

    // Given the documented inputs, when C is called, then all outputs match the Rust core by bits.
    macro_rules! scalar {
        ($core:expr, $result:ident, $f:ident, $($arg:expr),*) => {{
            let expected=$core; assert!(expected.is_ok());
            assert_eq!(call!($f,$($arg),*, &raw mut $result),0);
            assert_eq!(expected.map(T::to_bits),Ok($result.to_bits()));
        }};
    }
    macro_rules! detail {
        ($code:expr,$field:expr,$reason:expr,$f:ident,$($arg:expr),*) => {{
            let mut d=junk(); assert_eq!(calld!($f,$($arg),*,&raw mut d),$code); chk(&d,$code,$field,$reason);
            assert_eq!(call!($f,$($arg),*),$code);
        }};
    }
    macro_rules! composite_suite {
        ($mod:ident, $t:ty, {$($api:ident => $alias:ident),*}) => {
            mod $mod {
                use super::*;
                use ricemath_qinfo as q;
                $(use super::$api as $alias;)*
                type T = $t;
                type C = Complex<T>;
                fn same(a: &[C], b: &[C]) {
                    assert_eq!(a.len(), b.len());
                    for (x,y) in a.iter().zip(b) { assert_eq!((x.re.to_bits(),x.im.to_bits()),(y.re.to_bits(),y.im.to_bits())); }
                }
                fn mixed() -> [C;4] { [C::real(0.75),C::new(0.0,0.25),C::new(0.0,-0.25),C::real(0.25)] }
                fn bell() -> [C;16] { let mut b=[C::zero();16]; for i in [0,3,12,15] { b[i]=C::real(0.5); } b }
                #[test]
                fn composite_bits() {
                    let (m,b)=(mixed(),bell());
                    let w=b.map(|x|x.scale(0.7));
                    let mut w=w; for i in [0,5,10,15] { w[i]=w[i]+C::real(0.075); }
                    let (mut a,mut z)=([C::zero();16],[C::zero();16]);
                    assert!(q::kron(2,&m,2,&m,&mut a).is_ok());
                    assert_eq!(call!(kron,2,m.as_ptr(),4,2,m.as_ptr(),4,z.as_mut_ptr(),16),0); same(&a,&z);
                    for (code,sub) in [(0,Subsystem::A),(1,Subsystem::B)] {
                        for rho in [&b,&w] {
                            assert!(q::partial_trace(2,2,sub,rho,&mut a[..4]).is_ok());
                            assert_eq!(call!(partial_trace,2,2,code,rho.as_ptr(),16,z.as_mut_ptr(),4),0); same(&a[..4],&z[..4]);
                        }
                        assert!(q::partial_transpose(2,2,sub,&b,&mut a).is_ok());
                        assert_eq!(call!(partial_transpose,2,2,code,b.as_ptr(),16,z.as_mut_ptr(),16),0); same(&a,&z);
                    }
                    let sigma=[C::real(0.5),C::zero(),C::zero(),C::real(0.5)];
                    let p=[0.5,0.25,0.25];
                    let (mut wa,mut wz)=([C::zero();64],[C::zero();64]);
                    let mut result:T=7.5;
                    scalar!(q::negativity(2,2,&w,&mut wa[..32]),result,negativity,2,2,w.as_ptr(),16,wz.as_mut_ptr(),32);
                    scalar!(q::log_negativity(2,2,&w,&mut wa[..32]),result,log_negativity,2,2,w.as_ptr(),16,wz.as_mut_ptr(),32);
                    scalar!(q::shannon_entropy(&p),result,shannon_entropy,p.as_ptr(),3);
                    scalar!(q::von_neumann_entropy(4,&w,&mut wa[..16]),result,von_neumann_entropy,4,w.as_ptr(),16,wz.as_mut_ptr(),16);
                    for alpha in [2.0,0.5] { scalar!(q::renyi_entropy(4,alpha,&w,&mut wa[..16]),result,renyi_entropy,4,alpha,w.as_ptr(),16,wz.as_mut_ptr(),16); }
                    scalar!(q::relative_entropy(2,&m,&sigma,&mut wa[..12]),result,relative_entropy,2,m.as_ptr(),4,sigma.as_ptr(),4,wz.as_mut_ptr(),12);
                    scalar!(q::fidelity(2,&m,&sigma,&mut wa[..16]),result,fidelity,2,m.as_ptr(),4,sigma.as_ptr(),4,wz.as_mut_ptr(),16);
                    scalar!(q::trace_distance(2,&m,&sigma,&mut wa[..8]),result,trace_distance,2,m.as_ptr(),4,sigma.as_ptr(),4,wz.as_mut_ptr(),8);
                    scalar!(q::bures_distance(2,&m,&sigma,&mut wa[..16]),result,bures_distance,2,m.as_ptr(),4,sigma.as_ptr(),4,wz.as_mut_ptr(),16);
                    scalar!(q::concurrence(&w,&mut wa),result,concurrence,w.as_ptr(),16,wz.as_mut_ptr(),64);
                    scalar!(q::entanglement_of_formation(&w,&mut wa),result,entanglement_of_formation,w.as_ptr(),16,wz.as_mut_ptr(),64);
                    let expected=q::bloch_vector(&m); assert!(expected.is_ok()); let mut r=[7.5;3];
                    assert_eq!(call!(bloch_vector,m.as_ptr(),4,r.as_mut_ptr()),0); assert_eq!(expected.map(|x|x.map(T::to_bits)),Ok(r.map(T::to_bits)));
                    let r=[0.1,0.2,0.3]; assert!(q::density_from_bloch(r,&mut a[..4]).is_ok());
                    assert_eq!(call!(density_from_bloch,r.as_ptr(),z.as_mut_ptr(),4),0); same(&a[..4],&z[..4]);
                    for (codes,paulis,rho) in [([3,3],[Pauli::Z,Pauli::Z],&b),([1,2],[Pauli::X,Pauli::Y],&w)] {
                        scalar!(q::pauli_expectation(&paulis,rho),result,pauli_expectation,codes.as_ptr(),2,rho.as_ptr(),16);
                    }
                    let mut count=99;
                    for code in 0..6 {
                        a.fill(C::zero()); z.fill(C::zero());
                        let expected=q::qubit_channel_kraus(channel_of(code).unwrap(),0.3,&mut a); assert!(expected.is_ok());
                        assert_eq!(call!(qubit_channel_kraus,code,0.3,z.as_mut_ptr(),16,&raw mut count),0); assert_eq!(expected,Ok(count)); same(&a,&z);
                    }
                    assert!(q::qubit_channel_kraus(QubitChannel::AmplitudeDamping,0.3,&mut a).is_ok());
                    let k=&a[..8]; let (mut out,mut got)=([C::zero();16],[C::zero();16]);
                    assert!(q::apply_kraus(2,k,&m,&mut out[..4],&mut wa[..4]).is_ok());
                    assert_eq!(call!(apply_kraus,2,k.as_ptr(),8,m.as_ptr(),4,got.as_mut_ptr(),4,wz.as_mut_ptr(),4),0); same(&out[..4],&got[..4]);
                    assert!(q::depolarize(2,0.3,&m,&mut out[..4]).is_ok());
                    assert_eq!(call!(depolarize,2,0.3,m.as_ptr(),4,got.as_mut_ptr(),4),0); same(&out[..4],&got[..4]);
                    assert!(q::choi_from_kraus(2,k,&mut out).is_ok());
                    assert_eq!(call!(choi_from_kraus,2,k.as_ptr(),8,got.as_mut_ptr(),16),0); same(&out,&got);
                    let choi=out;
                    assert!(q::superoperator_from_kraus(2,k,&mut out).is_ok());
                    assert_eq!(call!(superoperator_from_kraus,2,k.as_ptr(),8,got.as_mut_ptr(),16),0); same(&out,&got);
                    let (mut ra,mut rz)=([0.0;16],[0.0;16]);
                    assert!(q::ptm_from_kraus(1,k,&mut ra,&mut wa[..12]).is_ok());
                    assert_eq!(call!(ptm_from_kraus,1,k.as_ptr(),8,rz.as_mut_ptr(),16,wz.as_mut_ptr(),12),0); assert_eq!(ra.map(T::to_bits),rz.map(T::to_bits));
                    out.fill(C::zero()); got.fill(C::zero());
                    let expected=q::kraus_from_choi(2,&choi,&mut out,&mut wa[..32]); assert!(expected.is_ok());
                    assert_eq!(call!(kraus_from_choi,2,choi.as_ptr(),16,got.as_mut_ptr(),16,wz.as_mut_ptr(),32,&raw mut count),0); assert_eq!(expected,Ok(count)); same(&out,&got);
                    let normals=[0.3,-1.2,0.5,0.8,0.7,-0.2,0.9,0.4];
                    assert!(q::haar_state(2,&normals[..4],&mut out[..2]).is_ok());
                    assert_eq!(call!(haar_state,2,normals.as_ptr(),4,got.as_mut_ptr(),2),0); same(&out[..2],&got[..2]);
                    assert!(q::haar_unitary(2,&normals,&mut out[..4]).is_ok());
                    assert_eq!(call!(haar_unitary,2,normals.as_ptr(),8,got.as_mut_ptr(),4),0); same(&out[..4],&got[..4]);
                }
                // Given invalid inputs, when called with or without details, then codes and markers agree.
                #[test]
                fn composite_errors() {
                    let m=mixed(); let zero=[C::zero();16]; let a=[C::zero();64]; let b=[C::zero();81];
                    let (mut out,mut work)=([C::zero();16],[C::zero();32]); let mut result:T=7.5; let mut count=99;
                    let (po,pw,pr,pc)=(out.as_mut_ptr(),work.as_mut_ptr(),&raw mut result,&raw mut count);
                    detail!(513,"alpha","must be finite and positive",renyi_entropy,4,-1.0,zero.as_ptr(),16,pw,16,pr);
                    detail!(259,"p","the pointer is null",shannon_entropy,null(),3,pr);
                    detail!(2,"","the trace norm is 0",log_negativity,2,2,zero.as_ptr(),16,pw,32,pr);
                    detail!(1025,"db","da * db must be at most MAX_DIM",kron,8,a.as_ptr(),64,9,b.as_ptr(),81,po,16);
                    detail!(257,"channel","the code is not 0 to 5",qubit_channel_kraus,6,0.3,po,16,pc);
                    assert_eq!(call!(partial_trace,2,2,2,zero.as_ptr(),16,po,4),769);
                    for (codes,len) in [([7;7],1),([0;7],7)] { assert_eq!(call!(pauli_expectation,codes.as_ptr(),len,zero.as_ptr(),16,pr),257); }
                    assert_eq!(call!(qubit_channel_kraus,0,2.0,po,16,pc),513);
                    let r=[0.0,T::NAN,0.0]; assert_eq!(call!(density_from_bloch,r.as_ptr(),po,4),257);
                    let mut rho=m; let rp=rho.as_mut_ptr();
                    assert_eq!(call!(apply_kraus,2,m.as_ptr(),4,rp,4,rp,4,pw,4),1537);
                    assert_eq!(result.to_bits(),T::to_bits(7.5)); assert_eq!(count,99); same(&rho,&m);
                    let mut r=[7.5;3];
                    assert_eq!(call!(bloch_vector,null(),4,r.as_mut_ptr()),259);
                    assert_eq!(r.map(T::to_bits),[T::to_bits(7.5);3]);
                    assert_eq!(call!(bloch_vector,m.as_ptr(),4,null_mut()),771);
                    assert_eq!(call!(bloch_vector,rp,4,rp.cast::<T>()),769); same(&rho,&m);
                    assert_eq!(call!(density_from_bloch,null(),po,4),259);
                    assert_eq!(call!(pauli_expectation,null(),1,zero.as_ptr(),16,pr),259);
                    assert_eq!(call!(qubit_channel_kraus,0,0.3,po,16,null_mut()),1283);
                    assert_eq!(call!(partial_trace,2,2,2,null(),16,po,4),1027);
                }
            }
        };
    }
    composite_suite!(composite_f64, f64, {rm_qinfo_kron => kron, rm_qinfo_partial_trace => partial_trace, rm_qinfo_partial_transpose => partial_transpose, rm_qinfo_negativity => negativity, rm_qinfo_log_negativity => log_negativity, rm_qinfo_shannon_entropy => shannon_entropy, rm_qinfo_von_neumann_entropy => von_neumann_entropy, rm_qinfo_renyi_entropy => renyi_entropy, rm_qinfo_relative_entropy => relative_entropy, rm_qinfo_fidelity => fidelity, rm_qinfo_trace_distance => trace_distance, rm_qinfo_bures_distance => bures_distance, rm_qinfo_concurrence => concurrence, rm_qinfo_entanglement_of_formation => entanglement_of_formation, rm_qinfo_bloch_vector => bloch_vector, rm_qinfo_density_from_bloch => density_from_bloch, rm_qinfo_pauli_expectation => pauli_expectation, rm_qinfo_qubit_channel_kraus => qubit_channel_kraus, rm_qinfo_apply_kraus => apply_kraus, rm_qinfo_depolarize => depolarize, rm_qinfo_choi_from_kraus => choi_from_kraus, rm_qinfo_superoperator_from_kraus => superoperator_from_kraus, rm_qinfo_ptm_from_kraus => ptm_from_kraus, rm_qinfo_kraus_from_choi => kraus_from_choi, rm_qinfo_haar_state => haar_state, rm_qinfo_haar_unitary => haar_unitary});
    composite_suite!(composite_f32, f32, {rm_qinfo_kron_f32 => kron, rm_qinfo_partial_trace_f32 => partial_trace, rm_qinfo_partial_transpose_f32 => partial_transpose, rm_qinfo_negativity_f32 => negativity, rm_qinfo_log_negativity_f32 => log_negativity, rm_qinfo_shannon_entropy_f32 => shannon_entropy, rm_qinfo_von_neumann_entropy_f32 => von_neumann_entropy, rm_qinfo_renyi_entropy_f32 => renyi_entropy, rm_qinfo_relative_entropy_f32 => relative_entropy, rm_qinfo_fidelity_f32 => fidelity, rm_qinfo_trace_distance_f32 => trace_distance, rm_qinfo_bures_distance_f32 => bures_distance, rm_qinfo_concurrence_f32 => concurrence, rm_qinfo_entanglement_of_formation_f32 => entanglement_of_formation, rm_qinfo_bloch_vector_f32 => bloch_vector, rm_qinfo_density_from_bloch_f32 => density_from_bloch, rm_qinfo_pauli_expectation_f32 => pauli_expectation, rm_qinfo_qubit_channel_kraus_f32 => qubit_channel_kraus, rm_qinfo_apply_kraus_f32 => apply_kraus, rm_qinfo_depolarize_f32 => depolarize, rm_qinfo_choi_from_kraus_f32 => choi_from_kraus, rm_qinfo_superoperator_from_kraus_f32 => superoperator_from_kraus, rm_qinfo_ptm_from_kraus_f32 => ptm_from_kraus, rm_qinfo_kraus_from_choi_f32 => kraus_from_choi, rm_qinfo_haar_state_f32 => haar_state, rm_qinfo_haar_unitary_f32 => haar_unitary});
    // Given all 31 core exports, when assigned to C function pointers, then both ABIs compile.
    #[test]
    fn exported_signatures() {
        let _: extern "C" fn(i32) -> i32 = rm_qinfo_error_kind;
        let _: extern "C" fn(i32) -> *const c_char = rm_qinfo_error_kind_name;
        let _: extern "C" fn() -> *const c_char = rm_qinfo_version;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut f64, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_hermitian_eigenvalues;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut f64, usize, *mut Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_hermitian_eigen;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_psd_sqrt;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_density_from_ket;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_purity;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_kron;
        let _: unsafe extern "C" fn(usize, usize, i32, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_partial_trace;
        let _: unsafe extern "C" fn(usize, usize, i32, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_partial_transpose;
        let _: unsafe extern "C" fn(usize, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_negativity;
        let _: unsafe extern "C" fn(usize, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_log_negativity;
        let _: unsafe extern "C" fn(*const f64, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_shannon_entropy;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_von_neumann_entropy;
        let _: unsafe extern "C" fn(usize, f64, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_renyi_entropy;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_relative_entropy;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_fidelity;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_trace_distance;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_bures_distance;
        let _: unsafe extern "C" fn(*const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_concurrence;
        let _: unsafe extern "C" fn(*const Complex<f64>, usize, *mut Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_entanglement_of_formation;
        let _: unsafe extern "C" fn(*const Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_bloch_vector;
        let _: unsafe extern "C" fn(*const f64, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_density_from_bloch;
        let _: unsafe extern "C" fn(*const i32, usize, *const Complex<f64>, usize, *mut f64, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_pauli_expectation;
        let _: unsafe extern "C" fn(i32, f64, *mut Complex<f64>, usize, *mut usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_qubit_channel_kraus;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_apply_kraus;
        let _: unsafe extern "C" fn(usize, f64, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_depolarize;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_choi_from_kraus;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_superoperator_from_kraus;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut f64, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_ptm_from_kraus;
        let _: unsafe extern "C" fn(usize, *const Complex<f64>, usize, *mut Complex<f64>, usize, *mut Complex<f64>, usize, *mut usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_kraus_from_choi;
        let _: unsafe extern "C" fn(usize, *const f64, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_haar_state;
        let _: unsafe extern "C" fn(usize, *const f64, usize, *mut Complex<f64>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_haar_unitary;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut f32, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_hermitian_eigenvalues_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut f32, usize, *mut Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_hermitian_eigen_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_psd_sqrt_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_density_from_ket_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_purity_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_kron_f32;
        let _: unsafe extern "C" fn(usize, usize, i32, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_partial_trace_f32;
        let _: unsafe extern "C" fn(usize, usize, i32, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_partial_transpose_f32;
        let _: unsafe extern "C" fn(usize, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_negativity_f32;
        let _: unsafe extern "C" fn(usize, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_log_negativity_f32;
        let _: unsafe extern "C" fn(*const f32, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_shannon_entropy_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_von_neumann_entropy_f32;
        let _: unsafe extern "C" fn(usize, f32, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_renyi_entropy_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_relative_entropy_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_fidelity_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_trace_distance_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_bures_distance_f32;
        let _: unsafe extern "C" fn(*const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_concurrence_f32;
        let _: unsafe extern "C" fn(*const Complex<f32>, usize, *mut Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_entanglement_of_formation_f32;
        let _: unsafe extern "C" fn(*const Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_bloch_vector_f32;
        let _: unsafe extern "C" fn(*const f32, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_density_from_bloch_f32;
        let _: unsafe extern "C" fn(*const i32, usize, *const Complex<f32>, usize, *mut f32, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_pauli_expectation_f32;
        let _: unsafe extern "C" fn(i32, f32, *mut Complex<f32>, usize, *mut usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_qubit_channel_kraus_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_apply_kraus_f32;
        let _: unsafe extern "C" fn(usize, f32, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_depolarize_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_choi_from_kraus_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_superoperator_from_kraus_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut f32, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_ptm_from_kraus_f32;
        let _: unsafe extern "C" fn(usize, *const Complex<f32>, usize, *mut Complex<f32>, usize, *mut Complex<f32>, usize, *mut usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_kraus_from_choi_f32;
        let _: unsafe extern "C" fn(usize, *const f32, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_haar_state_f32;
        let _: unsafe extern "C" fn(usize, *const f32, usize, *mut Complex<f32>, usize, *mut RmQinfoErrorDetail) -> i32 = rm_qinfo_haar_unitary_f32;
    }
}

#[cfg(test)]
mod mutant_regressions {
    use super::{Complex, Fault, copy_text, esz, precheck};
    use core::ptr::null;

    #[test]
    fn empty_interior_ranges_do_not_overlap() {
        // Given an empty range inside a nonempty range, when checked in either
        // direction, then no overlap is reported; addresses are never dereferenced.
        let names = ["out", "input"];
        for buffers in [
            [("out", 16, 0, 8, true), ("input", 8, 4, 8, false)],
            [("out", 8, 4, 8, true), ("input", 16, 0, 8, false)],
        ] {
            assert!(precheck(&names, &buffers).is_ok());
        }
    }

    #[test]
    fn byte_length_limit_is_inclusive_and_multiplication_is_checked() {
        // Given synthetic buffer lengths, when precheck validates them, then
        // the exact byte limit passes and excessive lengths fail before slicing.
        let limit = isize::MAX.unsigned_abs();
        let names = ["input"];
        assert!(precheck(&names, &[("input", 8, limit, 1, false)]).is_ok());
        for (count, size) in [(limit + 1, 1), (limit, 2), (usize::MAX, 2)] {
            let fault = precheck(&names, &[("input", 8, count, size, false)]).unwrap_err();
            assert_eq!(fault.code, 257);
            assert_eq!(fault.field, "input");
            assert_eq!(fault.reason, "the length is too large");
        }
    }

    #[test]
    fn entry_sizes_match_pointer_types() {
        assert_eq!(esz(null::<Complex<f64>>()), 16);
        assert_eq!(esz(null::<Complex<f32>>()), 8);
        assert_eq!(esz(null::<f64>()), 8);
        assert_eq!(esz(null::<f32>()), 4);
        assert_eq!(esz(null::<usize>()), size_of::<usize>());
    }

    #[test]
    fn copied_text_reserves_exactly_one_nul() {
        assert_eq!(copy_text::<0>("abc"), []);
        assert_eq!(copy_text::<1>("abc"), [0]);
        assert_eq!(copy_text::<4>("abc"), [97, 98, 99, 0]);
        assert_eq!(copy_text::<4>("abcd"), [97, 98, 99, 0]);
        assert_eq!(copy_text::<5>("abc"), [97, 98, 99, 0, 0]);
        assert_eq!(copy_text::<4>(""), [0; 4]);
    }

    #[test]
    fn copied_text_truncates_at_utf8_boundary() {
        let bytes = copy_text::<4>("aéz").map(|c| c.to_ne_bytes()[0]);
        assert_eq!(bytes, [97, 195, 169, 0]);
        assert_eq!(copy_text::<3>("aéz"), [97, 0, 0]);
        assert_eq!(copy_text::<2>("é"), [0, 0]);
    }

    #[test]
    fn detail_text_uses_exact_field_and_reason_capacities() {
        // Given ASCII at, below and above each capacity, the public detail method
        // keeps at most capacity minus one bytes and terminates at the last byte.
        let field = concat!("ffffffffffffffff", "ffffffffffffffff", "f");
        let reason = concat!(
            "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
            "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
            "r"
        );
        for (field_len, reason_len) in [(30, 126), (31, 127), (32, 128), (33, 129)] {
            let detail = Fault {
                code: 769,
                field: field.get(..field_len).unwrap(),
                reason: reason.get(..reason_len).unwrap(),
            }
            .detail();
            let mut expected_field = [0; 32];
            expected_field
                .iter_mut()
                .take(field_len.min(31))
                .for_each(|c| *c = 102);
            let mut expected_reason = [0; 128];
            expected_reason
                .iter_mut()
                .take(reason_len.min(127))
                .for_each(|c| *c = 114);
            assert_eq!(detail.field, expected_field);
            assert_eq!(detail.reason, expected_reason);
            assert_eq!(detail.code, 769);
            assert_eq!(detail.set, 0);
        }
    }

    #[test]
    fn detail_text_preserves_utf8_at_both_capacity_boundaries() {
        // Given a multibyte character crossing either boundary, detail must
        // remove the whole character and NUL-pad the remaining bytes.
        let field = "ffffffffffffffffffffffffffffffé";
        let reason = concat!(
            "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
            "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
            "é"
        );
        let detail = Fault {
            code: 1,
            field,
            reason,
        }
        .detail();
        let mut expected_field = [0; 32];
        expected_field.iter_mut().take(30).for_each(|c| *c = 102);
        let mut expected_reason = [0; 128];
        expected_reason.iter_mut().take(126).for_each(|c| *c = 114);
        assert_eq!(detail.field, expected_field);
        assert_eq!(detail.reason, expected_reason);
    }
}
