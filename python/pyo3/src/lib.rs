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

/// The static name of a status kind, or `"unknown"`, as `rm_qinfo_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    usize::try_from(kind)
        .ok()
        .and_then(|index| KIND_NAMES.get(index))
        .copied()
        .unwrap_or("unknown")
}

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
    let name = kind_name(kind);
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

/// The exception for a core error at the argument `position` (-1: no position).
fn core_error(module: &Bound<'_, PyModule>, error: &Error, position: i32) -> PyResult<PyErr> {
    let code = ((position + 1) << 8) | kind_of(error);
    match error {
        Error::InvalidInput { name, reason } => status_error(module, code, name, reason),
        Error::NoValue { reason } => status_error(module, code, "", reason),
        _ => status_error(module, code, "", ""),
    }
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

/// Raises the exception of the core error `kind` (`"invalid_input"` or `"no_value"`) for the
/// argument `name` at `position`, through the same mapping as every bound function.
#[pyfunction]
#[pyo3(pass_module, signature = (kind, name = "", position = -1))]
fn raise_core(module: &Bound<'_, PyModule>, kind: &str, name: &str, position: i32) -> PyResult<()> {
    let error = match (kind, name) {
        ("invalid_input", "") => Error::InvalidInput {
            name: "",
            reason: "is not valid",
        },
        ("invalid_input", _) => Error::InvalidInput {
            name: "argument",
            reason: "is not valid",
        },
        ("no_value", _) => Error::NoValue {
            reason: "the value does not exist",
        },
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "unknown core error kind",
            ));
        }
    };
    Err(core_error(module, &error, position)?)
}

/// Adds the class `name` with `bases` and the docstring `doc` to the module.
fn add_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: &[Bound<'py, PyAny>],
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__qualname__", name)?;
    let class = py.import("builtins")?.getattr("type")?.call1((
        name,
        PyTuple::new(py, bases)?,
        namespace,
    ))?;
    module.add(name, &class)?;
    Ok(class)
}

/// The module `pyrmqinfo._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let builtins = module.py().import("builtins")?;
    add_class(
        module,
        "LibraryNotFoundError",
        &[builtins.getattr("OSError")?],
        "The selected shared library could not be loaded.",
    )?;
    let qinfo = add_class(
        module,
        "QinfoError",
        &[builtins.getattr("Exception")?],
        "Native failure with the argument position and core explanation.",
    )?;
    add_class(
        module,
        "InvalidInputError",
        &[qinfo.clone(), builtins.getattr("ValueError")?],
        "Invalid native input (kind 1).",
    )?;
    add_class(
        module,
        "NoValueError",
        &[qinfo, builtins.getattr("ArithmeticError")?],
        "The requested value does not exist (kind 2).",
    )?;
    module.add_function(wrap_pyfunction!(check, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    Ok(())
}
