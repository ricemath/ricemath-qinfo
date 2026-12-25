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
type Values<T> = core::result::Result<Vec<T>, Error>;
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
fn choi_of<T: Float>(d: usize, k: &[Complex<T>], count: usize) -> Values<T> {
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
fn evaluate_0<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> Values<T> {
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
fn evaluate_1<T: Float>(f: &str, v: &str, d: usize, a: &[T]) -> Values<T> {
    let (rho, sigma) = split(a, 2 * d * d);
    let (rho, sigma) = (cm(rho), cm(sigma));
    let mut work = zeros(4 * d * d);
    let x = match f {
        "purity" => q::purity(d, &cm(a)),
        "von_neumann_entropy" => q::von_neumann_entropy(d, &cm(a), &mut work),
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
fn evaluate_2<T: Float>(f: &str, v: &str, d: usize, a: &[T]) -> Values<T> {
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
            let size = d * d * d * d;
            let mut out = zeros(size);
            let n = q::kraus_from_choi(d, &m, &mut out, &mut zeros(2 * size))?;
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
fn evaluate_3<T: Float>(f: &str, d: usize, a: &[T]) -> Values<T> {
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

fn head<T>(out: &[T], n: usize) -> core::result::Result<&[T], Error> {
    out.get(..n).ok_or_else(invalid)
}
fn evaluate_ext<T: Float>(f: &str, case: &str, i: &[usize], a: &[T]) -> Option<Values<T>> {
    let n = |k: usize| i.get(k).copied().unwrap_or(0);
    Some(match f {
        "gell_mann_vector" => {
            let mut out = vec![T::ZERO; n(1)];
            q::bloch::gell_mann_vector(n(0), &cm(a), &mut out).map(|()| out)
        }
        "density_from_gell_mann" => {
            let mut out = zeros(n(1));
            q::bloch::density_from_gell_mann(n(0), a, &mut out).map(|()| flat(&out))
        }
        "process_fidelity" | "average_gate_fidelity" => {
            let z = cm(a);
            let (kraus, target) = split(&z, n(1));
            if f == "process_fidelity" {
                q::channel::process_fidelity(n(0), kraus, target)
            } else {
                q::channel::average_gate_fidelity(n(0), kraus, target)
            }
            .map(|x| vec![x])
        }
        "pauli_channel_kraus" | "generalized_amplitude_damping_kraus" => {
            let mut out = zeros(16);
            let r = if f == "pauli_channel_kraus" {
                at(a, 0).and_then(|x| {
                    q::channel::pauli_channel_kraus(x, at(a, 1)?, at(a, 2)?, &mut out)
                })
            } else {
                at(a, 0).and_then(|x| {
                    q::channel::generalized_amplitude_damping_kraus(x, at(a, 1)?, &mut out)
                })
            };
            r.map(|_| flat(&out))
        }
        "partial_trace_multi" | "permute_subsystems" => {
            let (dims, sel) = i.get(1..).map_or((&[][..], &[][..]), |r| split(r, n(0)));
            let rho = cm(a);
            let mut out = zeros(64 * 64);
            let len = if f == "partial_trace_multi" {
                let keep: Vec<bool> = sel.iter().map(|&v| v == 1).collect();
                let room = if case == "out-short" { 3 } else { out.len() };
                out.get_mut(..room)
                    .ok_or_else(invalid)
                    .and_then(|o| q::composite::partial_trace_multi(dims, &keep, &rho, o))
                    .map(|k| k * k)
            } else {
                q::composite::permute_subsystems(dims, sel, &rho, &mut out).map(|()| rho.len())
            };
            len.and_then(|l| head(&out, l).map(flat))
        }
        _ => return evaluate_ext2(f, i, a),
    })
}
fn evaluate_ext2<T: Float>(f: &str, i: &[usize], a: &[T]) -> Option<Values<T>> {
    let n = |k: usize| i.get(k).copied().unwrap_or(0);
    Some(match f {
        "hilbert_schmidt_distance" | "jensen_shannon_divergence" => {
            let (l, r) = split(a, 2 * n(1));
            let (l, r) = (cm(l), cm(r));
            if f == "hilbert_schmidt_distance" {
                q::distance::hilbert_schmidt_distance(n(0), &l, &r)
            } else {
                q::distance::jensen_shannon_divergence(n(0), &l, &r, &mut zeros(n(2)))
            }
            .map(|x| vec![x])
        }
        "conditional_entropy" | "mutual_information" => {
            let (rho, mut work) = (cm(a), zeros(n(2)));
            if f == "conditional_entropy" {
                q::entropy::conditional_entropy(n(0), n(1), &rho, &mut work)
            } else {
                q::entropy::mutual_information(n(0), n(1), &rho, &mut work)
            }
            .map(|x| vec![x])
        }
        "concurrence_pure" => q::concurrence::concurrence_pure(&cm(a)).map(|x| vec![x]),
        "i_concurrence" => q::concurrence::i_concurrence(n(0), n(1), &cm(a)).map(|x| vec![x]),
        "realign" => {
            let mut out = zeros(n(2));
            q::ppt::realign(n(0), n(1), &cm(a), &mut out)
                .and_then(|()| head(&out, n(0) * n(0) * n(1) * n(1)).map(flat))
        }
        "ccnr_norm" => q::ppt::ccnr_norm(n(0), n(1), &cm(a), &mut zeros(n(2))).map(|x| vec![x]),
        "superoperator_from_choi" | "choi_from_superoperator" => {
            let mut out = zeros(n(1));
            let z = cm(a);
            if f == "superoperator_from_choi" {
                q::represent::superoperator_from_choi(n(0), &z, &mut out)
            } else {
                q::represent::choi_from_superoperator(n(0), &z, &mut out)
            }
            .and_then(|()| head(&out, n(0).pow(4)).map(flat))
        }
        "trace_preserving_defect" => {
            q::represent::trace_preserving_defect(n(0), &cm(a)).map(|x| vec![x])
        }
        "unital_defect" => q::represent::unital_defect(n(0), &cm(a)).map(|x| vec![x]),
        "stinespring_from_kraus" | "kraus_from_stinespring" | "complementary_channel" => {
            let z = cm(a);
            let (mut out, mut work) = (zeros(n(4)), zeros(n(5)));
            match f {
                "stinespring_from_kraus" => {
                    q::represent::stinespring_from_kraus(n(0), &z, &mut out).map(|_| ())
                }
                "kraus_from_stinespring" => {
                    q::represent::kraus_from_stinespring(n(0), n(1), &z, &mut out)
                }
                _ => {
                    let (k, rho) = split(&z, n(2));
                    q::represent::complementary_channel(n(0), k, rho, &mut out, &mut work)
                        .map(|_| ())
                }
            }
            .map(|()| flat(&out))
        }
        _ => return None,
    })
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
    let [f, v, case, ints, args, error, oracle, scale, k, x] = r else {
        return Err("bad columns".into());
    };
    let i = numbers::<usize>(ints)?;
    let a: Vec<T> = numbers::<f64>(args)?.into_iter().map(T::from_f64).collect();
    let got = evaluate_ext(f, case, &i, &a).unwrap_or_else(|| evaluate_0(f, v, &i, &a));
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
fn replay<T: Float>(dir: &str, file: &str, count: usize) -> Result<BTreeMap<String, Report>> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(dir).join(file))?;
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
    if reports.len() != count {
        return Err(format!("{file}: expected {count} functions").into());
    }
    Ok(reports)
}
// Reference files of later releases: name and number of functions in each.
const EXTRA_FILES: &[(&str, usize)] = &[
    ("bipartite_entropy", 2),
    ("choi_superop", 4),
    ("gate_fidelity", 2),
    ("gell_mann", 2),
    ("hs_jensen_shannon", 2),
    ("multipartite", 2),
    ("pauli_channels", 2),
    ("pure_concurrence", 2),
    ("realignment", 2),
    ("stinespring", 3),
];
fn json(r: &Report) -> String {
    format!(
        "{{\"error_rows\": {}, \"k\": {:.3}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}",
        r.error_rows, r.k, r.rows, r.worst, r.x_rows
    )
}
fn main() -> Result<()> {
    let mut wide = replay::<f64>("tests/fixtures", "values.tsv", 31)?;
    let mut narrow = replay::<f32>("tests/fixtures", "values_f32.tsv", 31)?;
    for (file, count) in EXTRA_FILES {
        wide.extend(replay::<f64>("tests/data", &format!("{file}.tsv"), *count)?);
        narrow.extend(replay::<f32>(
            "tests/data",
            &format!("{file}_f32.tsv"),
            *count,
        )?);
    }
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
