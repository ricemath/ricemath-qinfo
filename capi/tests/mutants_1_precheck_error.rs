//! Tests that kill mutants of the buffer precheck and the status-code helpers.
use core::ffi::CStr;
use ricemath_qinfo::Complex;
use ricemath_qinfo_capi::{self as c, RmQinfoErrorDetail};

fn zero_detail() -> RmQinfoErrorDetail {
    RmQinfoErrorDetail {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn text(a: &[core::ffi::c_char]) -> String {
    // SAFETY: the detail text is NUL-terminated by the library; the zeroed array has a NUL.
    unsafe { CStr::from_ptr(a.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn kind_is_code_masked_to_low_byte() {
    for (code, kind) in [
        (0, 0),
        (1, 1),
        (5, 5),
        (256 + 3, 3),
        (3 * 256 + 2, 2),
        (255, 255),
        (-1, 255),
        (256, 0),
    ] {
        assert_eq!(c::rm_qinfo_error_kind(code), kind, "code {code}");
    }
}

#[test]
fn kind_names_are_exact() {
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    let consts = [
        c::RM_QINFO_OK,
        c::RM_QINFO_INVALID_INPUT,
        c::RM_QINFO_NO_VALUE,
        c::RM_QINFO_NULL_POINTER,
        c::RM_QINFO_PANIC,
        c::RM_QINFO_UNKNOWN_ERROR,
    ];
    for (i, name) in names.iter().enumerate() {
        let k = i32::try_from(i).unwrap();
        assert_eq!(consts[i], k);
        for code in [k, k + 256, k + 7 * 256] {
            // SAFETY: the function returns a static NUL-terminated string.
            let s = unsafe { CStr::from_ptr(c::rm_qinfo_error_kind_name(code)) };
            assert_eq!(s.to_str().unwrap(), *name, "code {code}");
        }
    }
    for code in [6, 255, -1, 256 + 6] {
        // SAFETY: the function returns a static NUL-terminated string.
        let s = unsafe { CStr::from_ptr(c::rm_qinfo_error_kind_name(code)) };
        assert_eq!(s.to_str().unwrap(), "unknown", "code {code}");
    }
}

/// A zero-length mutable `out` whose address lies inside `rho` is not an overlap.
#[test]
fn zero_length_out_inside_other_buffer_is_no_overlap() {
    let rho = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = zero_detail();
    // SAFETY: the pointers are non-null; `out_len` is 0 so nothing is written through `out`.
    let code = unsafe {
        c::rm_qinfo_realign(
            2,
            2,
            rho.as_ptr(),
            16,
            rho.as_ptr().wrapping_add(4).cast_mut(),
            0,
            &raw mut d,
        )
    };
    assert_ne!(code, 0);
    assert_ne!(text(&d.reason), "the buffer overlaps another buffer");
}

/// A zero-length other buffer whose address lies inside the mutable `out` is not an overlap.
#[test]
fn zero_length_input_inside_out_is_no_overlap() {
    let mut out = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = zero_detail();
    let rho = out.as_ptr().wrapping_add(4);
    // SAFETY: the pointers are non-null; `rho_len` is 0 so nothing is read through `rho`.
    let code = unsafe { c::rm_qinfo_realign(2, 2, rho, 0, out.as_mut_ptr(), 16, &raw mut d) };
    assert_ne!(code, 0);
    assert_ne!(text(&d.reason), "the buffer overlaps another buffer");
}

/// A real overlap is still found.
#[test]
fn real_overlap_is_found() {
    let mut buf = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = zero_detail();
    let p = buf.as_mut_ptr();
    // SAFETY: the precheck rejects the call before any access.
    let code = unsafe { c::rm_qinfo_realign(2, 2, p, 16, p, 16, &raw mut d) };
    assert_eq!(c::rm_qinfo_error_kind(code), c::RM_QINFO_INVALID_INPUT);
    assert_eq!(text(&d.reason), "the buffer overlaps another buffer");
    assert_eq!(text(&d.field), "out");
}

/// The byte size uses the real entry size: 16 bytes for a complex f64, 8 for a complex f32.
#[test]
fn length_check_uses_entry_size() {
    let one = [Complex::new(0.0_f64, 0.0); 1];
    let mut r = 0.0_f64;
    let mut d = zero_detail();
    let len = usize::try_from(isize::MAX).unwrap() / 16 + 1;
    // SAFETY: the precheck rejects the length before any access.
    let code = unsafe {
        c::rm_qinfo_hilbert_schmidt_distance(
            1,
            one.as_ptr(),
            len,
            one.as_ptr(),
            1,
            &raw mut r,
            &raw mut d,
        )
    };
    assert_eq!(c::rm_qinfo_error_kind(code), c::RM_QINFO_INVALID_INPUT);
    assert_eq!(text(&d.reason), "the length is too large");
    assert_eq!(text(&d.field), "rho");

    let one32 = [Complex::new(0.0_f32, 0.0); 1];
    let mut r32 = 0.0_f32;
    let len32 = usize::try_from(isize::MAX).unwrap() / 8 + 1;
    let mut d = zero_detail();
    // SAFETY: the precheck rejects the length before any access.
    let code = unsafe {
        c::rm_qinfo_hilbert_schmidt_distance_f32(
            1,
            one32.as_ptr(),
            1,
            one32.as_ptr(),
            len32,
            &raw mut r32,
            &raw mut d,
        )
    };
    assert_eq!(c::rm_qinfo_error_kind(code), c::RM_QINFO_INVALID_INPUT);
    assert_eq!(text(&d.reason), "the length is too large");
    assert_eq!(text(&d.field), "sigma");
}

/// Copied text is NUL-terminated after the field name.
#[test]
fn detail_text_is_nul_terminated() {
    let mut d = zero_detail();
    let mut r = 0.0_f64;
    // SAFETY: a null pointer is rejected by the precheck before any access.
    let code = unsafe {
        c::rm_qinfo_hilbert_schmidt_distance(
            1,
            core::ptr::null(),
            1,
            core::ptr::null(),
            1,
            &raw mut r,
            &raw mut d,
        )
    };
    assert_eq!(code, c::RM_QINFO_NULL_POINTER + 256 * 2);
    assert_eq!(d.code, code);
    assert_eq!(text(&d.field), "rho");
    assert_eq!(d.field[3], 0);
    assert_eq!(text(&d.reason), "the pointer is null");
    assert_eq!(d.reason[19], 0);
}
