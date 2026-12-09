# pyrmathqinfo wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel has the Python tag `cp311` and the ABI tag `abi3`.
It works with CPython 3.11 and later.

| Runner | CPU | Platform tag | C library in the wheel |
|---|---|---|---|
| `ubuntu-24.04` | x86_64 | `manylinux_2_28_x86_64` | `libricemath_qinfo_capi.so` |
| `ubuntu-24.04-arm` | aarch64 | `manylinux_2_28_aarch64` | `libricemath_qinfo_capi.so` |
| `macos-15-intel` | x86_64 | `macosx_<version>_x86_64` | `libricemath_qinfo_capi.dylib` |
| `macos-15` | arm64 | `macosx_<version>_arm64` | `libricemath_qinfo_capi.dylib` |
| `windows-2022` | AMD64 | `win_amd64` | `ricemath_qinfo_capi.dll` |

The workflow sets `manylinux: '2_28'` for the Linux wheels.
The workflow sets no minimum macOS version.
No musllinux wheel and no 32-bit wheel is built.
The workflow builds no source distribution.

## What is inside a wheel

The wheel has these parts:

- The compiled pyo3 module `pyrmathqinfo/_native_pyo3.abi3.so`.
- The C library in the folder `pyrmathqinfo/_lib/`.
- The ctypes layer: `_native.py`, `_bind.py`, `_measures.py` and `_types.py`.
- `__init__.py`, the type stubs `__init__.pyi` and the marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE`.

The wheel has no runtime dependency (`dependencies = []`).
The compiled module has the extension `.abi3.so` on Linux.
Read [the notes for Python users](python-notes.md) to see which layer runs each function.

## How the workflow tests a wheel

Each job builds the C library, builds the wheel with maturin and installs it in a new virtual environment.
Then the job replays the fixture rows with pytest.
The job keeps the wheel as a workflow artifact with the name `wheels-<runner>-<arch>`.

## How a release is made

The workflow builds the wheels and publishes them to PyPI when you push a tag that matches `py-v*`.
The tag `py-v<version>` must name the `version` in `python/pyproject.toml`, for example `py-v0.1.1` for version `0.1.1`.
The Rust tag `v*` does not start the workflow.
A run that you start by hand (`workflow_dispatch`) builds the wheels only.

The job `publish` runs after the job `wheels`.
It uses PyPI trusted publishing, with no token and no secret.
It stops with an error if the version and the tag differ, or if a file in `dist` does not start with `pyrmathqinfo-`.
Read [the release steps](python-release.md) for the full procedure.
