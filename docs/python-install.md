# Install pyrmathqinfo

## Install from PyPI

Run this command:

```sh
pip install pyrmathqinfo
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheel has the tag `cp311-abi3`.
One wheel for each platform works with Python 3.11 and with all later versions.
The wheel has no runtime dependency.
See [the wheel notes](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathqinfo
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathqinfo
```

## Check the install

Run this program:

```python
import pyrmathqinfo as q

print(q.purity(2, (0.5, 0, 0, 0.5)))
```

The program prints `0.5`.
If the import fails, read the section "When no wheel matches your platform".

## When no wheel matches your platform

Build the wheel from a checkout of the repository.
You need the Rust toolchain and maturin.
The file `rust-toolchain.toml` selects the `stable` channel with the components `clippy` and `rustfmt`.
The pyo3 package needs Rust 1.85 or later (`rust-version` in `python/pyo3/Cargo.toml`).

These steps are the steps of the wheel build in `tools/gate.sh`.
Run them in the root folder of the checkout.

1. Build the C library:

   ```sh
   cargo build --release -p ricemath-qinfo-capi
   ```

2. Copy the C library into the package folder.
   This example is for Linux.
   The file name is `libricemath_qinfo_capi.dylib` on macOS and `ricemath_qinfo_capi.dll` on Windows.

   ```sh
   mkdir -p python/pyrmathqinfo/_lib
   cp target/release/libricemath_qinfo_capi.so python/pyrmathqinfo/_lib/
   ```

3. Build the wheel:

   ```sh
   cd python
   PYO3_PYTHON=python3 maturin build --release --offline --locked -i python3 --target-dir ../target/maturin -o ../target/wheels
   ```

4. Install the wheel from the folder `target/wheels`:

   ```sh
   pip install ../target/wheels/pyrmathqinfo-*.whl
   ```

The flags `--offline` and `--locked` are the flags that the gate uses.

## Use a C library that you built

The environment variable `RICEMATH_QINFO_LIB` gives the path of a C library.
The package loads this file and ignores all other libraries.
Without the variable, the package looks for the library in this order:

1. The folder `_lib` in the installed package (the wheel has the library there).
2. The folder `target/release` in the checkout.

On Linux, the second place is the file `target/release/libricemath_qinfo_capi.so`.

If the package finds no library, the import raises `LibraryNotFoundError`.
This class is an `OSError`.
The message names the variable, the wheel library path and the checkout library path.
It ends with the error of the system.
The message has this form:

```text
LibraryNotFoundError: RICEMATH_QINFO_LIB=None; wheel library: <wheel library path>; repository library: <checkout library path>: <system error>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathqinfo
```
