//! Tests of the Bloch vector and of Pauli-string expectation values: the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_qinfo::bloch::{bloch_vector, density_from_bloch, pauli_expectation};
use ricemath_qinfo::{Complex, Error, Float, Pauli};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let a = common::replay::<T, _>("bloch_vector", |_, _, args| {
        bloch_vector(&common::cm(args)).map(|r| r.to_vec())
    });
    let b = common::replay::<T, _>("density_from_bloch", |_, _, args| {
        let r = [args[0], args[1], args[2]];
        let mut out = common::zeros(4);
        density_from_bloch(r, &mut out)?;
        Ok(common::flat(&out))
    });
    let c = common::replay::<T, _>("pauli_expectation", |variant, _, args| {
        let paulis = common::paulis(variant);
        let x = pauli_expectation(&paulis, &common::cm(args))?;
        Ok(vec![x])
    });
    [
        (a.rows, a.error_rows),
        (b.rows, b.error_rows),
        (c.rows, c.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(10, 2), (8, 1), (21, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(10, 2), (8, 1), (21, 3)]);
}

fn same_bits<T: Float>(a: T, b: T) -> bool {
    a.to_f64().to_bits() == b.to_f64().to_bits()
}

/// Five Bloch vectors whose entries are dyadic, so both `f32` and `f64` are exact.
fn five_vectors<T: Float>() -> [[T; 3]; 5] {
    [
        [T::ZERO, T::ZERO, T::ONE],
        [T::ZERO, T::ZERO, -T::ONE],
        [T::ONE, T::ZERO, T::ZERO],
        [T::ZERO, T::ONE, T::ZERO],
        [-T::HALF, T::HALF, T::HALF],
    ]
}

fn round_trip<T: Float>() {
    let vectors = five_vectors::<T>();
    assert_eq!(vectors.len(), 5);
    for r in vectors {
        let mut rho = [Complex::<T>::zero(); 4];
        density_from_bloch(r, &mut rho).unwrap();
        let back = bloch_vector(&rho).unwrap();
        for i in 0..3 {
            assert!(same_bits(back[i], r[i]));
        }
    }
}

/// Route P: `bloch_vector` of `density_from_bloch(r)` is `r` for 5 vectors, by bits.
#[test]
fn round_trip_is_the_vector() {
    round_trip::<f64>();
    round_trip::<f32>();
}

fn letters_match<T: Float>() {
    let letters = [Pauli::X, Pauli::Y, Pauli::Z];
    for r in five_vectors::<T>() {
        let mut rho = [Complex::<T>::zero(); 4];
        density_from_bloch(r, &mut rho).unwrap();
        for (i, p) in letters.iter().copied().enumerate() {
            let x = pauli_expectation(&[p], &rho).unwrap();
            assert!(same_bits(x, r[i]));
        }
    }
}

/// Route P: the expectation of a single `X`, `Y` or `Z` is that Bloch component, by bits.
#[test]
fn pauli_letters_match_the_bloch_vector() {
    letters_match::<f64>();
    letters_match::<f32>();
}

fn identity_is_trace<T: Float>(n: usize) {
    let d = 1_usize << n;
    let mut rho = vec![Complex::<T>::zero(); d * d];
    rho[0] = Complex::real(T::HALF);
    let last = (d - 1) * d + (d - 1);
    rho[last] = Complex::real(T::HALF);
    if d >= 2 {
        let off = T::from_f64(0.125);
        rho[1] = Complex::new(off, -off);
        rho[d] = Complex::new(off, off);
    }
    let paulis = vec![Pauli::I; n];
    let got = pauli_expectation(&paulis, &rho).unwrap();
    let mut tr = T::ZERO;
    for i in 0..d {
        tr = tr + rho[i * d + i].re;
    }
    assert!(same_bits(got, tr), "n={n}");
}

/// Route P: the expectation of `I`, `II`, `III` and `IIIIII` is the trace, by bits.
#[test]
fn identity_string_is_the_trace() {
    for n in [1_usize, 2, 3, 6] {
        identity_is_trace::<f64>(n);
        identity_is_trace::<f32>(n);
    }
}

/// `|Phi+><Phi+| = (|00> + |11>)(<00| + <11|) / 2`.
fn bell<T: Float>() -> [Complex<T>; 16] {
    let mut rho = [Complex::<T>::zero(); 16];
    rho[0] = Complex::real(T::HALF);
    rho[3] = Complex::real(T::HALF);
    rho[12] = Complex::real(T::HALF);
    rho[15] = Complex::real(T::HALF);
    rho
}

/// Route P: on the Bell state, `XX` is 1, `YY` is -1 and `ZZ` is 1, by bits.
#[test]
fn bell_state_correlations() {
    bell_state::<f64>();
    bell_state::<f32>();
}

fn bell_state<T: Float>() {
    let rho = bell::<T>();
    let xx = pauli_expectation(&[Pauli::X, Pauli::X], &rho).unwrap();
    let yy = pauli_expectation(&[Pauli::Y, Pauli::Y], &rho).unwrap();
    let zz = pauli_expectation(&[Pauli::Z, Pauli::Z], &rho).unwrap();
    assert!(same_bits(xx, T::ONE));
    assert!(same_bits(yy, -T::ONE));
    assert!(same_bits(zz, T::ONE));
}

/// Route P: seven Pauli entries are `InvalidInput` named `paulis`.
#[test]
fn seven_paulis_are_invalid() {
    let rho = [
        Complex::new(1.0_f64, 0.0),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    let seven = [Pauli::Z; 7];
    assert!(matches!(
        pauli_expectation(&seven, &rho),
        Err(Error::InvalidInput { name: "paulis", .. })
    ));
}

fn narrow(v: f64) -> (f64, f32) {
    let x: f32 = Float::from_f64(v);
    (x.to_f64(), x)
}

/// Route P: the same `f32` inputs in `f32` and in `f64` agree within `16 eps` of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let parts = [narrow(1.0 / 10.0), narrow(-1.0 / 5.0), narrow(3.0 / 10.0)];
    let r64 = [parts[0].0, parts[1].0, parts[2].0];
    let r32 = [parts[0].1, parts[1].1, parts[2].1];
    let mut rho64 = [Complex::zero(); 4];
    let mut rho32 = [Complex::<f32>::zero(); 4];
    density_from_bloch(r64, &mut rho64).unwrap();
    density_from_bloch(r32, &mut rho32).unwrap();
    for (a, b) in rho32.iter().zip(&rho64) {
        assert!(common::close(a.re, Float::from_f64(b.re), 16.0));
        assert!(common::close(a.im, Float::from_f64(b.im), 16.0));
    }
    let back64 = bloch_vector(&rho64).unwrap();
    let back32 = bloch_vector(&rho32).unwrap();
    for i in 0..3 {
        assert!(
            common::close(back32[i], Float::from_f64(back64[i]), 16.0),
            "{i}"
        );
    }
    for p in [Pauli::X, Pauli::Y, Pauli::Z] {
        let e64 = pauli_expectation(&[p], &rho64).unwrap();
        let e32 = pauli_expectation(&[p], &rho32).unwrap();
        assert!(common::close(e32, Float::from_f64(e64), 16.0));
    }
    let (m64, m32) = two_qubit();
    for word in [
        [Pauli::I, Pauli::I],
        [Pauli::X, Pauli::X],
        [Pauli::Y, Pauli::Z],
        [Pauli::Z, Pauli::Z],
    ] {
        let e64 = pauli_expectation(&word, &m64).unwrap();
        let e32 = pauli_expectation(&word, &m32).unwrap();
        assert!(common::close(e32, Float::from_f64(e64), 16.0));
    }
}

/// A Hermitian two-qubit matrix whose entries are `f32` values, in both types.
fn two_qubit() -> ([Complex<f64>; 16], [Complex<f32>; 16]) {
    let mut wide = [Complex::<f64>::zero(); 16];
    let mut narrow_m = [Complex::<f32>::zero(); 16];
    let put =
        |wide: &mut [Complex<f64>], narrow_m: &mut [Complex<f32>], i: usize, re: f64, im: f64| {
            let (re64, re32) = narrow(re);
            let (im64, im32) = narrow(im);
            wide[i] = Complex::new(re64, im64);
            narrow_m[i] = Complex::new(re32, im32);
        };
    put(&mut wide, &mut narrow_m, 0, 0.25, 0.0);
    put(&mut wide, &mut narrow_m, 5, 0.25, 0.0);
    put(&mut wide, &mut narrow_m, 10, 0.25, 0.0);
    put(&mut wide, &mut narrow_m, 15, 0.25, 0.0);
    put(&mut wide, &mut narrow_m, 1, 1.0 / 16.0, -1.0 / 32.0);
    put(&mut wide, &mut narrow_m, 4, 1.0 / 16.0, 1.0 / 32.0);
    put(&mut wide, &mut narrow_m, 3, -1.0 / 8.0, 1.0 / 16.0);
    put(&mut wide, &mut narrow_m, 12, -1.0 / 8.0, -1.0 / 16.0);
    (wide, narrow_m)
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_name_the_first_bad_argument() {
    let mut out = [Complex::<f64>::zero(); 4];
    assert!(matches!(
        density_from_bloch([0.0, f64::NAN, 0.0], &mut out),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        density_from_bloch([f64::INFINITY, 0.0, 0.0], &mut [Complex::zero(); 1]),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        density_from_bloch([0.0, 0.0, 0.0], &mut [Complex::zero(); 3]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let rho = [
        Complex::new(1.0_f64, 0.0),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    assert!(matches!(
        bloch_vector(&rho[..3]),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let empty: [Pauli; 0] = [];
    assert!(matches!(
        pauli_expectation(&empty, &rho),
        Err(Error::InvalidInput { name: "paulis", .. })
    ));
    let nan = [Complex::new(f64::NAN, 0.0); 4];
    assert!(matches!(
        pauli_expectation(&[Pauli::Z], &nan),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
}
