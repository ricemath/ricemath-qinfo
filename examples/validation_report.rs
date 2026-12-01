//! Replays all fixture rows through the crate root and prints a deterministic validation report.
use core::error::Error as StdError;
use std::{collections::BTreeMap, fs, io::{self, Write}, path::Path};
use ricemath_qinfo::*;
type Result<T> = core::result::Result<T, Box<dyn StdError>>;
fn invalid() -> Error { Error::InvalidInput { name: "fixture", reason: "malformed fixture" } }
fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2).filter_map(|p| match p { [re, im] => Some(Complex::new(*re, *im)), _ => None }).collect()
}
fn at<T: Copy>(a: &[T], n: usize) -> core::result::Result<T, Error> { a.get(n).copied().ok_or_else(invalid) }
fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
    z.iter().flat_map(|c| [c.re, c.im]).collect()
}
fn split<T>(a: &[T], n: usize) -> (&[T], &[T]) {
    a.split_at(n.min(a.len()))
}
fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); n]
}
fn subsystem(variant: &str) -> core::result::Result<Subsystem, Error> {
    match variant {
        "A" => Ok(Subsystem::A),
        "B" => Ok(Subsystem::B),
        _ => Err(invalid()),
    }
}
fn qubit_channel(variant: &str) -> core::result::Result<QubitChannel, Error> {
    match variant {
        "BitFlip" => Ok(QubitChannel::BitFlip),
        "PhaseFlip" => Ok(QubitChannel::PhaseFlip),
        "BitPhaseFlip" => Ok(QubitChannel::BitPhaseFlip),
        "Depolarizing" => Ok(QubitChannel::Depolarizing),
        "AmplitudeDamping" => Ok(QubitChannel::AmplitudeDamping),
        "PhaseDamping" => Ok(QubitChannel::PhaseDamping),
        _ => Err(invalid()),
    }
}
fn paulis(v: &str) -> core::result::Result<Vec<Pauli>, Error> {
    v.chars().filter(|c| *c != '-').map(|c| match c {
        'I' => Ok(Pauli::I), 'X' => Ok(Pauli::X), 'Y' => Ok(Pauli::Y), 'Z' => Ok(Pauli::Z), _ => Err(invalid()),
    }).collect()
}
fn choi_of<T: Float>(d: usize, k: &[Complex<T>], count: usize) -> core::result::Result<Vec<T>, Error> {
    let mut out = zeros(d*d*d*d);
    choi_from_kraus(d, k.get(..count*d*d).ok_or_else(invalid)?, &mut out)?;
    let mut values = vec![T::from_usize(count)]; values.extend(flat(&out)); Ok(values)
}
fn evaluate_0<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "kron" => (|_: &str, i: &[usize], args: &[T]| {
            let da = at(i, 0)?;
            let db = at(i, 1)?;
            let (a, b) = split(args, 2 * da * da);
            let mut out = zeros((da * db) * (da * db));
            kron(da, &cm(a), db, &cm(b), &mut out)?;
            Ok(flat(&out))
        })(v, i, a),
        "partial_trace" => (|v: &str, i: &[usize], args: &[T]| {
            let da = at(i, 0)?;
            let db = at(i, 1)?;
            let keep = subsystem(v)?;
            let n = match keep {
                Subsystem::A => da,
                Subsystem::B => db,
            };
            let mut out = zeros(n * n);
            partial_trace(da, db, keep, &cm(args), &mut out)?;
            Ok(flat(&out))
        })(v, i, a),
        "partial_transpose" => (|variant: &str, ints: &[usize], args: &[T]| {
        let n = at(ints, 0)? * at(ints, 1)?;
        let mut out = zeros(n * n);
        partial_transpose(
            at(ints, 0)?,
            at(ints, 1)?,
            subsystem(variant)?,
            &cm(args),
            &mut out,
        )?;
        Ok(flat(&out))
    })(v, i, a),
        "negativity" => (|_: &str, ints: &[usize], args: &[T]| {
        let n = at(ints, 0)? * at(ints, 1)?;
        let mut work = zeros(2 * n * n);
        negativity(at(ints, 0)?, at(ints, 1)?, &cm(args), &mut work).map(|x: &str| vec![x])
    })(v, i, a),
        "log_negativity" => (|_: &str, ints: &[usize], args: &[T]| {
        let n = at(ints, 0)? * at(ints, 1)?;
        let mut work = zeros(2 * n * n);
        log_negativity(at(ints, 0)?, at(ints, 1)?, &cm(args), &mut work).map(|x: &str| vec![x])
    })(v, i, a),
        "shannon_entropy" => (|_: &str, _: &[usize], a: &[T]| {
        shannon_entropy(a).map(|x: &str| vec![x])
    })(v, i, a),
        _ => evaluate_1(f, v, i, a),
    }
}
fn evaluate_1<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "von_neumann_entropy" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        von_neumann_entropy(d, &cm(a), &mut zeros(d * d)).map(|x: &str| vec![x])
    })(v, i, a),
        "renyi_entropy" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (alpha, rho) = split(a, 1);
        renyi_entropy(
            d,
            alpha.first().copied().unwrap_or(T::ZERO),
            &cm(rho),
            &mut zeros(d * d),
        )
        .map(|x: &str| vec![x])
    })(v, i, a),
        "relative_entropy" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (rho, sigma) = split(a, 2 * d * d);
        relative_entropy(
            d,
            &cm(rho),
            &cm(sigma),
            &mut zeros(3 * d * d),
        )
        .map(|x: &str| vec![x])
    })(v, i, a),
        "fidelity" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (rho, sigma) = split(a, 2 * d * d);
        let mut work = zeros(4 * d * d);
        let x = fidelity(d, &cm(rho), &cm(sigma), &mut work)?;
        Ok(vec![x])
    })(v, i, a),
        "trace_distance" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (rho, sigma) = split(a, 2 * d * d);
        let mut work = zeros(2 * d * d);
        let x = trace_distance(d, &cm(rho), &cm(sigma), &mut work)?;
        Ok(vec![x])
    })(v, i, a),
        "bures_distance" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (rho, sigma) = split(a, 2 * d * d);
        let mut work = zeros(4 * d * d);
        let x = bures_distance(d, &cm(rho), &cm(sigma), &mut work)?;
        Ok(vec![x])
    })(v, i, a),
        _ => evaluate_2(f, v, i, a),
    }
}
fn evaluate_2<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "concurrence" => (|_: &str, _: &[usize], a: &[T]| {
        concurrence(&cm(a), &mut zeros(64)).map(|x: &str| vec![x])
    })(v, i, a),
        "entanglement_of_formation" => (|_: &str, _: &[usize], a: &[T]| {
        entanglement_of_formation(&cm(a), &mut zeros(64)).map(|x: &str| vec![x])
    })(v, i, a),
        "bloch_vector" => (|_: &str, _: &[usize], args: &[T]| {
        bloch_vector(&cm(args)).map(|r: &str| r.to_vec())
    })(v, i, a),
        "density_from_bloch" => (|_: &str, _: &[usize], args: &[T]| {
        let r = [at(args, 0)?, at(args, 1)?, at(args, 2)?];
        let mut out = zeros(4);
        density_from_bloch(r, &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "pauli_expectation" => (|variant: &str, _: &[usize], args: &[T]| {
        let paulis = paulis(variant)?;
        let x = pauli_expectation(&paulis, &cm(args))?;
        Ok(vec![x])
    })(v, i, a),
        "qubit_channel_kraus" => (|v: &str, _: &[usize], a: &[T]| {
        let mut out = zeros(16);
        let count = qubit_channel_kraus(qubit_channel(v)?, at(a, 0)?, &mut out)?;
        Ok(flat(out.get(..4 * count).ok_or_else(invalid)?))
    })(v, i, a),
        _ => evaluate_3(f, v, i, a),
    }
}
fn evaluate_3<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "apply_kraus" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (kraus, rho) = split(a, a.len().saturating_sub(2 * d * d));
        let mut out = zeros(d * d);
        let mut work = zeros(d * d);
        apply_kraus(d, &cm(kraus), &cm(rho), &mut out, &mut work)?;
        Ok(flat(&out))
    })(v, i, a),
        "depolarize" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let (p, rho) = split(a, 1);
        let mut out = zeros(d * d);
        depolarize(d, at(p, 0)?, &cm(rho), &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "choi_from_kraus" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let mut out = zeros(d * d * d * d);
        choi_from_kraus(d, &cm(a), &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "superoperator_from_kraus" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let mut out = zeros(d * d * d * d);
        superoperator_from_kraus(d, &cm(a), &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "ptm_from_kraus" => (|_: &str, i: &[usize], a: &[T]| {
        let n = at(i, 0)?;
        let d = if n < 8 { 1_usize << n } else { 1 };
        let mut out = vec![T::ZERO; d * d * d * d];
        let mut work = zeros(3 * d * d);
        ptm_from_kraus(n, &cm(a), &mut out, &mut work)?;
        Ok(out)
    })(v, i, a),
        "kraus_from_choi" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let wide = d * d * d * d;
        let mut out = zeros(wide);
        let mut work = zeros(2 * wide);
        let count = kraus_from_choi(d, &cm(a), &mut out, &mut work)?;
        choi_of(d, &out, count)
    })(v, i, a),
        _ => evaluate_4(f, v, i, a),
    }
}
fn evaluate_4<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "haar_state" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let mut out = zeros(d);
        haar_state(d, a, &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "haar_unitary" => (|_: &str, i: &[usize], a: &[T]| {
        let d = at(i, 0)?;
        let mut out = zeros(d * d);
        haar_unitary(d, a, &mut out)?;
        Ok(flat(&out))
    })(v, i, a),
        "hermitian_eigen" | "hermitian_eigenvalues" => {
            let d = at(i, 0)?; let mut out = vec![T::ZERO; d];
            let mut vectors = zeros(d*d); let mut work = zeros(d*d);
            if f == "hermitian_eigen" { hermitian_eigen(d, &cm(a), &mut out, &mut vectors, &mut work)?; }
            else { hermitian_eigenvalues(d, &cm(a), &mut out, &mut work)?; } Ok(out)
        },
        "psd_sqrt" | "density_from_ket" => {
            let d = at(i, 0)?; let mut out = zeros(d*d);
            if f == "psd_sqrt" { psd_sqrt(d, &cm(a), &mut out, &mut zeros(2*d*d))?; }
            else { density_from_ket(d, &cm(a), &mut out)?; } Ok(flat(&out))
        },
        "purity" => purity(at(i, 0)?, &cm(a)).map(|x: &str| vec![x]),

        _ => Err(invalid()),
    }
}
