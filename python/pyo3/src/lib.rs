//! The Python extension module `pyrmqinfo._native_pyo3`, part (a): the exception classes.
//!
//! The classes have the names, the base classes and the instance fields of the error classes
//! of the ctypes layer (`python/pyrmqinfo/_native.py`). A status number maps to the class
//! that the ctypes layer raises for the same C status: kind 1 to `InvalidInputError`, kind 2
//! to `NoValueError` and every other kind to the fallback class `QinfoError`.
//!
//! Part (b): the public functions of the ctypes layer, grouped by source module (`bind` for
//! `_bind.py`, `measures` for `_measures.py`), with the same names, parameters and f64 and
//! f32 forms. Slice inputs use the buffer protocol; the core math runs with the GIL released
//! (`Python::detach`, the pyo3 0.30 name of `allow_threads`).

mod bind;
mod measures;

use pyo3::buffer::PyBuffer;
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyDict, PyFloat, PyTuple};
use ricemath_qinfo::{Complex, Error, Float, MAX_DIM};

/// The module name that Python imports.
const MODULE: &str = "pyrmqinfo._native_pyo3";

/// Status kind of [`Error::InvalidInput`], as in the C library.
const INVALID_INPUT: i32 = 1;
/// Status kind of [`Error::NoValue`], as in the C library.
const NO_VALUE: i32 = 2;
/// Status kind of an error the C library does not name, as in the C library.
const UNKNOWN_ERROR: i32 = 5;

/// The kind names of the C library, indexed by the kind (`code & 255`).
const KIND_NAMES: [&str; 6] = [
    "ok",
    "invalid_input",
    "no_value",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The name of the class that the ctypes layer raises for a status kind.
fn class_name(kind: i32) -> &'static str {
    match kind {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        _ => "QinfoError",
    }
}

/// The status kind of a core error.
fn kind_of(error: &Error) -> i32 {
    match error {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The exception for a nonzero status `code`, with the fields of the ctypes layer.
fn status_error(
    module: &Bound<'_, PyModule>,
    code: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let kind = code & 255;
    // The kind name, or "unknown", as `rm_qinfo_error_kind_name` gives it.
    let index = usize::try_from(kind).unwrap_or(usize::MAX);
    let name = KIND_NAMES.get(index).copied().unwrap_or("unknown");
    let message = format!("{name}: {field}: {reason} (code {code})");
    let value = module.getattr(class_name(kind))?.call1((message,))?;
    value.setattr("code", code)?;
    value.setattr("kind", kind)?;
    value.setattr("position", (code >> 8) - 1)?;
    value.setattr("kind_name", name)?;
    value.setattr("field", field)?;
    value.setattr("reason", reason)?;
    Ok(PyErr::from_value(value))
}

/// Raises the exception of a nonzero status `code`, as `check` of the ctypes layer does.
/// A status of 0 raises nothing.
#[pyfunction]
#[pyo3(pass_module, signature = (code, field = "", reason = ""))]
fn check(module: &Bound<'_, PyModule>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(status_error(module, code, field, reason)?)
    }
}

/// Raises the exception of the core error `kind` (`"invalid_input"`, else no value) at the
/// argument `position` (-1: no position), through the mapping of every bound function.
#[pyfunction]
#[pyo3(pass_module, signature = (kind, position = -1))]
fn raise_core(module: &Bound<'_, PyModule>, kind: &str, position: i32) -> PyResult<()> {
    let (error, field, reason) = if kind == "invalid_input" {
        let reason = "is not valid";
        (
            Error::InvalidInput {
                name: "argument",
                reason,
            },
            "argument",
            reason,
        )
    } else {
        let reason = "the value does not exist";
        (Error::NoValue { reason }, "", reason)
    };
    let code = ((position + 1) << 8) | kind_of(&error);
    Err(status_error(module, code, field, reason)?)
}

/// The module `pyrmqinfo._native_pyo3`. Each class gets the bases named in its row, looked up
/// first in the module and then in `builtins`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    for row in [
        "LibraryNotFoundError|OSError|The selected shared library could not be loaded.",
        "QinfoError|Exception|Native failure with the argument position and core explanation.",
        "InvalidInputError|QinfoError ValueError|Invalid native input (kind 1).",
        "NoValueError|QinfoError ArithmeticError|The requested value does not exist (kind 2).",
    ] {
        let cells: Vec<&str> = row.split('|').collect();
        let [name, bases, doc] = cells[..] else {
            return Err(pyo3::exceptions::PyValueError::new_err(row.to_owned()));
        };
        let bases = bases
            .split(' ')
            .map(|base| module.getattr(base).or_else(|_| builtins.getattr(base)))
            .collect::<PyResult<Vec<_>>>()?;
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        namespace.set_item("__doc__", doc)?;
        namespace.set_item("__qualname__", name)?;
        let class =
            (builtins.getattr("type")?).call1((name, PyTuple::new(py, bases)?, namespace))?;
        module.add(name, class)?;
    }
    module.add_function(wrap_pyfunction!(check, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    module.add("__version__", ricemath_qinfo::VERSION)?;
    bind::register(module)?;
    measures::register(module)
}

/// A float form of the core: f64, or f32 as the `_f32` functions use.
trait Real: Float + Send + Sync + Into<f64> + 'static {
    /// The value of a Python float in this form, rounded as a ctypes `c_float` rounds it.
    fn of(x: f64) -> Self;
}

impl Real for f64 {
    fn of(x: f64) -> Self {
        x
    }
}

impl Real for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ctypes c_float rounds a Python float to the nearest f32 in the same way"
    )]
    fn of(x: f64) -> Self {
        x as f32
    }
}

/// The `size_t` value of a Python `int`: a negative value wraps, as a ctypes `c_size_t` does.
fn size(x: i64) -> usize {
    usize::try_from(u64::from_ne_bytes(x.to_ne_bytes())).unwrap_or(usize::MAX)
}

/// The storage dimension of the ctypes layer: `n` when it is 0 to `MAX_DIM`, else 0.
fn clamp(n: i128) -> usize {
    usize::try_from(n)
        .ok()
        .filter(|v| *v <= MAX_DIM)
        .unwrap_or(0)
}

/// `n` zero complex entries.
fn zeros<T: Real>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::zero(); n]
}

/// `n` zero real entries.
fn real_zeros<T: Real>(n: usize) -> Vec<T> {
    vec![T::of(0.0); n]
}

/// The real entries of a slice input: an f64 buffer through the buffer protocol (any
/// layout), else each item of the iterable as a float.
fn reals<T: Real>(input: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let values: Vec<f64> = match PyBuffer::<f64>::get(input) {
        Ok(buffer) => buffer.to_vec(input.py())?,
        Err(_) => input
            .try_iter()?
            .map(|item| item?.extract::<f64>().map_err(PyErr::from))
            .collect::<PyResult<_>>()?,
    };
    Ok(values.into_iter().map(T::of).collect())
}

/// The complex entries of a slice input: an f64 buffer through the buffer protocol (real
/// entries), else `complex(item)` of each item, as the ctypes layer packs them.
fn complexes<T: Real>(input: &Bound<'_, PyAny>) -> PyResult<Vec<Complex<T>>> {
    let py = input.py();
    let pairs: Vec<(f64, f64)> = match PyBuffer::<f64>::get(input) {
        Ok(buffer) => buffer.to_vec(py)?.into_iter().map(|x| (x, 0.0)).collect(),
        Err(_) => {
            let complex = py.get_type::<PyComplex>();
            input
                .try_iter()?
                .map(|item| {
                    let z = complex.call1((item?,))?.cast_into::<PyComplex>()?;
                    Ok((z.real(), z.imag()))
                })
                .collect::<PyResult<_>>()?
        }
    };
    Ok(pairs
        .into_iter()
        .map(|(re, im)| Complex::new(T::of(re), T::of(im)))
        .collect())
}

/// The exception of status `code`; an error while it is built is raised instead.
fn raise(module: &Bound<'_, PyModule>, code: i32, field: &str, reason: &str) -> PyErr {
    match status_error(module, code, field, reason) {
        Ok(error) | Err(error) => error,
    }
}

/// The exception of a C-layer check of the argument `name` (kind 1), as the C library gives it.
fn invalid(module: &Bound<'_, PyModule>, names: &[&str], name: &str, reason: &str) -> PyErr {
    raise(module, code_at(INVALID_INPUT, names, name), name, reason)
}

/// `kind`, plus `256 * (k + 1)` when `name` is at position `k` of the C argument `names`.
fn code_at(kind: i32, names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|p| p.checked_mul(256))
        .map_or(kind, |offset| kind + offset)
}

/// Runs a core call with the GIL released and maps its error to the class and status that the
/// C library and the ctypes layer give, with the C argument `names` of the function.
fn run<R: Send>(
    module: &Bound<'_, PyModule>,
    names: &[&str],
    call: impl FnOnce() -> Result<R, Error> + Send,
) -> PyResult<R> {
    module.py().detach(call).map_err(|error| {
        let (field, reason, code) = match error {
            Error::InvalidInput { name, reason } => {
                (name, reason, code_at(INVALID_INPUT, names, name))
            }
            Error::NoValue { reason } => ("", reason, NO_VALUE),
            _ => ("", "", kind_of(&error)),
        };
        raise(module, code, field, reason)
    })
}

/// A Python float.
fn scalar<T: Real>(py: Python<'_>, x: T) -> Py<PyAny> {
    PyFloat::new(py, x.into()).into_any().unbind()
}

/// A tuple of Python floats.
fn vector<T: Real>(py: Python<'_>, values: &[T]) -> PyResult<Py<PyAny>> {
    let items = values.iter().map(|x| Into::<f64>::into(*x));
    Ok(PyTuple::new(py, items)?.into_any().unbind())
}

/// A tuple of Python complex numbers.
fn matrix<T: Real>(py: Python<'_>, values: &[Complex<T>]) -> PyResult<Py<PyAny>> {
    let items = values
        .iter()
        .map(|z| PyComplex::from_doubles(py, z.re.into(), z.im.into()));
    Ok(PyTuple::new(py, items)?.into_any().unbind())
}

/// `count` tuples of `block` complex entries each, cut as the ctypes layer cuts them.
fn operators<T: Real>(
    py: Python<'_>,
    values: &[Complex<T>],
    count: usize,
    block: usize,
) -> PyResult<Py<PyAny>> {
    let len = values.len();
    let blocks = (0..count)
        .map(|i| {
            let start = i.saturating_mul(block).min(len);
            let end = (i + 1).saturating_mul(block).min(len);
            matrix(py, values.get(start..end).unwrap_or_default())
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(py, blocks)?.into_any().unbind())
}

/// The f64 and the f32 Python function of one generic adapter.
macro_rules! forms {
    ($generic:ident => $n64:ident, $n32:ident ($($arg:ident: $ty:ty),*)) => {
        #[doc = concat!("`", stringify!($n64), "` of the ctypes layer, in f64.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        pub(crate) fn $n64(module: &Bound<'_, PyModule>, $($arg: $ty),*) -> PyResult<Py<PyAny>> {
            $generic::<f64>(module, $($arg),*)
        }

        #[doc = concat!("`", stringify!($n32), "` of the ctypes layer, in f32.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        pub(crate) fn $n32(module: &Bound<'_, PyModule>, $($arg: $ty),*) -> PyResult<Py<PyAny>> {
            $generic::<f32>(module, $($arg),*)
        }
    };
}
use forms;
