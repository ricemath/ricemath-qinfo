//! Channel fixture replay (routes O and X) and independent route P properties.
#[cfg(test)]
mod common;

use ricemath_qinfo::channel::{apply_kraus, depolarize, qubit_channel_kraus};
use ricemath_qinfo::{Complex, Error, Float, QubitChannel};

const CHANNELS: [QubitChannel; 6] = [
    QubitChannel::BitFlip,
    QubitChannel::PhaseFlip,
    QubitChannel::BitPhaseFlip,
    QubitChannel::Depolarizing,
    QubitChannel::AmplitudeDamping,
    QubitChannel::PhaseDamping,
];

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let r = common::replay::<T, _>("qubit_channel_kraus", |v, _, a| {
        let mut out = common::zeros(16);
        let count = qubit_channel_kraus(common::qubit_channel(v), a[0], &mut out)?;
        Ok(common::flat(&out[..4 * count]))
    });
    let k = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("apply_kraus", |_, i, a| {
        let d = i[0];
        let (kraus, rho) = common::split(a, a.len().saturating_sub(2 * d * d));
        let mut out = common::zeros(d * d);
        let mut work = common::zeros(d * d);
        apply_kraus(d, &common::cm(kraus), &common::cm(rho), &mut out, &mut work)?;
        Ok(common::flat(&out))
    });
    let a = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("depolarize", |_, i, a| {
        let d = i[0];
        let (p, rho) = common::split(a, 1);
        let mut out = common::zeros(d * d);
        depolarize(d, p[0], &common::cm(rho), &mut out)?;
        Ok(common::flat(&out))
    });
    [k, a, (r.rows, r.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(39, 3), (12, 3), (12, 2)]);
}
#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(39, 3), (12, 3), (12, 2)]);
}

fn near<T: Float>(a: Complex<T>, b: Complex<T>, factor: f64) {
    assert!(common::within(
        (a - b).abs().to_f64(),
        factor * common::eps::<T>()
    ));
}

fn properties<T: Float>() {
    let z = Complex::zero();
    let one = Complex::one();
    let half = Complex::real(T::HALF);
    let off = Complex::new(T::from_f64(0.125), T::from_f64(-0.25));
    let states = [
        [one, z, z, z],
        [half, half, half, half],
        [half, off, off.conj(), half],
    ];
    for channel in CHANNELS {
        for p in [T::ZERO, T::from_f64(0.3), T::ONE] {
            let mut kraus = [z; 16];
            let n = qubit_channel_kraus(channel, p, &mut kraus).unwrap();
            assert_eq!(
                n,
                if channel == QubitChannel::Depolarizing {
                    4
                } else {
                    2
                }
            );
            for i in 0..2 {
                for j in 0..2 {
                    let mut sum = z;
                    for m in 0..n {
                        for k in 0..2 {
                            sum = sum + kraus[4 * m + 2 * k + i].conj() * kraus[4 * m + 2 * k + j];
                        }
                    }
                    near(sum, if i == j { one } else { z }, 16.0);
                }
            }
            for rho in states {
                let mut out = [z; 4];
                let mut work = [z; 4];
                apply_kraus(2, &kraus[..4 * n], &rho, &mut out, &mut work).unwrap();
                near(out[0] + out[3], rho[0] + rho[3], 16.0);
                if channel == QubitChannel::Depolarizing {
                    let mut dep = [z; 4];
                    depolarize(2, p, &rho, &mut dep).unwrap();
                    for (a, b) in out.into_iter().zip(dep) {
                        near(a, b, 64.0);
                    }
                }
                depolarize(2, T::ZERO, &rho, &mut out).unwrap();
                for (a, b) in out.into_iter().zip(rho) {
                    assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
                    assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
                }
            }
            assert!(matches!(
                qubit_channel_kraus(channel, T::from_f64(1.5), &mut kraus),
                Err(Error::InvalidInput { name: "p", .. })
            ));
        }
    }
    let mut out = [z; 4];
    assert!(matches!(
        depolarize(2, T::from_f64(1.5), &states[0], &mut out),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    let rho = [
        Complex::new(0.5_f64, 0.0),
        Complex::new(0.125, -0.25),
        Complex::new(0.125, 0.25),
        Complex::new(0.5, 0.0),
    ];
    let rho32 = rho.map(|z| {
        Complex::new(
            <f32 as Float>::from_f64(z.re),
            <f32 as Float>::from_f64(z.im),
        )
    });
    for channel in CHANNELS {
        for p32 in [0.0_f32, 0.3, 1.0] {
            let p = f64::from(p32);
            let mut k = [Complex::zero(); 16];
            let mut k32 = [Complex::zero(); 16];
            let n = qubit_channel_kraus(channel, p, &mut k).unwrap();
            assert_eq!(qubit_channel_kraus(channel, p32, &mut k32).unwrap(), n);
            let mut a = [Complex::zero(); 4];
            let mut b = [Complex::zero(); 4];
            let mut w = a;
            let mut w32 = b;
            apply_kraus(2, &k[..4 * n], &rho, &mut a, &mut w).unwrap();
            apply_kraus(2, &k32[..4 * n], &rho32, &mut b, &mut w32).unwrap();
            for (x, y) in k.iter().zip(k32).chain(a.iter().zip(b)) {
                assert!(
                    (*x - Complex::new(f64::from(y.re), f64::from(y.im))).abs()
                        <= 64.0 * f64::from(f32::EPSILON)
                );
            }
            depolarize(2, p, &rho, &mut a).unwrap();
            depolarize(2, p32, &rho32, &mut b).unwrap();
            for (x, y) in a.into_iter().zip(b) {
                assert!(
                    (x - Complex::new(f64::from(y.re), f64::from(y.im))).abs()
                        <= 64.0 * f64::from(f32::EPSILON)
                );
            }
        }
    }
}
