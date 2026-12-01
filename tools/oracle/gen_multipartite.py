"""Generate multipartite fixtures: O=index sums, S=P rho P^T and one trace at a time, X=einsum.

Run with the oracle Python, -I, and --date YYYY-MM-DD. No crate code is called.
"""

import argparse
import importlib
import itertools
import math
import pathlib
import platform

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


def index(dims: list[int], digits: list[int]) -> int:
    """Return the row-major index of the digits (first subsystem most significant)."""
    out = 0
    for d, v in zip(dims, digits, strict=True):
        out = out * d + v
    return out


def digit_lists(dims: list[int]) -> list[tuple]:
    """Return all digit tuples in ascending index order."""
    return list(itertools.product(*(range(d) for d in dims)))


def definition(fn: str, dims: list[int], sel: list[int], a: list, total: object) -> list:
    """Apply the definition to the rows `a`; `total` adds the traced terms (ascending)."""
    if fn == PERM:
        groups = digit_lists([dims[p] for p in sel])
        src = [index(dims, [g[sel.index(s)] for s in range(len(dims))]) for g in groups]
        return [[a[i][j] for j in src] for i in src]
    kept = digit_lists([d for d, k in zip(dims, sel, strict=True) if k])
    traced = digit_lists([d for d, k in zip(dims, sel, strict=True) if not k])

    def full(u: tuple, c: tuple) -> int:
        iu, ic = iter(u), iter(c)
        return index(dims, [next(iu) if k else next(ic) for k in sel])

    return [[total([a[full(u, c)][full(v, c)] for c in traced]) for v in kept] for u in kept]


def independent(fn: str, dims: list[int], sel: list[int], a: list) -> list:
    """Route S: P rho P^T, or repeated bipartite traces (one subsystem at a time)."""
    if fn == PERM:
        n = len(a)
        p = mp.zeros(n, n)
        for g in digit_lists(dims):
            p[index([dims[s] for s in sel], [g[s] for s in sel]), index(dims, list(g))] = 1
        r = p * mp.matrix(a) * p.T
        return [[r[i, j] for j in range(n)] for i in range(n)]
    cur, left = a, list(dims)
    for s in reversed([s for s, k in enumerate(sel) if not k]):
        d, after = left[s], math.prod(left[s + 1:])
        at = [[(i // after) * d * after + x * after + i % after for x in range(d)]
              for i in range(len(cur) // d)]
        cur = [[mp.fsum(cur[u[x]][v[x]] for x in range(d)) for v in at] for u in at]
        del left[s]
    return cur


def route_x(fn: str, dims: list[int], sel: list[int], a: np.ndarray) -> np.ndarray:
    """Use numpy tensor operations in float64."""
    m = len(dims)
    r = a.reshape(dims + dims)
    if fn == PERM:
        return r.transpose(sel + [m + s for s in sel]).reshape(a.shape)
    cols = [m + s if sel[s] else s for s in range(m)]
    kept = [s for s in range(m) if sel[s]]
    size = math.prod(dims[s] for s in kept)
    out = np.einsum(r, list(range(m)) + cols, kept + [m + s for s in kept])
    return out.reshape(size, size)


def matrix(rng: np.random.Generator, n: int) -> np.ndarray:
    """Return a general complex f32 matrix; for n = 64 a sparse one (small data file)."""
    g = (rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))) / n
    if n == 64:
        g = np.where((rng.random((n, n)) < 0.02) | np.eye(n, dtype=bool), g, 0)
    return g.astype(np.complex64).astype(np.complex128)


def flat(z: object) -> list:
    """Return re, im parts in row-major order."""
    return [v for row in z for w in row for v in (w.real, w.imag)]


def joined(values: list) -> str:
    """Join numbers with `;` (`-` is none)."""
    return ";".join(map(repr, values)) or "-"


def value_row(case: tuple, a: np.ndarray, ty: str) -> list[str]:
    """Check O against S and X, and choose the C9 bound from the numpy mirror."""
    name, fn, dims, sel = case
    exact = [[mp.mpc(float(w.real), float(w.imag)) for w in row] for row in a]
    o = flat(definition(fn, dims, sel, exact, mp.fsum))
    args = [float(v) for v in flat(a)]
    scale = max(1.0, max(abs(float(v)) for v in o), math.hypot(*args))
    s = flat(independent(fn, dims, sel, exact))
    assert max(abs(v - w) for v, w in zip(o, s, strict=True)) <= mp.mpf("1e-35") * scale
    x = [float(v) for v in flat(route_x(fn, dims, sel, a))]
    assert max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) <= 1e-6 * scale
    ct = np.dtype("complex64" if ty == "f32" else "complex128")
    m = flat(definition(fn, dims, sel, a.astype(ct), lambda terms: sum(terms, ct.type(0))))
    unit = float(np.finfo("float32" if ty == "f32" else "float64").eps) * scale
    worst = max(abs(float(v - float(w))) for v, w in zip(o, m, strict=True))
    k = 32
    while k < 8 * worst / unit:
        k *= 2
    return [fn, "-", name, joined([len(dims), *dims, *sel]), joined(args), "-",
            joined([float(v) for v in o]), repr(scale), str(k), joined(x)]


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty in ("f64", "f32"):
        lines = [
            f"# generator gen_multipartite.py version 1.0; date {date}; precision 60 digits",
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
            "# O=mpmath index sums; S=P rho P^T and repeated traces, within 1e-35 scale; X=numpy.",
            "# Inputs are f32; ints=m;dims;keep(0/1) or m;dims;perm. scale=max(1,max abs(o),norm).",
            "# O: max abs(y-o)<=k*eps*scale; X: max abs(y-x)<=k*eps*scale+max abs(x-o).",
            "# k is the next power of two >= max(32,8*mirror_error/(eps*scale)).",
            "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx",
        ]
        rng = np.random.default_rng(20261201)
        for case in VALUES:
            lines.append("\t".join(value_row(case, matrix(rng, math.prod(case[2])), ty)))
        for name, fn, dims, sel, args, error in ERRORS:
            lines.append("\t".join([fn, "-", name, joined([len(dims), *dims, *sel]), joined(args),
                                    f"InvalidInput:{error}", "-", "1", "32", "-"]))
        path = ROOT / "tests/data" / f"multipartite{'_f32' if ty == 'f32' else ''}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
