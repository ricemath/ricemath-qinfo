"""Generate multipartite fixtures: O=index sums, S=P rho P^T and one trace at a time, X=einsum.

Run with the oracle Python, -I, and --date YYYY-MM-DD. No crate code is called.
"""

import argparse
import importlib
import math
import pathlib
import platform
from collections.abc import Callable
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
PT, PERM = "partial_trace_multi", "permute_subsystems"
Q2, Q4, Q6 = [2, 2], [2, 2, 2, 2], [2] * 6
# Value rows: (case, function, dims, keep or perm).
VALUES = [
    ("all", PT, Q2, [1, 1]), ("none", PT, Q2, [0, 0]), ("second", PT, Q2, [0, 1]),
    ("swap", PERM, Q2, [1, 0]), ("middle", PT, [2, 3, 2], [0, 1, 0]),
    ("ends", PT, [2, 3, 2], [1, 0, 1]), ("cycle", PERM, [2, 3, 2], [2, 0, 1]),
    ("middle", PT, Q4, [0, 1, 1, 0]), ("none", PT, Q4, [0, 0, 0, 0]),
    ("reverse", PERM, Q4, [3, 2, 1, 0]), ("ends", PT, [3, 2, 4], [1, 0, 1]),
    ("all", PT, [3, 2, 4], [1, 1, 1]), ("cycle", PERM, [3, 2, 4], [1, 2, 0]),
    ("reverse", PERM, [3, 2, 4], [2, 1, 0]), ("middle", PT, Q6, [0, 0, 1, 1, 0, 0]),
    ("mixed", PERM, Q6, [5, 0, 4, 1, 3, 2]),
]
OK = [0.25, 0.0] * 16
# Error rows: (case, function, dims, keep or perm, rho args, argument name).
ERRORS = [
    ("dims-empty", PT, [], [], [], "dims"), ("dims-zero", PERM, [2, 0], [0, 0], [], "dims"),
    ("dims-product", PT, [9, 8], [1], [], "dims"), ("keep-length", PT, Q2, [1], [], "keep"),
    ("perm-repeat", PERM, Q2, [0, 0], [], "perm"),
    ("rho-nan", PT, [1], [1], [float("nan"), 0.0], "rho"),
    ("rho-short", PERM, Q2, [1, 0], OK[:30], "rho"), ("out-short", PT, Q2, [1, 0], OK, "out"),
]


def definition(fn: str, dims: list[int], sel: list[int], a: list | np.ndarray,
               total: Callable[[list], Any]) -> list:
    """Apply the definition to the rows `a`; `total` adds the traced terms (ascending)."""
    index = np.arange(math.prod(dims)).reshape(dims)
    if fn == PERM:
        src = index.transpose(sel).ravel()
        return [[a[i][j] for j in src] for i in src]
    # full[u][c]: the full index of the kept digits u and the traced digits c.
    axes = sorted(range(len(dims)), key=lambda s: not sel[s])
    kept = math.prod(d for d, k in zip(dims, sel, strict=True) if k)
    full = index.transpose(axes).reshape(kept, -1)
    return [[total([a[i][j] for i, j in zip(u, v, strict=True)]) for v in full] for u in full]


def independent(fn: str, dims: list[int], sel: list[int], a: list) -> list:
    """Route S: P rho P^T, or repeated bipartite traces (one subsystem at a time)."""
    if fn == PERM:
        p = mp.zeros(len(a), len(a))
        for g in np.ndindex(*dims):
            row = np.ravel_multi_index([g[s] for s in sel], [dims[s] for s in sel])
            p[int(row), int(np.ravel_multi_index(g, dims))] = 1
        return (p * mp.matrix(a) * p.T).tolist()
    cur, left = a, dims.copy()
    for s in reversed([s for s, k in enumerate(sel) if not k]):
        d, after = left[s], math.prod(left[s + 1:])
        at = [[(i // after) * d * after + x * after + i % after for x in range(d)]
              for i in range(len(cur) // d)]
        cur = [[mp.fsum(cur[u[x]][v[x]] for x in range(d)) for v in at] for u in at]
        del left[s]
    return cur


def line(fn: str, case: str, dims: list[int], sel: list[int], args: list[float],
         tail: list[str]) -> str:
    """Join one data row; `tail` holds the columns from `error` to `x`."""
    ints = ";".join(map(repr, [len(dims), *dims, *sel]))
    return "\t".join([fn, "-", case, ints, ";".join(map(repr, args)) or "-", *tail])


def value_row(case: tuple, a: np.ndarray, ty: str) -> str:
    """Check O against S and X (numpy), and choose the C9 bound from the numpy mirror."""
    name, fn, dims, sel = case
    m, r = len(dims), a.reshape(dims + dims)
    if fn == PERM:
        x_matrix = r.transpose(sel + [m + s for s in sel]).reshape(a.shape)
    else:
        kept = [s for s in range(m) if sel[s]]
        cols = [m + s if sel[s] else s for s in range(m)]
        size = math.prod(dims[s] for s in kept)
        out_axes = kept + [m + s for s in kept]
        x_matrix = np.einsum(r, list(range(m)) + cols, out_axes).reshape(size, size)
    exact = [[mp.mpc(w) for w in row] for row in a.tolist()]
    ct = np.dtype("complex64" if ty == "f32" else "complex128")
    matrices = (a, definition(fn, dims, sel, exact, mp.fsum),
                independent(fn, dims, sel, exact), x_matrix,
                definition(fn, dims, sel, a.astype(ct), lambda terms: sum(terms, ct.type(0))))
    args, o, s, x, mirrored = ([v for row in z for w in row for v in (w.real, w.imag)]
                               for z in matrices)
    args, x = [float(v) for v in args], [float(v) for v in x]
    scale = max(1.0, *(abs(float(v)) for v in o), math.hypot(*args))
    assert max(abs(v - w) for v, w in zip(o, s, strict=True)) <= mp.mpf("1e-35") * scale
    assert max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) <= 1e-6 * scale
    worst = max(abs(float(v - float(w))) for v, w in zip(o, mirrored, strict=True))
    k = 32
    while k < 8 * worst / (float(np.finfo(ct).eps) * scale):
        k *= 2
    tail = ["-", ";".join(repr(float(v)) for v in o), repr(scale), str(k), ";".join(map(repr, x))]
    return line(fn, name, dims, sel, args, tail)


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty in ("f64", "f32"):
        lines = [
            (f"# gen_multipartite.py 1.0; {date}; Python {platform.python_version()};"
             f" mpmath {mp.__version__} (60 digits); numpy {np.version.version}"),
            "# O=index sums; S=P rho P^T, repeated traces (1e-35 scale); X=numpy; inputs f32.",
            ("# O: |y-o|<=k*eps*scale; X: |y-x|<=k*eps*scale+|x-o|;"
             " k=next 2^p>=max(32,8*mirror_err/(eps*scale))."),
            "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx",
        ]
        rng = np.random.default_rng(20261201)
        for case in VALUES:
            # A general complex f32 matrix; for n = 64 a sparse one (small data file).
            n = math.prod(case[2])
            g = (rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))) / n
            if n == 64:
                g = np.where((rng.random((n, n)) < 0.02) | np.eye(n, dtype=bool), g, 0)
            lines.append(value_row(case, g.astype(np.complex64).astype(np.complex128), ty))
        lines += [line(fn, name, dims, sel, args, [f"InvalidInput:{error}", "-", "1", "32", "-"])
                  for name, fn, dims, sel, args, error in ERRORS]
        path = ROOT / "tests/data" / f"multipartite{'_f32' if ty == 'f32' else ''}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
