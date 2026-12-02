//! Stateless C interface to `ricemath-qinfo`.
//!
//! Every function takes caller memory (pointer and length) and returns an `i32` status code: 0 on
//! success, else `kind + 256 * (k + 1)` (see [`error_code`]). Buffers are caller memory and are
//! passed to the core without a copy; after an error they may hold partial values, as in the Rust
//! API. There is no error record, no thread-local and no allocation. Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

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

/// Status kind: success.
pub const RM_QINFO_OK: i32 = 0;
/// Status kind: an input is not valid (`Error::InvalidInput`).
pub const RM_QINFO_INVALID_INPUT: i32 = 1;
/// Status kind: the value does not exist (`Error::NoValue`).
pub const RM_QINFO_NO_VALUE: i32 = 2;
/// Status kind: a pointer argument is null.
pub const RM_QINFO_NULL_POINTER: i32 = 3;
/// Status kind: the core panicked.
pub const RM_QINFO_PANIC: i32 = 4;
/// Status kind: an error of a kind this library does not know (`Error` is `#[non_exhaustive]`).
pub const RM_QINFO_UNKNOWN_ERROR: i32 = 5;

/// Subsystem code: the first factor.
pub const RM_QINFO_SUBSYSTEM_A: i32 = 0;
/// Subsystem code: the second factor.
pub const RM_QINFO_SUBSYSTEM_B: i32 = 1;
/// Pauli code: identity.
pub const RM_QINFO_PAULI_I: i32 = 0;
/// Pauli code: X.
pub const RM_QINFO_PAULI_X: i32 = 1;
/// Pauli code: Y.
pub const RM_QINFO_PAULI_Y: i32 = 2;
/// Pauli code: Z.
pub const RM_QINFO_PAULI_Z: i32 = 3;
/// Channel code: bit flip.
pub const RM_QINFO_CHANNEL_BIT_FLIP: i32 = 0;
/// Channel code: phase flip.
pub const RM_QINFO_CHANNEL_PHASE_FLIP: i32 = 1;
/// Channel code: bit-phase flip.
pub const RM_QINFO_CHANNEL_BIT_PHASE_FLIP: i32 = 2;
/// Channel code: depolarizing.
pub const RM_QINFO_CHANNEL_DEPOLARIZING: i32 = 3;
/// Channel code: amplitude damping.
pub const RM_QINFO_CHANNEL_AMPLITUDE_DAMPING: i32 = 4;
/// Channel code: phase damping.
pub const RM_QINFO_CHANNEL_PHASE_DAMPING: i32 = 5;
/// The largest dimension of the core.
pub const RM_QINFO_MAX_DIM: usize = ricemath_qinfo::MAX_DIM;

/// The subsystem of a code, or `None` for an unknown code.
#[must_use]
pub fn subsystem_of(code: i32) -> Option<Subsystem> {
    match code {
        RM_QINFO_SUBSYSTEM_A => Some(Subsystem::A),
        RM_QINFO_SUBSYSTEM_B => Some(Subsystem::B),
        _ => None,
    }
}

/// The Pauli operator of a code, or `None` for an unknown code.
#[must_use]
pub fn pauli_of(code: i32) -> Option<Pauli> {
    match code {
        RM_QINFO_PAULI_I => Some(Pauli::I),
        RM_QINFO_PAULI_X => Some(Pauli::X),
        RM_QINFO_PAULI_Y => Some(Pauli::Y),
        RM_QINFO_PAULI_Z => Some(Pauli::Z),
        _ => None,
    }
}

/// The qubit channel of a code, or `None` for an unknown code.
#[must_use]
pub fn channel_of(code: i32) -> Option<QubitChannel> {
    match code {
        RM_QINFO_CHANNEL_BIT_FLIP => Some(QubitChannel::BitFlip),
        RM_QINFO_CHANNEL_PHASE_FLIP => Some(QubitChannel::PhaseFlip),
        RM_QINFO_CHANNEL_BIT_PHASE_FLIP => Some(QubitChannel::BitPhaseFlip),
        RM_QINFO_CHANNEL_DEPOLARIZING => Some(QubitChannel::Depolarizing),
        RM_QINFO_CHANNEL_AMPLITUDE_DAMPING => Some(QubitChannel::AmplitudeDamping),
        RM_QINFO_CHANNEL_PHASE_DAMPING => Some(QubitChannel::PhaseDamping),
        _ => None,
    }
}

/// `kind`, plus `256 * (k + 1)` when `name` is the argument at 0-based position `k` of `inputs`.
fn code_at(kind: i32, inputs: &[&str], name: Option<&str>) -> i32 {
    name.and_then(|n| inputs.iter().position(|x| *x == n))
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|p| p.checked_mul(256))
        .map_or(kind, |offset| kind + offset)
}

/// The status code of an error: `kind + 256 * (k + 1)`, where `k` is the position of the error's
/// input name in `inputs` (the argument names of the C function), or `kind` alone when the error
/// has no name or the name is not an argument.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_QINFO_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_QINFO_NO_VALUE, None),
        _ => (RM_QINFO_UNKNOWN_ERROR, None),
    };
    code_at(kind, inputs, name)
}
/// One buffer for `precheck`: name, address, entry count, entry size in bytes, mutability.
type Buf<'a> = (&'a str, usize, usize, usize, bool);

/// Rules 1 to 3 of every function: null pointers, byte sizes, overlap of mutable buffers.
fn precheck(names: &[&str], bufs: &[Buf<'_>]) -> i32 {
    if let Some(b) = bufs.iter().find(|b| b.1 == 0) {
        return code_at(RM_QINFO_NULL_POINTER, names, Some(b.0));
    }
    let bytes = |b: &Buf<'_>| {
        b.2.checked_mul(b.3)
            .filter(|n| *n <= isize::MAX.unsigned_abs())
    };
    if let Some(b) = bufs.iter().find(|b| bytes(b).is_none()) {
        return code_at(RM_QINFO_INVALID_INPUT, names, Some(b.0));
    }
    for (i, r) in bufs.iter().enumerate().filter(|(_, r)| r.4) {
        let (end, n) = (
            r.1.saturating_add(bytes(r).unwrap_or(0)),
            bytes(r).unwrap_or(0),
        );
        let hit = bufs.iter().enumerate().any(|(j, o)| {
            let m = bytes(o).unwrap_or(0);
            j != i && n > 0 && m > 0 && r.1 < o.1.saturating_add(m) && o.1 < end
        });
        if hit {
            return code_at(RM_QINFO_INVALID_INPUT, names, Some(r.0));
        }
    }
    RM_QINFO_OK
}

/// Rule 5: the core call; a panic gives `RM_QINFO_PANIC` (with `std`; the core does not panic).
fn run<R>(names: &[&str], f: impl FnOnce() -> Result<R, Error>) -> Result<R, i32> {
    #[cfg(feature = "std")]
    let r =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| RM_QINFO_PANIC)?;
    #[cfg(not(feature = "std"))]
    let r = f();
    r.map_err(|e| error_code(&e, names))
}

/// A shared slice of caller memory.
///
/// # Safety
/// `p` must be non-null, aligned and valid for reads of `len` entries, and no mutable access may
/// overlap it for the lifetime `'a`.
unsafe fn view<'a, E>(p: *const E, len: usize) -> &'a [E] {
    // SAFETY: the caller of this function guarantees the pointer and length (see above).
    unsafe { core::slice::from_raw_parts(p, len) }
}

/// A mutable slice of caller memory.
///
/// # Safety
/// `p` must be non-null, aligned and valid for reads and writes of `len` entries, and no other
/// access may overlap it for the lifetime `'a`.
unsafe fn view_mut<'a, E>(p: *mut E, len: usize) -> &'a mut [E] {
    // SAFETY: the caller of this function guarantees the pointer and length (see above).
    unsafe { core::slice::from_raw_parts_mut(p, len) }
}

/// Writes one scalar result.
///
/// # Safety
/// `p` must be non-null, aligned and valid for a write of one `E`.
unsafe fn put<E>(p: *mut E, v: E) {
    // SAFETY: the caller of this function guarantees the pointer (see above).
    unsafe { p.write(v) }
}

/// The size of the entry a pointer points to.
const fn esz<E>(_: *const E) -> usize {
    size_of::<E>()
}

/// The C pointer type of a buffer kind.
macro_rules! kty {
    (cin, $t:ty) => { *const Complex<$t> };
    (cout, $t:ty) => { *mut Complex<$t> };
    (rin, $t:ty) => { *const $t };
    (rout, $t:ty) => { *mut $t };
}
/// The slice of a buffer kind, and whether the kind is mutable.
macro_rules! kview {
    (cin, $a:ident, $l:ident) => {
        view($a, $l)
    };
    (rin, $a:ident, $l:ident) => {
        view($a, $l)
    };
    (cout, $a:ident, $l:ident) => {
        view_mut($a, $l)
    };
    (rout, $a:ident, $l:ident) => {
        view_mut($a, $l)
    };
}
macro_rules! kmut {
    (cin) => {
        false
    };
    (rin) => {
        false
    };
    (cout) => {
        true
    };
    (rout) => {
        true
    };
}

/// One line of `export!` makes the f64 function and the `_f32` function. Argument kinds: `dim`,
/// `cin`, `cout`, `rin`, `rout`; results: `unit`, `value`. A line has the form
/// `export!("<doc>", rm_qinfo_<name>, rm_qinfo_<name>_f32, <module>::<name>, (<kind> <arg> [<len>], ...) -> <result>);`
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
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*] $k:ident $a:ident $l:ident $(, $($rest:tt)*)?) => {
        export!(@go $t, $doc, $n, $m, $f, $res,
            [$($p)* $a: kty!($k, $t), $l: usize,] [$($nm)* stringify!($a), stringify!($l),]
            [$($bf)* (stringify!($a), $a.addr(), $l, esz($a), kmut!($k)),]
            // SAFETY: `precheck` ran first: non-null, byte size within `isize`, no overlap.
            [$($cv)* let $a = unsafe { kview!($k, $a, $l) };] [$($ca)* $a,] $($($rest)*)?);
    };
    (@go $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, $res:ident,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        export!(@fn $t, $doc, $n, $m, $f, $res, [$($p)*] [$($nm)*] [$($bf)*] [$($cv)*] [$($ca)*]);
    };
    (@fn $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, unit,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        #[doc = $doc]
        ///
        /// After an error the output buffers may hold partial values, as in the Rust API.
        ///
        /// # Safety
        /// Each pointer must be null or aligned and valid for its length; mutable buffers must be
        /// writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($p)*) -> i32 {
            let names: &[&str] = &[$($nm)*];
            let code = precheck(names, &[$($bf)*]);
            if code != RM_QINFO_OK {
                return code;
            }
            $($cv)*
            run(names, || ricemath_qinfo::$m::$f::<$t>($($ca)*)).map_or_else(|c| c, |()| RM_QINFO_OK)
        }
    };
    (@fn $t:ty, $doc:literal, $n:ident, $m:ident, $f:ident, value,
     [$($p:tt)*] [$($nm:tt)*] [$($bf:tt)*] [$($cv:tt)*] [$($ca:tt)*]) => {
        #[doc = $doc]
        ///
        /// After an error the output buffers may hold partial values, as in the Rust API; the
        /// scalar `result` is not written.
        ///
        /// # Safety
        /// Each pointer must be null or aligned and valid for its length; mutable buffers must be
        /// writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($p)* result: *mut $t) -> i32 {
            let names: &[&str] = &[$($nm)* "result"];
            let code = precheck(names, &[$($bf)* ("result", result.addr(), 0, 0, false)]);
            if code != RM_QINFO_OK {
                return code;
            }
            $($cv)*
            match run(names, || ricemath_qinfo::$m::$f::<$t>($($ca)*)) {
                Ok(v) => {
                    // SAFETY: `result` is non-null and the caller guarantees it is writable.
                    unsafe { put(result, v) };
                    RM_QINFO_OK
                }
                Err(code) => code,
            }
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
    match code & 255 {
        RM_QINFO_OK => c"ok",
        RM_QINFO_INVALID_INPUT => c"invalid_input",
        RM_QINFO_NO_VALUE => c"no_value",
        RM_QINFO_NULL_POINTER => c"null_pointer",
        RM_QINFO_PANIC => c"panic",
        RM_QINFO_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

const CORE_VERSION: &core::ffi::CStr = c"0.1.0";

/// The version of the core library, a static string.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_qinfo_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}

#[cfg(test)]
mod tests {
    use core::ffi::CStr;
    use core::ptr::{null, null_mut};

    use super::*;
    use ricemath_qinfo::{eigen, state};

    /// Calls a C function with live arrays or with null/short arguments it must reject unread.
    macro_rules! call {
        ($f:expr, $($a:expr),*) => {
            // SAFETY: live arrays with the stated lengths, or arguments rejected before any read.
            unsafe { $f($($a),*) }
        };
    }

    macro_rules! suite {
        ($m:ident, $t:ty, $ev:ident, $ee:ident, $sq:ident, $dk:ident, $pu:ident) => {
            mod $m {
                use super::*;
                type T = $t;
                type C = Complex<T>;

                fn c(re: f32, im: f32) -> C {
                    Complex::new(T::from(re), T::from(im))
                }
                fn same(a: &[C], b: &[C]) {
                    for (x, y) in a.iter().zip(b) {
                        assert_eq!(
                            (x.re.to_bits(), x.im.to_bits()),
                            (y.re.to_bits(), y.im.to_bits())
                        );
                    }
                }
                const H: fn() -> [C; 4] = || [c(2.0, 0.0), c(1.0, -1.0), c(1.0, 1.0), c(3.0, 0.0)];
                const M: fn() -> [C; 4] =
                    || [c(0.75, 0.0), c(0.0, 0.25), c(0.0, -0.25), c(0.25, 0.0)];

                #[test]
                fn bits_equal_core() {
                    let (a, m, k) = (H(), M(), [c(0.6, 0.0), c(0.0, 0.8)]);
                    let (mut v1, mut v2) = ([0.0; 2], [0.0; 2]);
                    let (mut w1, mut w2) = ([C::default(); 8], [C::default(); 8]);
                    let (mut e1, mut e2) = ([C::default(); 4], [C::default(); 4]);
                    assert!(eigen::hermitian_eigenvalues(2, &a, &mut v1, &mut w1[..4]).is_ok());
                    let r = call!(
                        $ev,
                        2,
                        a.as_ptr(),
                        4,
                        v2.as_mut_ptr(),
                        2,
                        w2.as_mut_ptr(),
                        4
                    );
                    assert_eq!((r, v1.map(T::to_bits)), (0, v2.map(T::to_bits)));
                    assert!(eigen::hermitian_eigen(2, &a, &mut v1, &mut e1, &mut w1[..4]).is_ok());
                    let (pv, pe, pw) = (v2.as_mut_ptr(), e2.as_mut_ptr(), w2.as_mut_ptr());
                    assert_eq!(call!($ee, 2, a.as_ptr(), 4, pv, 2, pe, 4, pw, 4), 0);
                    assert_eq!(v1.map(T::to_bits), v2.map(T::to_bits));
                    same(&e1, &e2);
                    assert!(eigen::psd_sqrt(2, &m, &mut e1, &mut w1).is_ok());
                    assert_eq!(
                        call!(
                            $sq,
                            2,
                            m.as_ptr(),
                            4,
                            e2.as_mut_ptr(),
                            4,
                            w2.as_mut_ptr(),
                            8
                        ),
                        0
                    );
                    same(&e1, &e2);
                    assert!(state::density_from_ket(2, &k, &mut e1).is_ok());
                    assert_eq!(call!($dk, 2, k.as_ptr(), 2, e2.as_mut_ptr(), 4), 0);
                    same(&e1, &e2);
                    let (p1, mut p2) = (state::purity(2, &m), 7.5);
                    assert!(p1.is_ok());
                    assert_eq!(call!($pu, 2, m.as_ptr(), 4, &raw mut p2), 0);
                    assert_eq!(p1.map(T::to_bits), Ok(p2.to_bits()));
                }

                #[test]
                fn codes() {
                    let (a, m, mut p) = (H(), M(), 7.5);
                    let rp = &raw mut p;
                    assert_eq!(call!($pu, 0, m.as_ptr(), 4, rp), 257);
                    assert_eq!(call!($pu, 2, m.as_ptr(), 3, rp), 513);
                    let mut bad = m;
                    bad[1] = c(0.0, 0.5);
                    assert_eq!(call!($pu, 2, bad.as_ptr(), 4, rp), 513);
                    assert_eq!(call!($pu, 2, m.as_ptr(), 4, null_mut()), 1027);
                    assert_eq!(call!($pu, 2, null(), 4, rp), 515);
                    assert_eq!(call!($pu, 2, null(), 0, rp), 515);
                    let (mut v, mut w) = ([0.0; 2], [C::default(); 4]);
                    let (pv, pw) = (v.as_mut_ptr(), w.as_mut_ptr());
                    assert_eq!(call!($ev, 2, a.as_ptr(), 4, pv, 2, pw, 3), 1537);
                    assert_eq!(call!($ev, 2, a.as_ptr(), 4, pv, 1, pw, 4), 1025);
                    let mut d = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-1.0, 0.0)];
                    let (mut o, mut w8) = ([C::default(); 4], [C::default(); 8]);
                    let (po, pw8) = (o.as_mut_ptr(), w8.as_mut_ptr());
                    assert_eq!(call!($sq, 2, d.as_ptr(), 4, po, 4, pw8, 8), 513);
                    let k = [c(0.6, 0.0), c(0.0, 0.8)];
                    assert_eq!(call!($dk, 2, k.as_ptr(), 2, po, 3), 1025);
                    assert_eq!(
                        call!($sq, 2, d.as_ptr(), 4, d.as_mut_ptr(), 4, pw8, 8),
                        1025
                    );
                    assert_eq!(p.to_bits(), T::to_bits(7.5));
                }
            }
        };
    }
    suite!(
        f64s,
        f64,
        rm_qinfo_hermitian_eigenvalues,
        rm_qinfo_hermitian_eigen,
        rm_qinfo_psd_sqrt,
        rm_qinfo_density_from_ket,
        rm_qinfo_purity
    );
    suite!(
        f32s,
        f32,
        rm_qinfo_hermitian_eigenvalues_f32,
        rm_qinfo_hermitian_eigen_f32,
        rm_qinfo_psd_sqrt_f32,
        rm_qinfo_density_from_ket_f32,
        rm_qinfo_purity_f32
    );

    #[test]
    fn layout() {
        assert_eq!(size_of::<Complex<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(Complex<f64>, im), 8);
        assert_eq!(size_of::<Complex<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(Complex<f32>, im), 4);
    }

    #[test]
    fn converters() {
        for code in [-1, 99] {
            assert!(subsystem_of(code).is_none() && pauli_of(code).is_none());
            assert!(channel_of(code).is_none());
        }
        assert_eq!(
            (subsystem_of(0), subsystem_of(1)),
            (Some(Subsystem::A), Some(Subsystem::B))
        );
        let p = [Pauli::I, Pauli::X, Pauli::Y, Pauli::Z];
        for (i, want) in (0..).zip(p) {
            assert_eq!(pauli_of(i), Some(want));
        }
        let q = [
            QubitChannel::BitFlip,
            QubitChannel::PhaseFlip,
            QubitChannel::BitPhaseFlip,
            QubitChannel::Depolarizing,
            QubitChannel::AmplitudeDamping,
            QubitChannel::PhaseDamping,
        ];
        for (i, want) in (0..).zip(q) {
            assert_eq!(channel_of(i), Some(want));
        }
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
        let names = [
            "ok",
            "invalid_input",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (i, want) in (0..).zip(names) {
            assert_eq!(text(rm_qinfo_error_kind_name(i)), want);
        }
        assert_eq!(text(rm_qinfo_error_kind_name(99)), "unknown");
        assert_eq!(text(rm_qinfo_version()), ricemath_qinfo::VERSION);
    }
}
