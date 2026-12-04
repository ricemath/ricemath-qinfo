//! Tests that kill mutants of the buffer precheck and the status-code helpers.
#![cfg(test)]
use core::ffi::CStr;
use ricemath_qinfo::{Complex, Error, ppt};
use ricemath_qinfo_capi::{self as c, RmQinfoErrorDetail};

fn sentinel_detail() -> RmQinfoErrorDetail {
    RmQinfoErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: f64::NAN,
        found_value: f64::NAN,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn text(a: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = a.iter().map(|c| c.to_ne_bytes()[0]).collect();
    CStr::from_bytes_until_nul(&bytes)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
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
            assert_eq!(c::rm_qinfo_error_kind(code), k);
            let pointer = c::rm_qinfo_error_kind_name(code);
            assert!(!pointer.is_null());
            // SAFETY: the function returns a static NUL-terminated string.
            let s = unsafe { CStr::from_ptr(pointer) };
            assert_eq!(s.to_str().unwrap(), *name, "code {code}");
        }
    }
    for code in [6, 255, -1, 256 + 6] {
        let pointer = c::rm_qinfo_error_kind_name(code);
        assert!(!pointer.is_null());
        // SAFETY: the function returns a static NUL-terminated string.
        let s = unsafe { CStr::from_ptr(pointer) };
        assert_eq!(s.to_str().unwrap(), "unknown", "code {code}");
    }
}

/// A zero-length mutable `out` whose address lies inside `rho` is not an overlap.
#[test]
fn zero_length_out_inside_other_buffer_is_no_overlap() {
    let rho = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = sentinel_detail();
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
    let error = ppt::realign(2, 2, &rho, &mut []).unwrap_err();
    check_core_error(code, &d, &error, 4);
}

/// A zero-length other buffer whose address lies inside the mutable `out` is not an overlap.
#[test]
fn zero_length_input_inside_out_is_no_overlap() {
    let mut out = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = sentinel_detail();
    let rho = out.as_ptr().wrapping_add(4);
    // SAFETY: the pointers are non-null; `rho_len` is 0 so nothing is read through `rho`.
    let code = unsafe { c::rm_qinfo_realign(2, 2, rho, 0, out.as_mut_ptr(), 16, &raw mut d) };
    let error = ppt::realign(2, 2, &[], &mut out).unwrap_err();
    check_core_error(code, &d, &error, 2);
    assert!(
        out.iter()
            .all(|z| z.re.to_bits() == 0 && z.im.to_bits() == 0)
    );
}

/// Empty slices have the same overlap semantics in the f32 exports.
#[test]
fn zero_length_f32_buffers_preserve_output_bits() {
    let mut storage = [Complex::new(0.25_f32, 0.0); 16];
    let before = storage.map(|z| (z.re.to_bits(), z.im.to_bits()));
    let pointer = storage.as_mut_ptr();
    for (input_len, output_len, argument) in [(16, 0, 4), (0, 16, 2)] {
        let mut detail = sentinel_detail();
        let (input, output) = if input_len == 0 {
            (pointer.wrapping_add(4).cast_const(), pointer)
        } else {
            (pointer.cast_const(), pointer.wrapping_add(4))
        };
        // SAFETY: both pointers are aligned and live; one slice is empty, so the slices do not overlap.
        let code = unsafe {
            c::rm_qinfo_realign_f32(2, 2, input, input_len, output, output_len, &raw mut detail)
        };
        let mut core_out = [Complex::zero(); 16];
        let error =
            ppt::realign(2, 2, &storage[..input_len], &mut core_out[..output_len]).unwrap_err();
        check_core_error(code, &detail, &error, argument);
        assert_eq!(storage.map(|z| (z.re.to_bits(), z.im.to_bits())), before);
    }
}

/// A real overlap is still found.
#[test]
fn real_overlap_is_found() {
    let mut buf = [Complex::new(0.0_f64, 0.0); 16];
    let mut d = sentinel_detail();
    let p = buf.as_mut_ptr();
    // SAFETY: the precheck rejects the call before any access.
    let code = unsafe { c::rm_qinfo_realign(2, 2, p, 16, p, 16, &raw mut d) };
    check_detail(code, &d, 1281, "out", "the buffer overlaps another buffer");
    assert!(
        buf.iter()
            .all(|z| z.re.to_bits() == 0 && z.im.to_bits() == 0)
    );
}

/// Copied text is NUL-terminated after the field name.
#[test]
fn detail_text_is_nul_terminated() {
    let mut d = sentinel_detail();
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
    check_detail(code, &d, 515, "rho", "the pointer is null");
    assert_eq!(r.to_bits(), 0);
    assert_eq!(d.field[3], 0);
    assert_eq!(text(&d.reason), "the pointer is null");
    assert_eq!(d.reason[19], 0);
}

fn check_detail(code: i32, d: &RmQinfoErrorDetail, expected: i32, field: &str, reason: &str) {
    assert_eq!(code, expected);
    assert_eq!(d.code, code);
    assert_eq!(c::rm_qinfo_error_kind(code), expected & 255);
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert_eq!(text(&d.field), field);
    assert_eq!(text(&d.reason), reason);
    assert!(d.field.iter().skip(field.len()).all(|byte| *byte == 0));
    assert!(d.reason.iter().skip(reason.len()).all(|byte| *byte == 0));
}

fn check_core_error(code: i32, d: &RmQinfoErrorDetail, error: &Error, argument: i32) {
    match error {
        Error::InvalidInput { name, reason } => {
            check_detail(code, d, 1 + 256 * (argument + 1), name, reason);
        }
        other => panic!("unexpected core error: {other}"),
    }
}

#[test]
fn adjacent_buffers_match_core_output_bits() {
    let mut buffers = [Complex::new(0.25_f64, 0.0); 2];
    let (rho, out) = buffers.split_at_mut(1);
    let mut expected = [Complex::zero(); 1];
    ppt::realign(1, 1, rho, &mut expected).unwrap();
    let mut d = sentinel_detail();
    // SAFETY: the adjacent input and output slices are live and disjoint.
    let code =
        unsafe { c::rm_qinfo_realign(1, 1, rho.as_ptr(), 1, out.as_mut_ptr(), 1, &raw mut d) };
    check_detail(code, &d, 0, "", "");
    assert_eq!(out[0].re.to_bits(), expected[0].re.to_bits());
    assert_eq!(out[0].im.to_bits(), expected[0].im.to_bits());
}
