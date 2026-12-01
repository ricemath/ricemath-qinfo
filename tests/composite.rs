//! Tests of the Kronecker product and the partial trace: replay of every fixture row with
//! the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::composite::{kron, partial_trace};
use ricemath_qinfo::{Complex, Error, Float, Subsystem};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let kron_counts = {
        let r = common::replay::<T, _>("kron", |_, i, args| {
            let da = i[0];
            let db = i[1];
            let (a, b) = common::split(args, 2 * da * da);
            let mut out = common::zeros((da * db) * (da * db));
            kron(da, &common::cm(a), db, &common::cm(b), &mut out)?;
            Ok(common::flat(&out))
        });
        (r.rows, r.error_rows)
    };
    let trace_counts = {
        let r = common::replay::<T, _>("partial_trace", |v, i, args| {
            let da = i[0];
            let db = i[1];
            let keep = common::subsystem(v);
            let n = match keep {
                Subsystem::A => da,
                Subsystem::B => db,
            };
            let mut out = common::zeros(n * n);
            partial_trace(da, db, keep, &common::cm(args), &mut out)?;
            Ok(common::flat(&out))
        });
        (r.rows, r.error_rows)
    };
    [kron_counts, trace_counts]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(9, 3), (21, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(9, 3), (21, 3)]);
}

const REL: f64 = 64.0;

fn eye<T: Float>(d: usize) -> Vec<Complex<T>> {
    let mut m = common::zeros(d * d);
    for i in 0..d {
        m[i * d + i] = Complex::one();
    }
    m
}

fn fill<T: Float>(d: usize, seed: usize) -> Vec<Complex<T>> {
    let mut m = common::zeros(d * d);
    for i in 0..d {
        for j in 0..d {
            let re = T::from_usize(seed + i + 1);
            let im = if i == j {
                T::ZERO
            } else if j > i {
                -T::from_usize(j)
            } else {
                T::from_usize(i)
            };
            m[i * d + j] = Complex::new(re, im);
        }
    }
    m
}

fn trace<T: Float>(d: usize, m: &[Complex<T>]) -> Complex<T> {
    let mut s = Complex::zero();
    for i in 0..d {
        s = s + m[i * d + i];
    }
    s
}

fn mul_scalar<T: Float>(m: &[Complex<T>], s: Complex<T>) -> Vec<Complex<T>> {
    m.iter().map(|z| *z * s).collect()
}

fn assert_rel<T: Float>(got: &[Complex<T>], want: &[Complex<T>]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!(common::close(g.re, w.re, REL), "{g:?} {w:?}");
        assert!(common::close(g.im, w.im, REL), "{g:?} {w:?}");
    }
}

/// Route P: `Tr_B(a ⊗ b) = Tr(b) a` and `Tr_A(a ⊗ b) = Tr(a) b` within `64 eps`.
/// Keeping `A` is the trace over `B`.
fn product_partial_traces<T: Float>() {
    for (da, db) in [(1_usize, 2), (2, 3), (3, 4)] {
        let a = fill::<T>(da, 1);
        let b = fill::<T>(db, 5);
        let n = da * db;
        let mut prod = common::zeros(n * n);
        kron(da, &a, db, &b, &mut prod).unwrap();
        let mut keep_a = common::zeros(da * da);
        let mut keep_b = common::zeros(db * db);
        partial_trace(da, db, Subsystem::A, &prod, &mut keep_a).unwrap();
        partial_trace(da, db, Subsystem::B, &prod, &mut keep_b).unwrap();
        assert_rel(&keep_a, &mul_scalar(&a, trace(db, &b)));
        assert_rel(&keep_b, &mul_scalar(&b, trace(da, &a)));
    }
}

/// Route P: the trace of either partial trace equals the trace of `rho`.
fn partial_trace_preserves_trace<T: Float>() {
    for (da, db) in [(1_usize, 1), (2, 3), (4, 2)] {
        let n = da * db;
        let rho = fill::<T>(n, 2);
        let full = trace(n, &rho);
        let mut keep_a = common::zeros(da * da);
        let mut keep_b = common::zeros(db * db);
        partial_trace(da, db, Subsystem::A, &rho, &mut keep_a).unwrap();
        partial_trace(da, db, Subsystem::B, &rho, &mut keep_b).unwrap();
        assert_rel(&[trace(da, &keep_a)], &[full]);
        assert_rel(&[trace(db, &keep_b)], &[full]);
    }
}

fn product_65_names_db<T: Float>() {
    let (da, db) = (5_usize, 13);
    let a = common::zeros(da * da);
    let b = common::zeros(db * db);
    let mut out = [Complex::<T>::zero(); 1];
    assert!(matches!(
        kron(da, &a, db, &b, &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
    assert!(matches!(
        partial_trace(da, db, Subsystem::A, &[], &mut out),
        Err(Error::InvalidInput { name: "db", .. })
    ));
}

#[test]
fn route_p_f64() {
    product_partial_traces::<f64>();
    partial_trace_preserves_trace::<f64>();
    product_65_names_db::<f64>();
}

#[test]
fn route_p_f32() {
    product_partial_traces::<f32>();
    partial_trace_preserves_trace::<f32>();
    product_65_names_db::<f32>();
}

/// Route P: the Kronecker product of two identities is the identity, compared by bits.
#[test]
fn kron_of_identities_is_the_identity() {
    assert_eye_kron::<f64>();
    assert_eye_kron::<f32>();
}

fn assert_eye_kron<T: Float + BitEq>() {
    for (da, db) in [(1_usize, 1), (2, 3), (8, 8), (64, 1), (1, 64)] {
        let a = eye::<T>(da);
        let b = eye::<T>(db);
        let n = da * db;
        let mut out = common::zeros(n * n);
        kron(da, &a, db, &b, &mut out).unwrap();
        let want = eye::<T>(n);
        for (g, w) in out.iter().zip(&want) {
            assert!(g.re.same_bits(w.re) && g.im.same_bits(w.im));
        }
    }
}

/// Bit equality of one float value (`f32` and `f64` both expose `to_bits`).
trait BitEq: Copy {
    fn same_bits(self, other: Self) -> bool;
}

impl BitEq for f64 {
    fn same_bits(self, other: Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}

impl BitEq for f32 {
    fn same_bits(self, other: Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}

fn assert_f32_near(got: &[Complex<f32>], wide: &[Complex<f64>]) {
    assert_eq!(got.len(), wide.len());
    for (g, w) in got.iter().zip(wide) {
        let re: f32 = Float::from_f64(w.re);
        let im: f32 = Float::from_f64(w.im);
        assert!(common::close(g.re, re, REL), "{g:?} {w:?}");
        assert!(common::close(g.im, im, REL), "{g:?} {w:?}");
    }
}

/// Route P: the `f32` result agrees with `f64` within `64 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    for (da, db) in [(1_usize, 2), (2, 2), (3, 4)] {
        let a64 = fill::<f64>(da, 1);
        let b64 = fill::<f64>(db, 4);
        let a32 = fill::<f32>(da, 1);
        let b32 = fill::<f32>(db, 4);
        let n = da * db;
        let mut k64 = common::zeros(n * n);
        let mut k32 = common::zeros(n * n);
        kron(da, &a64, db, &b64, &mut k64).unwrap();
        kron(da, &a32, db, &b32, &mut k32).unwrap();
        assert_f32_near(&k32, &k64);
        let mut pa64 = common::zeros(da * da);
        let mut pa32 = common::zeros(da * da);
        partial_trace(da, db, Subsystem::A, &k64, &mut pa64).unwrap();
        partial_trace(da, db, Subsystem::A, &k32, &mut pa32).unwrap();
        assert_f32_near(&pa32, &pa64);
        let mut pb64 = common::zeros(db * db);
        let mut pb32 = common::zeros(db * db);
        partial_trace(da, db, Subsystem::B, &k64, &mut pb64).unwrap();
        partial_trace(da, db, Subsystem::B, &k32, &mut pb32).unwrap();
        assert_f32_near(&pb32, &pb64);
    }
}
