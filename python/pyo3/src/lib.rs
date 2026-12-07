//! The Python extension module `pyrmqinfo._native_pyo3`, part (a): the exception classes.
//!
//! The classes have the names, the base classes and the instance fields of the error classes
//! of the ctypes layer (`python/pyrmqinfo/_native.py`). A status number maps to the class
//! that the ctypes layer raises for the same C status: kind 1 to `InvalidInputError`, kind 2
//! to `NoValueError` and every other kind to the fallback class `QinfoError`.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_qinfo::Error;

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
    for (name, bases, doc) in [
        (
            "LibraryNotFoundError",
            "OSError",
            "The selected shared library could not be loaded.",
        ),
        (
            "QinfoError",
            "Exception",
            "Native failure with the argument position and core explanation.",
        ),
        (
            "InvalidInputError",
            "QinfoError ValueError",
            "Invalid native input (kind 1).",
        ),
        (
            "NoValueError",
            "QinfoError ArithmeticError",
            "The requested value does not exist (kind 2).",
        ),
    ] {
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
    Ok(())
}
