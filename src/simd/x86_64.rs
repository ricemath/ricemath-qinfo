//! The AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32` in one vector. Each vector lane does
//! the operations of the scalar code in the same order. There is no fused multiply-add and no
//! reordered sum. A group with a bad lane, and the lanes after the last full group, use the
//! scalar lane.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::batch::kernel::{bloch_lane, concurrence_lane, run};
use crate::complex::Complex;
use crate::error::{Error, check_hermitian};
use crate::float::Float;

type Status = [Result<(), Error>];

/// One field of each lane of a group.
fn col<T: Copy + Default, const N: usize>(
    g: &[Complex<T>],
    f: impl Fn(&[Complex<T>]) -> T,
) -> [T; N] {
    let mut a = [T::default(); N];
    for (d, l) in a.iter_mut().zip(g.chunks_exact(4)) {
        *d = f(l);
    }
    a
}

/// Entry `k` of a lane, or zero.
fn at<T: Float>(l: &[Complex<T>], k: usize) -> Complex<T> {
    l.get(k).copied().unwrap_or(Complex::zero())
}

/// Views `s` as a slice of `U`. The caller has checked that `T` and `U` have the same size.
fn cast<T, U>(s: &[T]) -> &[U] {
    // SAFETY: the callers check `size_of::<T>() == size_of::<U>()` and use only `f32`, `f64`
    // and `Complex` (`repr(C)`) of them, so the layout and the alignment are those of `U`.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

/// Views `s` as a mutable slice of `U`. The same rule as for [`cast`].
fn cast_mut<T, U>(s: &mut [T]) -> &mut [U] {
    // SAFETY: as in `cast`; the borrow of `s` is the only access to the memory.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

macro_rules! kernels {
    ($m:ident, $t:ident, $n:expr, $v:ty, $ld:ident, $stv:ident, $add:ident, $sub:ident,
     $mul:ident, $div:ident, $set:ident) => {
        mod $m {
            use super::*;

            const N: usize = $n;
            type V = $v;

            #[target_feature(enable = "avx2")]
            fn ld(a: [$t; N]) -> V {
                // SAFETY: `a` holds `N` values, the width of the vector; the load may be unaligned.
                unsafe { $ld(a.as_ptr()) }
            }

            #[target_feature(enable = "avx2")]
            fn st(v: V) -> [$t; N] {
                let mut a = [0.0; N];
                // SAFETY: `a` holds `N` values, the width of the vector; the store may be unaligned.
                unsafe { $stv(a.as_mut_ptr(), v) };
                a
            }

            /// `(2 re rho_10, 2 im rho_10, re rho_00 - re rho_11)` for `N` valid lanes.
            #[target_feature(enable = "avx2")]
            fn bloch_group(g: &[Complex<$t>]) -> [[$t; N]; 3] {
                let two = $set(2.0);
                let x = $mul(two, ld(col(g, |l| at(l, 2).re)));
                let y = $mul(two, ld(col(g, |l| at(l, 2).im)));
                let z = $sub(ld(col(g, |l| at(l, 0).re)), ld(col(g, |l| at(l, 3).re)));
                [st(x), st(y), st(z)]
            }

            /// `2 |det| / norm` for `N` finite lanes. The norm is the sum in the order of the
            /// scalar code; `hypot` is the scalar `libm` one. It gives `None` for a norm that is
            /// not positive.
            #[target_feature(enable = "avx2")]
            fn concurrence_group(g: &[Complex<$t>]) -> Option<[$t; N]> {
                let re = |k: usize| ld(col(g, |l| at(l, k).re));
                let im = |k: usize| ld(col(g, |l| at(l, k).im));
                let sq = |k: usize| $add($mul(re(k), re(k)), $mul(im(k), im(k)));
                let norm = $add($add($add($add($set(0.0), sq(0)), sq(1)), sq(2)), sq(3));
                let prod = |p: usize, q: usize| {
                    let (pr, pi, qr, qi) = (re(p), im(p), re(q), im(q));
                    (
                        $sub($mul(pr, qr), $mul(pi, qi)),
                        $add($mul(pr, qi), $mul(pi, qr)),
                    )
                };
                let (ar, ai) = prod(0, 3);
                let (br, bi) = prod(1, 2);
                let (dr, di) = (st($sub(ar, br)), st($sub(ai, bi)));
                let mut h = [0.0; N];
                for ((h, r), i) in h.iter_mut().zip(dr).zip(di) {
                    *h = <$t as Float>::hypot(r, i);
                }
                let norm = st(norm);
                if !norm.iter().all(|n| *n > 0.0) {
                    return None;
                }
                Some(st($div($mul($set(2.0), ld(h)), ld(norm))))
            }

            pub(super) fn bloch(rho: &[Complex<$t>], out: &mut [$t], status: &mut Status) {
                let done = status.len() / N * N;
                let (r, rt) = rho.split_at(4 * done);
                let (o, ot) = out.split_at_mut(3 * done);
                let (s, st_) = status.split_at_mut(done);
                let groups = r.chunks_exact(4 * N).zip(o.chunks_exact_mut(3 * N));
                for ((rg, og), sg) in groups.zip(s.chunks_exact_mut(N)) {
                    if rg
                        .chunks_exact(4)
                        .all(|l| check_hermitian("rho", 2, l).is_ok())
                    {
                        // SAFETY: the entry of this module runs only when AVX2 is present.
                        let [x, y, z] = unsafe { bloch_group(rg) };
                        let lanes = og.chunks_exact_mut(3).zip(sg.iter_mut());
                        for (((o, s), x), (y, z)) in lanes.zip(x).zip(y.into_iter().zip(z)) {
                            o.copy_from_slice(&[x, y, z]);
                            *s = Ok(());
                        }
                    } else {
                        run(rg, 4, og, 3, sg, bloch_lane);
                    }
                }
                run(rt, 4, ot, 3, st_, bloch_lane);
            }

            pub(super) fn concurrence(psi: &[Complex<$t>], out: &mut [$t], status: &mut Status) {
                let done = status.len() / N * N;
                let (r, rt) = psi.split_at(4 * done);
                let (o, ot) = out.split_at_mut(done);
                let (s, st_) = status.split_at_mut(done);
                let groups = r.chunks_exact(4 * N).zip(o.chunks_exact_mut(N));
                for ((rg, og), sg) in groups.zip(s.chunks_exact_mut(N)) {
                    let finite = rg.iter().all(|z| z.is_finite());
                    let v = if finite {
                        // SAFETY: the entry of this module runs only when AVX2 is present.
                        unsafe { concurrence_group(rg) }
                    } else {
                        None
                    };
                    if let Some(v) = v {
                        for ((o, s), c) in og.iter_mut().zip(sg.iter_mut()).zip(v) {
                            *o = c;
                            *s = Ok(());
                        }
                    } else {
                        run(rg, 4, og, 1, sg, concurrence_lane);
                    }
                }
                run(rt, 4, ot, 1, st_, concurrence_lane);
            }
        }
    };
}

kernels!(
    k64,
    f64,
    4,
    core::arch::x86_64::__m256d,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_set1_pd
);
kernels!(
    k32,
    f32,
    8,
    core::arch::x86_64::__m256,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_set1_ps
);

/// Runs the kernel `$f` of the precision of `$t`. It gives `false` for another type.
macro_rules! by_type {
    ($t:ty, $a:expr, $o:expr, $s:expr, $f:ident) => {{
        if size_of::<$t>() == 8 && <$t as Float>::MANTISSA_DIGITS == 53 {
            k64::$f(cast($a), cast_mut($o), $s);
            true
        } else if size_of::<$t>() == 4 && <$t as Float>::MANTISSA_DIGITS == 24 {
            k32::$f(cast($a), cast_mut($o), $s);
            true
        } else {
            false
        }
    }};
}

/// The AVX2 kernel of `bloch_vector_batch`. The caller has checked that AVX2 is present.
pub(super) fn bloch<T: Float>(rho: &[Complex<T>], out: &mut [T], status: &mut Status) -> bool {
    by_type!(T, rho, out, status, bloch)
}

/// The AVX2 kernel of `concurrence_pure_batch`. The caller has checked that AVX2 is present.
pub(super) fn concurrence<T: Float>(
    psi: &[Complex<T>],
    out: &mut [T],
    status: &mut Status,
) -> bool {
    by_type!(T, psi, out, status, concurrence)
}
