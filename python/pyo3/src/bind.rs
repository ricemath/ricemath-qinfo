//! The functions of `python/pyrmqinfo/_bind.py`: eigen, state, composite and PPT calls.
//!
//! Each adapter sizes its output and work storage as the ctypes layer does, so that the core
//! sees the same lengths and gives the same error.

use pyo3::prelude::*;
use pyo3::types::PyAny;
use ricemath_qinfo::{Complex, MAX_DIM, Subsystem};

use crate::{
    Real, clamp, complexes, forms, invalid, matrix, real_zeros, run, scalar, size, vector, zeros,
};

/// The storage dimension of the ctypes layer: `d`, or `da * db`; 0 when a dimension is not
/// valid. The flag tells whether all dimensions are valid.
fn storage(dims: &[i64]) -> (usize, bool) {
    let n = dims.iter().map(|d| i128::from(*d)).product::<i128>();
    let max = i128::try_from(MAX_DIM).unwrap_or(i128::MAX);
    let valid = dims.iter().all(|d| (0..=max).contains(&i128::from(*d))) && n <= max;
    (if valid { clamp(n) } else { 0 }, valid)
}

/// The subsystem of a code, or the C-layer error of the argument `name`.
fn subsystem(
    module: &Bound<'_, PyModule>,
    names: &[&str],
    name: &str,
    code: i32,
) -> PyResult<Subsystem> {
    match code {
        0 => Ok(Subsystem::A),
        1 => Ok(Subsystem::B),
        _ => Err(invalid(module, names, name, "the code is not 0 or 1")),
    }
}

/// Eigenvalues of a Hermitian matrix.
fn g_hermitian_eigenvalues<T: Real>(
    m: &Bound<'_, PyModule>,
    d: i64,
    a: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[d]);
    let a = complexes::<T>(a)?;
    let (mut values, mut work) = (real_zeros::<T>(n), zeros::<T>(n * n));
    let names = ["d", "a", "a_len", "values", "values_len", "work", "work_len"];
    run(m, &names, || {
        ricemath_qinfo::hermitian_eigenvalues(size(d), &a, &mut values, &mut work)
    })?;
    vector(m.py(), &values)
}

/// Eigenvalues and eigenvectors, as an `Eigen` of `pyrmqinfo._types`.
fn g_hermitian_eigen<T: Real>(
    m: &Bound<'_, PyModule>,
    d: i64,
    a: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[d]);
    let a = complexes::<T>(a)?;
    let mut values = real_zeros::<T>(n);
    let (mut vectors, mut work) = (zeros::<T>(n * n), zeros::<T>(n * n));
    let names = [
        "d",
        "a",
        "a_len",
        "values",
        "values_len",
        "vectors",
        "vectors_len",
        "work",
        "work_len",
    ];
    run(m, &names, || {
        ricemath_qinfo::hermitian_eigen(size(d), &a, &mut values, &mut vectors, &mut work)
    })?;
    let py = m.py();
    let eigen = py.import("pyrmqinfo._types")?.getattr("Eigen")?;
    Ok(eigen
        .call1((vector(py, &values)?, matrix(py, &vectors)?))?
        .unbind())
}

/// Square root of a positive semidefinite matrix.
fn g_psd_sqrt<T: Real>(
    m: &Bound<'_, PyModule>,
    d: i64,
    a: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[d]);
    let a = complexes::<T>(a)?;
    let (mut out, mut work) = (zeros::<T>(n * n), zeros::<T>(2 * n * n));
    let names = ["d", "a", "a_len", "out", "out_len", "work", "work_len"];
    run(m, &names, || {
        ricemath_qinfo::psd_sqrt(size(d), &a, &mut out, &mut work)
    })?;
    matrix(m.py(), &out)
}

/// Density matrix of a ket.
fn g_density_from_ket<T: Real>(
    m: &Bound<'_, PyModule>,
    d: i64,
    ket: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[d]);
    let ket = complexes::<T>(ket)?;
    let mut out = zeros::<T>(n * n);
    let names = ["d", "ket", "ket_len", "out", "out_len"];
    run(m, &names, || {
        ricemath_qinfo::density_from_ket(size(d), &ket, &mut out)
    })?;
    matrix(m.py(), &out)
}

/// Purity of a density matrix.
fn g_purity<T: Real>(
    m: &Bound<'_, PyModule>,
    d: i64,
    rho: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let rho = complexes::<T>(rho)?;
    let names = ["d", "rho", "rho_len", "result"];
    let value = run(m, &names, || ricemath_qinfo::purity(size(d), &rho))?;
    Ok(scalar(m.py(), value))
}

/// Kronecker product.
fn g_kron<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    a: &Bound<'_, PyAny>,
    db: i64,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[da, db]);
    let (a, b) = (complexes::<T>(a)?, complexes::<T>(b)?);
    let mut out = zeros::<T>(n * n);
    let names = ["da", "a", "a_len", "db", "b", "b_len", "out", "out_len"];
    run(m, &names, || {
        ricemath_qinfo::kron(size(da), &a, size(db), &b, &mut out)
    })?;
    matrix(m.py(), &out)
}

/// Partial trace.
fn g_partial_trace<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    db: i64,
    keep: i32,
    rho: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (_, valid) = storage(&[da, db]);
    let kept = clamp(i128::from(if keep == 0 { da } else { db }));
    let rho = complexes::<T>(rho)?;
    let mut out: Vec<Complex<T>> = zeros::<T>(if valid { kept * kept } else { 0 });
    let names = ["da", "db", "keep", "rho", "rho_len", "out", "out_len"];
    let keep = subsystem(m, &names, "keep", keep)?;
    run(m, &names, || {
        ricemath_qinfo::partial_trace(size(da), size(db), keep, &rho, &mut out)
    })?;
    matrix(m.py(), &out)
}

/// Partial transpose.
fn g_partial_transpose<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    db: i64,
    which: i32,
    rho: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[da, db]);
    let rho = complexes::<T>(rho)?;
    let mut out = zeros::<T>(n * n);
    let names = ["da", "db", "which", "rho", "rho_len", "out", "out_len"];
    let which = subsystem(m, &names, "which", which)?;
    run(m, &names, || {
        ricemath_qinfo::partial_transpose(size(da), size(db), which, &rho, &mut out)
    })?;
    matrix(m.py(), &out)
}

/// Negativity or log negativity, the core function `f`.
fn ppt_value<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    db: i64,
    rho: &Bound<'_, PyAny>,
    f: fn(usize, usize, &[Complex<T>], &mut [Complex<T>]) -> Result<T, ricemath_qinfo::Error>,
) -> PyResult<Py<PyAny>> {
    let (n, _) = storage(&[da, db]);
    let rho = complexes::<T>(rho)?;
    let mut work = zeros::<T>(2 * n * n);
    let names = ["da", "db", "rho", "rho_len", "work", "work_len", "result"];
    let value = run(m, &names, || f(size(da), size(db), &rho, &mut work))?;
    Ok(scalar(m.py(), value))
}

/// Negativity.
fn g_negativity<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    db: i64,
    rho: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    ppt_value(m, da, db, rho, ricemath_qinfo::negativity::<T>)
}

/// Log negativity.
fn g_log_negativity<T: Real>(
    m: &Bound<'_, PyModule>,
    da: i64,
    db: i64,
    rho: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    ppt_value(m, da, db, rho, ricemath_qinfo::log_negativity::<T>)
}

forms!(g_hermitian_eigenvalues => hermitian_eigenvalues, hermitian_eigenvalues_f32 (d: i64, a: &Bound<'_, PyAny>));
forms!(g_hermitian_eigen => hermitian_eigen, hermitian_eigen_f32 (d: i64, a: &Bound<'_, PyAny>));
forms!(g_psd_sqrt => psd_sqrt, psd_sqrt_f32 (d: i64, a: &Bound<'_, PyAny>));
forms!(g_density_from_ket => density_from_ket, density_from_ket_f32 (d: i64, ket: &Bound<'_, PyAny>));
forms!(g_purity => purity, purity_f32 (d: i64, rho: &Bound<'_, PyAny>));
forms!(g_kron => kron, kron_f32 (da: i64, a: &Bound<'_, PyAny>, db: i64, b: &Bound<'_, PyAny>));
forms!(g_partial_trace => partial_trace, partial_trace_f32 (da: i64, db: i64, keep: i32, rho: &Bound<'_, PyAny>));
forms!(g_partial_transpose => partial_transpose, partial_transpose_f32 (da: i64, db: i64, which: i32, rho: &Bound<'_, PyAny>));
forms!(g_negativity => negativity, negativity_f32 (da: i64, db: i64, rho: &Bound<'_, PyAny>));
forms!(g_log_negativity => log_negativity, log_negativity_f32 (da: i64, db: i64, rho: &Bound<'_, PyAny>));

/// Adds the functions of `_bind.py` to the module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    for function in [
        wrap_pyfunction!(hermitian_eigenvalues, module)?,
        wrap_pyfunction!(hermitian_eigenvalues_f32, module)?,
        wrap_pyfunction!(hermitian_eigen, module)?,
        wrap_pyfunction!(hermitian_eigen_f32, module)?,
        wrap_pyfunction!(psd_sqrt, module)?,
        wrap_pyfunction!(psd_sqrt_f32, module)?,
        wrap_pyfunction!(density_from_ket, module)?,
        wrap_pyfunction!(density_from_ket_f32, module)?,
        wrap_pyfunction!(purity, module)?,
        wrap_pyfunction!(purity_f32, module)?,
        wrap_pyfunction!(kron, module)?,
        wrap_pyfunction!(kron_f32, module)?,
        wrap_pyfunction!(partial_trace, module)?,
        wrap_pyfunction!(partial_trace_f32, module)?,
        wrap_pyfunction!(partial_transpose, module)?,
        wrap_pyfunction!(partial_transpose_f32, module)?,
        wrap_pyfunction!(negativity, module)?,
        wrap_pyfunction!(negativity_f32, module)?,
        wrap_pyfunction!(log_negativity, module)?,
        wrap_pyfunction!(log_negativity_f32, module)?,
    ] {
        module.add_function(function)?;
    }
    Ok(())
}
