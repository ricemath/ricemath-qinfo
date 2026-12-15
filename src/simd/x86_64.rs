//! AVX2 lane arithmetic in scalar operation order. No fused multiply-add.

use core::arch::x86_64::*;

use crate::error::{check_hermitian, check_values, invalid};
use crate::matrix::{get, get_real, set_real};
use crate::{Complex, Error, Float};

            macro_rules! v {
                ($op:ident($($arg:expr),*)) => {{
                    // SAFETY: the enclosing function requires AVX2. Pointer arguments
                    // refer to local arrays of exactly one full vector.
                    unsafe { $op($($arg),*) }
                }};
            }

// Each intrinsic has one unsafe operation. Arrays are copied through unaligned loads/stores.
macro_rules! kernels {
    ($name:ident, $ty:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(
            input: &[Complex<T>], out: &mut [T],
            status: &mut [Result<(), Error>], stride: usize,
        ) -> usize {
            let count = status.len() / $n * $n;
            for base in (0..count).step_by($n) {
                let gather = |entry: usize, imag: bool| {
                    let a: [$ty; $n] = core::array::from_fn(|lane| {
                        let z = get(input, 4 * (base + lane) + entry);
                        <$ty as Float>::from_f64(if imag { z.im } else { z.re }.to_f64())
                    });
                    v!($load(a.as_ptr()))
                };
                let save = |value| {
                    let mut a = [0.0 as $ty; $n];
                    v!($store(a.as_mut_ptr(), value));
                    a
                };
                let (a, b, c, d) = (gather(0, false), gather(1, false),
                                   gather(2, false), gather(3, false));
                let (ai, bi, ci, di) = (gather(0, true), gather(1, true),
                                       gather(2, true), gather(3, true));
                let (x, y, z) = if stride == 3 {
                    (v!($add(c, c)), v!($add(ci, ci)), v!($sub(a, d)))
                } else {
                    let ad = v!($mul(a, d));
                    let aidi = v!($mul(ai, di));
                    let bc = v!($mul(b, c));
                    let bici = v!($mul(bi, ci));
                    let re1 = v!($sub(ad, aidi));
                    let re2 = v!($sub(bc, bici));
                    let re = v!($sub(re1, re2));
                    let adi = v!($mul(a, di));
                    let aid = v!($mul(ai, d));
                    let bci = v!($mul(b, ci));
                    let bic = v!($mul(bi, c));
                    let im1 = v!($add(adi, aid));
                    let im2 = v!($add(bci, bic));
                    let im = v!($sub(im1, im2));
                    let zero = [0.0 as $ty; $n];
                    let mut norm = v!($load(zero.as_ptr()));
                    for (r, i) in [(a, ai), (b, bi), (c, ci), (d, di)] {
                        let rr = v!($mul(r, r));
                        let ii = v!($mul(i, i));
                        let sq = v!($add(rr, ii));
                        norm = v!($add(norm, sq));
                    }
                    (re, im, norm)
                };
                let (x, y, z) = (save(x), save(y), save(z));
                for lane in 0..$n {
                    let i = base + lane;
                    let ket = input.get(4 * i..4 * i + 4).unwrap_or_default();
                    let (x, y, z) = (T::from_f64(get_real(&x, lane).to_f64()),
                        T::from_f64(get_real(&y, lane).to_f64()),
                        T::from_f64(get_real(&z, lane).to_f64()));
                    let result = if stride == 3 {
                        check_hermitian("rho", 2, ket)
                    } else {
                        check_values("psi", ket, 4).and_then(|()| {
                            if z <= T::ZERO { Err(invalid("psi", "norm must be positive")) }
                            else { Ok(()) }
                        })
                    };
                    if result.is_ok() {
                        if stride == 3 {
                            for (j, value) in [x, y, z].into_iter().enumerate() {
                                set_real(out, 3 * i + j, value);
                            }
                        } else {
                            set_real(out, i, T::TWO * x.hypot(y) / z);
                        }
                    }
                    if let Some(s) = status.get_mut(i) { *s = result; }
                }
            }
            count
        }
    };
}

kernels!(run64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd,
         _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd);
kernels!(run32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps,
         _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps);

/// Selects the precision. The caller must check AVX2 and the slice lengths.
#[target_feature(enable = "avx2")]
pub(super) unsafe fn run<T: Float>(
    input: &[Complex<T>], out: &mut [T],
    status: &mut [Result<(), Error>], stride: usize,
) -> usize {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: this function requires AVX2 and forwards the checked slices.
        unsafe { run64(input, out, status, stride) }
    } else {
        // SAFETY: this function requires AVX2 and forwards the checked slices.
        unsafe { run32(input, out, status, stride) }
    }
}
