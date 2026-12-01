//! Replays all fixture rows through the crate root and prints a deterministic validation report.
use core::error::Error as StdError;
use ricemath_qinfo as q;
use ricemath_qinfo::{Complex, Error, Float, Pauli, QubitChannel, Subsystem};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};
type Result<T> = core::result::Result<T, Box<dyn StdError>>;
fn invalid() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "malformed fixture",
    }
}
fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .filter_map(|p| match p {
            [re, im] => Some(Complex::new(*re, *im)),
            _ => None,
        })
        .collect()
}
fn at<T: Copy>(a: &[T], n: usize) -> core::result::Result<T, Error> {
    a.get(n).copied().ok_or_else(invalid)
}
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
    v.chars()
        .filter(|c| *c != '-')
        .map(|c| match c {
            'I' => Ok(Pauli::I),
            'X' => Ok(Pauli::X),
            'Y' => Ok(Pauli::Y),
            'Z' => Ok(Pauli::Z),
            _ => Err(invalid()),
        })
        .collect()
}
fn choi_of<T: Float>(
    d: usize,
    k: &[Complex<T>],
    count: usize,
) -> core::result::Result<Vec<T>, Error> {
    let mut out = zeros(d * d * d * d);
    q::choi_from_kraus(d, k.get(..count * d * d).ok_or_else(invalid)?, &mut out)?;
    let mut values = vec![T::from_usize(count)];
    values.extend(flat(&out));
    Ok(values)
}
// Each adapter uses the same argument split and output convention as its module replay test.
macro_rules! output {
    ($n:expr, $out:ident, $call:expr) => {{
        let mut $out = zeros($n);
        $call?;
        Ok(flat(&$out))
    }};
}
fn evaluate_0<T: Float>(
    f: &str,
    v: &str,
    i: &[usize],
    a: &[T],
) -> core::result::Result<Vec<T>, Error> {
    let d = i.first().copied().unwrap_or(0);
    let db = i.get(1).copied().unwrap_or(0);
    let n = d * db;
    let m = cm(a);
    match f {
        "kron" => {
            let (a, b) = split(a, 2 * d * d);
            output!(n * n, out, q::kron(d, &cm(a), db, &cm(b), &mut out))
        }
        "partial_trace" => {
            let keep = subsystem(v)?;
            let k = if keep == Subsystem::A { d } else { db };
            output!(k * k, out, q::partial_trace(d, db, keep, &m, &mut out))
        }
        "partial_transpose" => output!(
            n * n,
            out,
            q::partial_transpose(d, db, subsystem(v)?, &m, &mut out)
        ),
        "negativity" => q::negativity(d, db, &m, &mut zeros(2 * n * n)).map(|x| vec![x]),
        "log_negativity" => q::log_negativity(d, db, &m, &mut zeros(2 * n * n)).map(|x| vec![x]),
        "shannon_entropy" => q::shannon_entropy(a).map(|x| vec![x]),
        "concurrence" => q::concurrence(&m, &mut zeros(64)).map(|x| vec![x]),
        "entanglement_of_formation" => {
            q::entanglement_of_formation(&m, &mut zeros(64)).map(|x| vec![x])
        }
        "bloch_vector" => q::bloch_vector(&m).map(|r| r.to_vec()),
        "density_from_bloch" => output!(
            4,
            out,
            q::density_from_bloch([at(a, 0)?, at(a, 1)?, at(a, 2)?], &mut out)
        ),
        "pauli_expectation" => q::pauli_expectation(&paulis(v)?, &m).map(|x| vec![x]),
        _ => evaluate_1(f, v, d, a),
    }
}
fn evaluate_1<T: Float>(
    f: &str,
    v: &str,
    d: usize,
    a: &[T],
) -> core::result::Result<Vec<T>, Error> {
    let (rho, sigma) = split(a, 2 * d * d);
    let (rho, sigma) = (cm(rho), cm(sigma));
    let mut work = zeros(4 * d * d);
    let x = match f {
        "purity" => q::purity(d, &rho),
        "von_neumann_entropy" => q::von_neumann_entropy(d, &rho, &mut work),
        "relative_entropy" => q::relative_entropy(d, &rho, &sigma, &mut work),
        "renyi_entropy" => {
            let (alpha, r) = split(a, 1);
            q::renyi_entropy(d, at(alpha, 0)?, &cm(r), &mut work)
        }
        "fidelity" => q::fidelity(d, &rho, &sigma, &mut work),
        "trace_distance" => q::trace_distance(d, &rho, &sigma, &mut work),
        "bures_distance" => q::bures_distance(d, &rho, &sigma, &mut work),
        _ => return evaluate_2(f, v, d, a),
    }?;
    Ok(vec![x])
}
fn evaluate_2<T: Float>(
    f: &str,
    v: &str,
    d: usize,
    a: &[T],
) -> core::result::Result<Vec<T>, Error> {
    let m = cm(a);
    match f {
        "qubit_channel_kraus" => {
            let mut out = zeros(16);
            let n = q::qubit_channel_kraus(qubit_channel(v)?, at(a, 0)?, &mut out)?;
            out.truncate(4 * n);
            Ok(flat(&out))
        }
        "apply_kraus" => {
            let (k, r) = split(a, a.len().saturating_sub(2 * d * d));
            output!(
                d * d,
                out,
                q::apply_kraus(d, &cm(k), &cm(r), &mut out, &mut zeros(d * d))
            )
        }
        "depolarize" => {
            let (p, r) = split(a, 1);
            output!(d * d, out, q::depolarize(d, at(p, 0)?, &cm(r), &mut out))
        }
        "choi_from_kraus" => output!(d * d * d * d, out, q::choi_from_kraus(d, &m, &mut out)),
        "superoperator_from_kraus" => output!(
            d * d * d * d,
            out,
            q::superoperator_from_kraus(d, &m, &mut out)
        ),
        "kraus_from_choi" => {
            let mut out = zeros(d * d * d * d);
            let n = q::kraus_from_choi(d, &m, &mut out, &mut zeros(2 * d * d * d * d))?;
            choi_of(d, &out, n)
        }
        "ptm_from_kraus" => {
            let dim = if d < 8 { 1_usize << d } else { 1 };
            let mut out = vec![T::ZERO; dim * dim * dim * dim];
            q::ptm_from_kraus(d, &m, &mut out, &mut zeros(3 * dim * dim))?;
            Ok(out)
        }
        _ => evaluate_3(f, d, a),
    }
}
fn evaluate_3<T: Float>(f: &str, d: usize, a: &[T]) -> core::result::Result<Vec<T>, Error> {
    match f {
        "haar_state" => output!(d, out, q::haar_state(d, a, &mut out)),
        "haar_unitary" => output!(d * d, out, q::haar_unitary(d, a, &mut out)),
        "density_from_ket" => output!(d * d, out, q::density_from_ket(d, &cm(a), &mut out)),
        "psd_sqrt" => output!(
            d * d,
            out,
            q::psd_sqrt(d, &cm(a), &mut out, &mut zeros(2 * d * d))
        ),
        "hermitian_eigen" | "hermitian_eigenvalues" => {
            let mut out = vec![T::ZERO; d];
            let mut work = zeros(d * d);
            if f == "hermitian_eigen" {
                q::hermitian_eigen(d, &cm(a), &mut out, &mut zeros(d * d), &mut work)?;
            } else {
                q::hermitian_eigenvalues(d, &cm(a), &mut out, &mut work)?;
            }
            Ok(out)
        }
        _ => Err(invalid()),
    }
}

#[derive(Default)]
struct Report {
    rows: usize,
    error_rows: usize,
    worst: f64,
    k: f64,
    x_rows: usize,
}
fn numbers<T: core::str::FromStr>(s: &str) -> Result<Vec<T>>
where
    T::Err: StdError + 'static,
{
    if s == "-" {
        return Ok(Vec::new());
    }
    s.split(';')
        .map(|v| v.parse().map_err(Into::into))
        .collect()
}
fn difference(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0, |m, (x, y)| {
        let d = (x - y).abs();
        if d.is_finite() {
            m.max(d)
        } else {
            f64::INFINITY
        }
    })
}
fn check<T: Float>(r: &[&str], report: &mut Report) -> Result<()> {
    let [f, v, _, ints, args, error, oracle, scale, k, x] = r else {
        return Err("bad columns".into());
    };
    let i = numbers::<usize>(ints)?;
    let a: Vec<T> = numbers::<f64>(args)?.into_iter().map(T::from_f64).collect();
    let got = evaluate_0(f, v, &i, &a);
    report.rows += 1;
    if *error != "-" {
        report.error_rows += 1;
        let ok = match error.strip_prefix("InvalidInput:") {
            Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            None => *error == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
        };
        return if ok {
            Ok(())
        } else {
            Err(format!("expected {error}, got {got:?}").into())
        };
    }
    let y: Vec<f64> = got?.into_iter().map(Float::to_f64).collect();
    let o = numbers::<f64>(oracle)?;
    let unit = T::EPSILON.to_f64() * scale.parse::<f64>()?;
    let k = k.parse::<f64>()?;
    let err = difference(&y, &o);
    report.worst = report.worst.max(err / unit);
    report.k = report.k.max(k);
    if !err.is_finite() || err > k * unit {
        return Err(format!("route O error {} exceeds k={k}", err / unit).into());
    }
    if *x != "-" {
        report.x_rows += 1;
        let x = numbers::<f64>(x)?;
        if difference(&y, &x) > k * unit + difference(&x, &o) {
            return Err("route X bound exceeded".into());
        }
    }
    Ok(())
}
fn replay<T: Float>(file: &str) -> Result<BTreeMap<String, Report>> {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(file),
    )?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some("function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx") {
        return Err("bad header".into());
    }
    let mut reports = BTreeMap::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let f = fields.first().ok_or("missing function")?;
        check::<T>(&fields, reports.entry((*f).to_string()).or_default())
            .map_err(|e| format!("{file}: {e}: {line}"))?;
    }
    if reports.len() != 31 {
        return Err("expected all 31 functions".into());
    }
    Ok(reports)
}
fn json(r: &Report) -> String {
    format!(
        "{{\"error_rows\": {}, \"k\": {:.3}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}",
        r.error_rows, r.k, r.rows, r.worst, r.x_rows
    )
}
fn main() -> Result<()> {
    let wide = replay::<f64>("values.tsv")?;
    let narrow = replay::<f32>("values_f32.tsv")?;
    let mut out = io::stdout().lock();
    writeln!(out, "{{")?;
    for (n, (f, r)) in wide.iter().enumerate() {
        let small = narrow.get(f).ok_or("missing f32 function")?;
        let comma = if n + 1 == wide.len() { "" } else { "," };
        writeln!(
            out,
            "  \"{f}\": {{\"f32\": {}, \"f64\": {}}}{comma}",
            json(small),
            json(r)
        )?;
    }
    writeln!(out, "}}")?;
    Ok(())
}
