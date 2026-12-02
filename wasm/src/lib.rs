//! Numbered WebAssembly calls. One instance per thread; a Rust panic is a trap.

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_qinfo::{self as q, Complex, Float, Subsystem};
    fn flat<T: Float>(a: &[Complex<T>]) -> Vec<f64> { a.iter().flat_map(|z| [z.re.to_f64(), z.im.to_f64()]).collect() }
    fn bits(a: &[f64]) -> Vec<u64> { a.iter().map(|x| x.to_bits()).collect() }
    fn text(a: &[core::ffi::c_char]) -> String { a.iter().take_while(|x| **x != 0).map(|x| char::from(x.to_ne_bytes()[0])).collect() }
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
    #[test] fn valid_f64() { valid::<f64>(); }
    #[test] fn valid_f32() { valid::<f32>(); }
    #[test] fn errors() {
        let mut out = vec![42.0]; let mut d = zero_detail();
        assert_eq!(call::<f64>(4, &[0], &[], &mut out, &mut d), 257);
        let mut direct = zero_detail(); let mut value = 0.0;
        // SAFETY: all pointers refer to live disjoint values; the empty input has length zero.
        unsafe { c::rm_qinfo_purity(0, [].as_ptr(), 0, &mut value, &mut direct); }
        assert_eq!(d, direct); assert_eq!(text(&d.field), "d"); assert!(out.is_empty());
        for (f, ints, reason) in [(31, vec![], "unknown function"), (4, vec![2, 2], "wrong integer count"), (4, vec![-1], "negative dimension"), (14, vec![], "not bound yet")] {
            out.push(1.0); assert_eq!(call::<f64>(f, &ints, &[], &mut out, &mut d), 100);
            assert!(out.is_empty()); assert_eq!(text(&d.reason), reason);
            let mut expected = zero_detail(); expected.code = 100;
            for (o, b) in expected.reason.iter_mut().zip(reason.bytes()) { *o = core::ffi::c_char::from_ne_bytes([b]); }
            assert_eq!(d, expected);
        }
        for f in 14..31 { assert_eq!(call::<f32>(f, &[], &[], &mut out, &mut d), 100); assert_eq!(text(&d.reason), "not bound yet"); }
        assert_eq!(call::<f64>(4, &[65], &[], &mut out, &mut d), 257);
        assert_eq!(call::<f64>(6, &[i32::MAX, i32::MAX, 0], &[], &mut out, &mut d), 257);
    }
    #[test] fn names_and_metadata() {
        let header = include_str!("../../capi/include/ricemath_qinfo.h");
        let names: Vec<_> = header.lines().filter_map(|l| l.strip_prefix("int32_t rm_qinfo_")).filter_map(|l| l.split_once('(').map(|p| p.0)).filter(|s| !s.ends_with("_f32") && !s.starts_with("error_")).collect();
        assert_eq!(FUNCTION_NAMES.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>(), names);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        // SAFETY: the C library returns a static NUL-terminated string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(c::rm_qinfo_version()) }.to_str().unwrap(), q::VERSION);
        assert_eq!(rm_qinfo_wasm_function_count(), 31); assert_eq!(rm_qinfo_wasm_function_name(31), 0);
    }
}
