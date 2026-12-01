//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::Table;
use ricemath_qinfo::eigen::{hermitian_eigen, hermitian_eigenvalues};
use ricemath_qinfo::state::purity;
use ricemath_qinfo::{Complex, Error, Float};

fn eigenvalues<T: Float>(i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = i[0];
    let mut values = vec![T::ZERO; d];
    let mut work = common::zeros(d * d);
    hermitian_eigenvalues(d, &common::cm(a), &mut values, &mut work)?;
    Ok(values)
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("hermitian_eigenvalues", |_, i, a| {
        eigenvalues(i, a).map(|v| v.iter().map(|x| x * (1.0 + 1e-12)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("purity", |_, i, a| {
        purity(i[0], &common::cm(a)).map(|v| vec![v * (1.0 + 1e-5)])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("purity", |_, i, a| {
        if i[0] == 0 {
            return Ok(vec![0.0]);
        }
        purity(i[0], &common::cm(a)).map(|v| vec![v])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("purity", |_, i, a| {
        purity(i[0], &common::cm(a))
            .map(|v| vec![v])
            .map_err(|_| Error::InvalidInput {
                name: "x",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_result_of_the_wrong_length() {
    common::replay::<f64, _>("hermitian_eigenvalues", |_, i, a| {
        eigenvalues(i, a).map(|mut v| {
            v.push(0.0);
            v
        })
    });
}

/// The square root without the cutoff of design point C7 (`sqrt(max(lambda, 0))` of every
/// eigenvalue) gives roots of the size of `sqrt(eps)` for the zero eigenvalues of a pure
/// state: the rows of the case `pure` reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_square_root_without_the_cutoff() {
    common::replay::<f64, _>("psd_sqrt", |_, i, a| {
        let d = i[0];
        let mut values = vec![0.0; d];
        let mut v = common::zeros(d * d);
        let mut work = common::zeros(d * d);
        hermitian_eigen(d, &common::cm(a), &mut values, &mut v, &mut work)?;
        let mut out = common::zeros(d * d);
        for r in 0..d {
            for c in 0..d {
                for k in 0..d {
                    let mu = values[k].max(0.0).sqrt();
                    out[r * d + c] =
                        out[r * d + c] + (v[r * d + k] * v[c * d + k].conj()).scale(mu);
                }
            }
        }
        Ok(common::flat(&out))
    });
}

type Key = (String, String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, ints, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<Vec<f64>, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, i, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("ints"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = if r[e] == "-" {
                Ok(common::nums(&r[o]))
            } else {
                Err(r[e].clone())
            };
            map.insert((r[f].clone(), r[v].clone(), r[i].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(
        &self,
        function: &str,
        variant: &str,
        ints: &[usize],
        args: &[T],
    ) -> Result<Vec<T>, Error> {
        let ints = if ints.is_empty() {
            "-".to_string()
        } else {
            ints.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";")
        };
        let key = (
            function.to_string(),
            variant.to_string(),
            ints,
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(x.iter().map(|v| T::from_f64(*v)).collect()),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, i, a| oracle.get(function, v, i, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 31);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 31);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    let a = t.col("args");
    for r in &t.rows {
        for v in common::args::<f64>(&r[a]) {
            let back = <f32 as Float>::from_f64(v).to_f64();
            assert!(v.is_nan() || back.to_bits() == v.to_bits(), "{v}");
        }
    }
}

/// The variant texts of the fixture name valid subsystems, qubit channels and Pauli strings.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v) = (t.col("function"), t.col("variant"));
    for r in &t.rows {
        match r[f].as_str() {
            "partial_trace" | "partial_transpose" => {
                common::subsystem(&r[v]);
            }
            "qubit_channel_kraus" => {
                common::qubit_channel(&r[v]);
            }
            "pauli_expectation" => assert!(common::paulis(&r[v]).len() <= 6),
            _ => assert_eq!(r[v], "-"),
        }
    }
    assert!(Complex::<f64>::one().is_finite());
}
