//! Native dispatcher/core proof and bit stream for the WebAssembly fixture replay.
use core::error::Error as StdError;
use ricemath_qinfo as q;
use ricemath_qinfo::{Complex, Error, Float, Pauli, QubitChannel, Subsystem};
use ricemath_qinfo_capi::RmQinfoErrorDetail;
use ricemath_qinfo_wasm::{FUNCTION_NAMES, call};
use std::io::{self, Write};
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
#[rustfmt::skip]
fn paulis(v: &str) -> core::result::Result<Vec<Pauli>, Error> {
    v.chars().filter(|c| *c != '-').map(|c| match c {
        'I' => Ok(Pauli::I), 'X' => Ok(Pauli::X),
        'Y' => Ok(Pauli::Y), 'Z' => Ok(Pauli::Z), _ => Err(invalid()),
    }).collect()
}
// Each adapter uses the same argument split and output convention as its module replay test.
macro_rules! output {
    ($n:expr, $out:ident, $call:expr) => {{
        let mut $out = zeros($n);
        $call?;
        Ok(flat(&$out))
    }};
}
#[rustfmt::skip]
fn evaluate_0<T: Float>(f: &str, v: &str, i: &[usize], a: &[T]) -> Values<T> {
    let d = i.first().copied().unwrap_or(0); let db = i.get(1).copied().unwrap_or(0);
    let n = d * db; let m = cm(a);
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
        "partial_transpose" => output!(n * n, out, q::partial_transpose(d, db, subsystem(v)?, &m, &mut out)),
        "negativity" => q::negativity(d, db, &m, &mut zeros(2 * n * n)).map(|x| vec![x]),
        "log_negativity" => q::log_negativity(d, db, &m, &mut zeros(2 * n * n)).map(|x| vec![x]),
        "shannon_entropy" => q::shannon_entropy(a).map(|x| vec![x]),
        "concurrence" => q::concurrence(&m, &mut zeros(64)).map(|x| vec![x]),
        "entanglement_of_formation" => q::entanglement_of_formation(&m, &mut zeros(64)).map(|x| vec![x]),
        "bloch_vector" => q::bloch_vector(&m).map(|r| r.to_vec()),
        "density_from_bloch" => output!(4, out, q::density_from_bloch([at(a, 0)?, at(a, 1)?, at(a, 2)?], &mut out)),
        "pauli_expectation" => q::pauli_expectation(&paulis(v)?, &m).map(|x| vec![x]),
        "gell_mann_vector" => { let mut out = vec![T::ZERO; 4095]; q::bloch::gell_mann_vector(d, &m, &mut out)?; out.truncate(d*d-1); Ok(out) }
        "density_from_gell_mann" => output!(4096, out, q::bloch::density_from_gell_mann(d, a, &mut out)).map(|mut v| { v.truncate(2*d*d); v }),
        "pauli_channel_kraus" | "generalized_amplitude_damping_kraus" => {
            let mut out = zeros(16);
            let n = if f == "pauli_channel_kraus" { q::channel::pauli_channel_kraus(at(a,0)?, at(a,1)?, at(a,2)?, &mut out)? }
                else { q::channel::generalized_amplitude_damping_kraus(at(a,0)?, at(a,1)?, &mut out)? };
            Ok([vec![T::from_usize(n)], flat(&out)].concat())
        }
        "process_fidelity" | "average_gate_fidelity" => {
            let (k, target) = split(a, 2*db); let (k, target) = (cm(k), cm(target));
            (if f == "process_fidelity" { q::channel::process_fidelity(d, &k, &target) }
            else { q::channel::average_gate_fidelity(d, &k, &target) }).map(|v| vec![v])
        }
        "partial_trace_multi" | "permute_subsystems" => {
            let (dims, sel) = i.get(1..).unwrap_or_default().split_at(d); let mut out = zeros(4096);
            let n = if f == "partial_trace_multi" { let keep: Vec<bool> = sel.iter().map(|v| *v == 1).collect(); q::composite::partial_trace_multi(dims, &keep, &m, &mut out)?.pow(2) }
                else { q::composite::permute_subsystems(dims, sel, &m, &mut out)?; m.len() };
            out.truncate(n); Ok(flat(&out))
        }
        "concurrence_pure" => q::concurrence::concurrence_pure(&m).map(|v| vec![v]),
        "i_concurrence" => q::concurrence::i_concurrence(d, db, &m).map(|v| vec![v]),
        "conditional_entropy" => q::entropy::conditional_entropy(d, db, &m, &mut zeros(12288)).map(|v| vec![v]),
        "mutual_information" => q::entropy::mutual_information(d, db, &m, &mut zeros(12288)).map(|v| vec![v]),
        "hilbert_schmidt_distance" | "jensen_shannon_divergence" | "realign" | "ccnr_norm" |
        "superoperator_from_choi" | "choi_from_superoperator" | "trace_preserving_defect" | "unital_defect" |
        "stinespring_from_kraus" | "kraus_from_stinespring" | "complementary_channel" => evaluate_extra(f, i, a),
        _ => evaluate_1(f, v, d, a),
    }
}
#[rustfmt::skip]
fn evaluate_1<T: Float>(f: &str, v: &str, d: usize, a: &[T]) -> Values<T> {
    let (rho, sigma) = split(a, 2 * d * d); let (rho, sigma) = (cm(rho), cm(sigma));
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
#[rustfmt::skip]
fn evaluate_2<T: Float>(f: &str, v: &str, d: usize, a: &[T]) -> Values<T> {
    let m = cm(a);
    match f {
        "qubit_channel_kraus" => {
            let mut out = zeros(16); let n = q::qubit_channel_kraus(qubit_channel(v)?, at(a, 0)?, &mut out)?;
            out.truncate(4 * n); Ok([vec![T::from_usize(n)], flat(&out)].concat())
        }
        "apply_kraus" => {
            let (k, r) = split(a, a.len().saturating_sub(2 * d * d));
            output!(d * d, out, q::apply_kraus(d, &cm(k), &cm(r), &mut out, &mut zeros(d * d)))
        }
        "depolarize" => {
            let (p, r) = split(a, 1);
            output!(d * d, out, q::depolarize(d, at(p, 0)?, &cm(r), &mut out))
        }
        "choi_from_kraus" => output!(d * d * d * d, out, q::choi_from_kraus(d, &m, &mut out)),
        "superoperator_from_kraus" => output!(d * d * d * d, out, q::superoperator_from_kraus(d, &m, &mut out)),
        "kraus_from_choi" => {
            let size = d * d * d * d; let mut out = zeros(size);
            let n = q::kraus_from_choi(d, &m, &mut out, &mut zeros(2 * size))?;
            out.truncate(n * d * d); Ok([vec![T::from_usize(n)], flat(&out)].concat())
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
#[rustfmt::skip]
fn evaluate_3<T: Float>(f: &str, d: usize, a: &[T]) -> Values<T> {
    match f {
        "haar_state" => output!(d, out, q::haar_state(d, a, &mut out)),
        "haar_unitary" => output!(d * d, out, q::haar_unitary(d, a, &mut out)),
        "density_from_ket" => output!(d * d, out, q::density_from_ket(d, &cm(a), &mut out)),
        "psd_sqrt" => output!(d * d, out, q::psd_sqrt(d, &cm(a), &mut out, &mut zeros(2 * d * d))),
        "hermitian_eigen" | "hermitian_eigenvalues" => {
            let mut out = vec![T::ZERO; d]; let mut work = zeros(d * d);
            if f == "hermitian_eigen" {
                let mut vectors = zeros(d * d);
                q::hermitian_eigen(d, &cm(a), &mut out, &mut vectors, &mut work)?;
                out.extend(flat(&vectors));
            } else {
                q::hermitian_eigenvalues(d, &cm(a), &mut out, &mut work)?;
            }
            Ok(out)
        }
        _ => Err(invalid()),
    }
}

#[rustfmt::skip]
fn evaluate_extra<T: Float>(f: &str, i: &[usize], a: &[T]) -> Values<T> {
    let d = i.first().copied().unwrap_or(0).min(65);
    let db = i.get(1).copied().unwrap_or(0).min(65);
    let m = cm(a); let mut out = zeros(4096); let mut work = zeros(12288);
    let len = match f {
        "hilbert_schmidt_distance" | "jensen_shannon_divergence" => {
            let (r, s) = split(a, 2*d*d); let (r, s) = (cm(r), cm(s));
            return (if f == "hilbert_schmidt_distance" { q::distance::hilbert_schmidt_distance(d, &r, &s) }
                else { q::distance::jensen_shannon_divergence(d, &r, &s, &mut work) }).map(|v| vec![v]);
        }
        "realign" => { q::ppt::realign(d, db, &m, &mut out)?; m.len() }
        "ccnr_norm" => return q::ppt::ccnr_norm(d, db, &m, &mut work).map(|v| vec![v]),
        "superoperator_from_choi" => { q::represent::superoperator_from_choi(d, &m, &mut out)?; m.len() }
        "choi_from_superoperator" => { q::represent::choi_from_superoperator(d, &m, &mut out)?; m.len() }
        "trace_preserving_defect" => return q::represent::trace_preserving_defect(d, &m).map(|v| vec![v]),
        "unital_defect" => return q::represent::unital_defect(d, &m).map(|v| vec![v]),
        "stinespring_from_kraus" => { q::represent::stinespring_from_kraus(d, &m, &mut out)?; m.len() }
        "kraus_from_stinespring" => { q::represent::kraus_from_stinespring(d, db, &m, &mut out)?; m.len() }
        _ => {
            let (k, r) = split(a, 2*i.get(2).copied().unwrap_or(0));
            q::represent::complementary_channel(d, &cm(k), &cm(r), &mut out, &mut work)?.pow(2)
        }
    };
    out.truncate(len); Ok(flat(&out))
}
#[rustfmt::skip]
fn numbers<T: core::str::FromStr>(s: &str) -> Result<Vec<T>>
where T::Err: StdError + 'static {
    if s == "-" { return Ok(Vec::new()); }
    s.split(';').map(|v| v.parse().map_err(Into::into)).collect()
}
fn joined(values: impl Iterator<Item = String>) -> String {
    let s = values.collect::<Vec<_>>().join(",");
    if s.is_empty() { "-".into() } else { s }
}
fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|v| v.to_bits()).collect()
}
fn hex(values: &[f64]) -> String {
    joined(bits(values).iter().map(|v| format!("{v:016x}")))
}
#[rustfmt::skip]
fn replay<T: Float>(file: &str, text: &str, out: &mut impl Write) -> Result<usize> {
    let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
    let (_, header) = lines.next().ok_or("missing header")?;
    let columns: Vec<_> = header.split('\t').collect();
    let mut count = 0;
    let mut failed = false;
    for (line, row) in lines {
        let fields: Vec<_> = row.split('\t').collect();
        let col = |name| -> Result<&str> {
            let n = columns.iter().position(|c| *c == name).ok_or("missing column")?;
            fields.get(n).copied().ok_or_else(|| "missing field".into())
        };
        let f = col("function")?; let v = col("variant")?;
        let dims = numbers::<usize>(col("ints")?)?;
        let mut ints: Vec<i32> = dims.iter().map(|v| i32::try_from(*v).unwrap_or(65)).collect();
        let extended = file != "values.tsv" && file != "values_f32.tsv";
        match f {
                "gell_mann_vector" | "density_from_gell_mann" => ints.truncate(1),
                "conditional_entropy" | "mutual_information" | "realign" | "ccnr_norm" | "kraus_from_stinespring" => ints.truncate(2),
                "hilbert_schmidt_distance" | "jensen_shannon_divergence" | "superoperator_from_choi" |
                "choi_from_superoperator" | "trace_preserving_defect" | "unital_defect" | "stinespring_from_kraus" => ints.truncate(1),
                "complementary_channel" => { ints = vec![*ints.first().unwrap_or(&0), *ints.get(2).unwrap_or(&0)]; }
                _ => (),
        }
        match f {
            "partial_trace" | "partial_transpose" => ints.push(i32::from(subsystem(v)? == Subsystem::B)),
            "qubit_channel_kraus" => ints.push(match qubit_channel(v)? {
                QubitChannel::BitFlip => 0, QubitChannel::PhaseFlip => 1,
                QubitChannel::BitPhaseFlip => 2, QubitChannel::Depolarizing => 3,
                QubitChannel::AmplitudeDamping => 4, QubitChannel::PhaseDamping => 5,
                _ => return Err("unknown channel".into()),
            }),
            "pauli_expectation" => ints = paulis(v)?.iter().map(|p| match p {
                Pauli::I => 0, Pauli::X => 1, Pauli::Y => 2, Pauli::Z => 3,
            }).collect(),
            _ => (),
        }
        let args = numbers::<f64>(col("args")?)?;
        let a: Vec<T> = args.iter().copied().map(T::from_f64).collect();
        let outcome = evaluate_0(f, v, &dims, &a);
        let function = FUNCTION_NAMES.iter().position(|n| n.to_bytes() == f.as_bytes()).ok_or("unknown function")?;
        let mut detail = RmQinfoErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0,
            expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
        let mut result = Vec::new();
        let code = call::<T>(u32::try_from(function)?, &ints, &args, &mut result, &mut detail);
        let field = detail.field.iter().take_while(|b| **b != 0)
            .map(|b| char::from(b.to_ne_bytes()[0])).collect::<String>();
        let (kind, name, error, equal) = match outcome {
            Ok(value) => (0, "", "-".to_string(), bits(&result) == bits(&value.into_iter().map(T::to_f64).collect::<Vec<_>>())),
            Err(Error::InvalidInput { name, .. }) => (1, name, format!("InvalidInput:{name}"), result.is_empty()),
            Err(Error::NoValue { .. }) => (2, "", "NoValue".to_string(), result.is_empty()),
            Err(_) => return Err("unknown core error".into()),
        };
        let precision = if T::MANTISSA_DIGITS == 24 { "f32" } else { "f64" };
        let id = format!("{file}:{}", line + 1);
        if (code == 0) != (kind == 0) || code == 100 || code & 255 != kind || field != name || (!extended && error != col("error")?) || !equal {
            writeln!(io::stderr().lock(), "{precision} {f} {id}: code={code}, field={field}, expected={error}, equal bits={equal}")?;
            failed = true;
        }
        writeln!(out, "R\t{precision}\t{f}\t{id}\t{}\t{}\t{code}\t{}\t{}",
            joined(ints.iter().map(ToString::to_string)), hex(&args),
            if code == 0 { hex(&result) } else { "-".into() }, if field.is_empty() { "-" } else { &field })?;
        count += 1;
    }
    if (file.starts_with("values") && count != 505) || failed { return Err(format!("{file}: {count} rows, failed={failed}").into()); }
    Ok(count)
}
fn main() -> Result<()> {
    let mut out = io::stdout().lock();
    let wide = replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        &mut out,
    );
    let narrow = replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        &mut out,
    );
    let mut count = wide? + narrow?;
    macro_rules! more { ($($name:literal),*) => { $(
        count += replay::<f64>(concat!($name, ".tsv"), include_str!(concat!("../../tests/data/", $name, ".tsv")), &mut out)?;
        count += replay::<f32>(concat!($name, "_f32.tsv"), include_str!(concat!("../../tests/data/", $name, "_f32.tsv")), &mut out)?;
    )* }; }
    if std::env::args().any(|arg| arg == "--extended") {
        more!(
            "bipartite_entropy",
            "gell_mann",
            "pauli_channels",
            "gate_fidelity",
            "multipartite",
            "pure_concurrence",
            "hs_jensen_shannon",
            "realignment",
            "choi_superop",
            "stinespring"
        );
    }
    writeln!(out, "END {count}")?;
    Ok(())
}
