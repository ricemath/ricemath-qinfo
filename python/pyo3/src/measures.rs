//! The functions of `python/pyrmqinfo/_measures.py`: measures, channels, representations and
//! Haar sampling.

use pyo3::prelude::*;

/// Adds the functions of `_measures.py` to the module.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the measures functions come in the next step"
)]
pub(crate) fn register(_module: &Bound<'_, PyModule>) -> PyResult<()> {
    Ok(())
}
