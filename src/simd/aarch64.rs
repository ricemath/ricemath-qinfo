//! NEON lane arithmetic in scalar operation order. No fused multiply-add.

use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
    vsubq_f32, vsubq_f64,
};

use crate::error::{check_hermitian, check_values, finite_result, invalid};
use crate::matrix::{get, get_real, set_real};
use crate::{Complex, Error, Float};

/// Validates a lane before writing its values. Magnitudes use scalar libm.
fn write_lane<T: Float>(
    ket: &[Complex<T>],
    out: &mut [T],
    [x, y, z]: [T; 3],
    stride: usize,
) -> Result<(), Error> {
    if stride == 3 {
        check_hermitian("rho", 2, ket)?;
        for (slot, value) in out.iter_mut().zip([x, y, z]) {
            *slot = value;
        }
    } else {
        check_values("psi", ket, 4)?;
        if z <= T::ZERO {
            return Err(invalid("psi", "norm must be positive"));
        }
        set_real(out, 0, finite_result("psi", T::TWO * x.hypot(y) / z)?);
    }
    Ok(())
}

// Each intrinsic has one unsafe operation. Arrays are copied through unaligned loads/stores.
macro_rules! kernels {
    ($name:ident, $ty:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name<T: Float>(
            input: &[Complex<T>],
            out: &mut [T],
            status: &mut [Result<(), Error>],
            stride: usize,
        ) -> usize {
            let count = status.len() / $n * $n;
            for base in (0..count).step_by($n) {
                let gather = |entry: usize, imag: bool| {
                    let a: [$ty; $n] = core::array::from_fn(|lane| {
                        let z = get(input, 4 * (base + lane) + entry);
                        <$ty as Float>::from_f64(if imag { z.im } else { z.re }.to_f64())
                    });
                    // SAFETY: a holds one full vector; unaligned loads accept its alignment.
                    unsafe { $load(a.as_ptr()) }
                };
                let save = |value| {
                    let mut a = [<$ty as Float>::ZERO; $n];
                    // SAFETY: a has space for one full vector.
                    unsafe { $store(a.as_mut_ptr(), value) };
                    a
                };
                let (a, b, c, d) = (
                    gather(0, false),
                    gather(1, false),
                    gather(2, false),
                    gather(3, false),
                );
                let (ai, bi, ci, di) = (
                    gather(0, true),
                    gather(1, true),
                    gather(2, true),
                    gather(3, true),
                );
                let (x, y, z) = if stride == 3 {
                    ($add(c, c), $add(ci, ci), $sub(a, d))
                } else {
                    let ad = $mul(a, d);
                    let aidi = $mul(ai, di);
                    let bc = $mul(b, c);
                    let bici = $mul(bi, ci);
                    let re1 = $sub(ad, aidi);
                    let re2 = $sub(bc, bici);
                    let re = $sub(re1, re2);
                    let adi = $mul(a, di);
                    let aid = $mul(ai, d);
                    let bci = $mul(b, ci);
                    let bic = $mul(bi, c);
                    let im1 = $add(adi, aid);
                    let im2 = $add(bci, bic);
                    let im = $sub(im1, im2);
                    let zero = [<$ty as Float>::ZERO; $n];
                    // SAFETY: zero holds one full vector.
                    let mut norm = unsafe { $load(zero.as_ptr()) };
                    for (r, i) in [(a, ai), (b, bi), (c, ci), (d, di)] {
                        let rr = $mul(r, r);
                        let ii = $mul(i, i);
                        let sq = $add(rr, ii);
                        norm = $add(norm, sq);
                    }
                    (re, im, norm)
                };
                let (x, y, z) = (save(x), save(y), save(z));
                for lane in 0..$n {
                    let i = base + lane;
                    let ket = input.get(4 * i..4 * i + 4).unwrap_or_default();
                    let (x, y, z) = (
                        T::from_f64(get_real(&x, lane).to_f64()),
                        T::from_f64(get_real(&y, lane).to_f64()),
                        T::from_f64(get_real(&z, lane).to_f64()),
                    );
                    if let Some(s) = status.get_mut(i) {
                        let output = out
                            .get_mut(stride * i..stride * (i + 1))
                            .unwrap_or_default();
                        *s = write_lane(ket, output, [x, y, z], stride);
                    }
                }
            }
            count
        }
    };
}

kernels!(
    run64, f64, 2, vld1q_f64, vst1q_f64, vaddq_f64, vsubq_f64, vmulq_f64
);
kernels!(
    run32, f32, 4, vld1q_f32, vst1q_f32, vaddq_f32, vsubq_f32, vmulq_f32
);

/// Selects the precision. NEON is always present on ARM64. The caller must check slice lengths.
#[target_feature(enable = "neon")]
pub(super) unsafe fn run<T: Float>(
    input: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
    stride: usize,
) -> usize {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: this function requires NEON and forwards the checked slices.
        unsafe { run64(input, out, status, stride) }
    } else {
        // SAFETY: this function requires NEON and forwards the checked slices.
        unsafe { run32(input, out, status, stride) }
    }
}
