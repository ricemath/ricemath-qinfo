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


def index(dims: list[int], digits: list[int]) -> int:
    """Return the row-major index of the digits (first subsystem most significant)."""
    out = 0
    for d, v in zip(dims, digits, strict=True):
        out = out * d + v
    return out


def digit_lists(dims: list[int]) -> list[tuple]:
    """Return all digit tuples in ascending index order."""
    return list(itertools.product(*(range(d) for d in dims)))


def route_o(fn: str, dims: list[int], sel: list[int], a: list) -> list:
    """Apply the definition: index sums in mpmath. `a` is a list of rows."""
    m = len(dims)
    if fn == PERM:
        out_dims = [dims[p] for p in sel]
        src = [index(dims, [g[sel.index(s)] for s in range(m)]) for g in digit_lists(out_dims)]
        return [[a[i][j] for j in src] for i in src]
    kept = digit_lists([d for d, k in zip(dims, sel, strict=True) if k])
    traced = digit_lists([d for d, k in zip(dims, sel, strict=True) if not k])

    def full(u: tuple, c: tuple) -> int:
        iu, ic = iter(u), iter(c)
        return index(dims, [next(iu) if k else next(ic) for k in sel])

    return [[mp.fsum(a[full(u, c)][full(v, c)] for c in traced) for v in kept] for u in kept]


def route_s(fn: str, dims: list[int], sel: list[int], a: list) -> list:
    """Compute P rho P^T, or repeated bipartite traces (one subsystem at a time)."""
    n = math.prod(dims)
    if fn == PERM:
        p = mp.zeros(n, n)
        out_dims = [dims[s] for s in sel]
        for g in digit_lists(dims):
            p[index(out_dims, [g[s] for s in sel]), index(dims, list(g))] = 1
        r = p * mp.matrix(a) * p.T
        return [[r[i, j] for j in range(n)] for i in range(n)]
    cur, left = a, list(dims)
    for s in reversed(range(len(dims))):
        if sel[s]:
            continue
        before, d, after = math.prod(left[:s]), left[s], math.prod(left[s + 1:])
        size = before * after
        at = [[(i // after) * d * after + x * after + i % after for x in range(d)]
              for i in range(size)]
        cur = [[mp.fsum(cur[at[i][x]][at[j][x]] for x in range(d)) for j in range(size)]
               for i in range(size)]
        del left[s]
    return cur


def route_x(fn: str, dims: list[int], sel: list[int], a: np.ndarray) -> np.ndarray:
    """Use numpy tensor operations in float64."""
    m = len(dims)
    r = a.reshape(dims + dims)
    if fn == PERM:
        n = math.prod(dims)
        return r.transpose(sel + [m + s for s in sel]).reshape(n, n)
    rows = list(range(m))
    cols = [m + s if sel[s] else s for s in range(m)]
    kept = [s for s in range(m) if sel[s]]
    size = math.prod(dims[s] for s in kept)
    return np.einsum(r, rows + cols, kept + [m + s for s in kept]).reshape(size, size)


def mirror(fn: str, dims: list[int], sel: list[int], a: np.ndarray) -> np.ndarray:
    """Follow the stated method in the precision of `a`: ascending traced sums from 0."""
    if fn == PERM:
        return route_x(fn, dims, sel, a)  # a permutation of entries is exact
    kept = digit_lists([d for d, k in zip(dims, sel, strict=True) if k])
    traced = digit_lists([d for d, k in zip(dims, sel, strict=True) if not k])

    def full(u: tuple, c: tuple) -> int:
        iu, ic = iter(u), iter(c)
        return index(dims, [next(iu) if k else next(ic) for k in sel])

    out = np.zeros((len(kept), len(kept)), dtype=a.dtype)
    for i, u in enumerate(kept):
        for j, v in enumerate(kept):
            total = a.dtype.type(0)
            for c in traced:
                total = total + a[full(u, c), full(v, c)]
            out[i, j] = total
    return out


def matrix(rng: np.random.Generator, n: int) -> np.ndarray:
    """Return a general complex f32 matrix; for n = 64 a sparse one (small data file)."""
    g = (rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))) / n
    if n == 64:
        mask = rng.random((n, n)) < 0.02
        np.fill_diagonal(mask, True)
        g = np.where(mask, g, 0)
    return g.astype(np.complex64).astype(np.complex128)


def value_cases() -> list[tuple]:
    """Sixteen value rows: (case, function, dims, keep or perm)."""
    q2, q4, q6 = [2, 2], [2, 2, 2, 2], [2] * 6
    return [
        ("all", PT, q2, [1, 1]),
        ("none", PT, q2, [0, 0]),
        ("second", PT, q2, [0, 1]),
        ("swap", PERM, q2, [1, 0]),
        ("middle", PT, [2, 3, 2], [0, 1, 0]),
        ("ends", PT, [2, 3, 2], [1, 0, 1]),
        ("cycle", PERM, [2, 3, 2], [2, 0, 1]),
        ("middle", PT, q4, [0, 1, 1, 0]),
        ("none", PT, q4, [0, 0, 0, 0]),
        ("reverse", PERM, q4, [3, 2, 1, 0]),
        ("ends", PT, [3, 2, 4], [1, 0, 1]),
        ("all", PT, [3, 2, 4], [1, 1, 1]),
        ("cycle", PERM, [3, 2, 4], [1, 2, 0]),
        ("reverse", PERM, [3, 2, 4], [2, 1, 0]),
        ("middle", PT, q6, [0, 0, 1, 1, 0, 0]),
        ("mixed", PERM, q6, [5, 0, 4, 1, 3, 2]),
    ]


def error_cases() -> list[tuple]:
    """Eight input-error rows: (case, function, dims, keep or perm, rho args, name)."""
    ok = [0.25, 0.0] * 16
    return [
        ("dims-empty", PT, [], [], [], "dims"),
        ("dims-zero", PERM, [2, 0], [0, 0], [], "dims"),
        ("dims-product", PT, [9, 8], [1], [], "dims"),
        ("keep-length", PT, [2, 2], [1], [], "keep"),
        ("perm-repeat", PERM, [2, 2], [0, 0], [], "perm"),
        ("rho-nan", PT, [1], [1], [float("nan"), 0.0], "rho"),
        ("rho-short", PERM, [2, 2], [1, 0], ok[:30], "rho"),
        ("out-short", PT, [2, 2], [1, 0], ok, "out"),
    ]


def joined(values: list) -> str:
    """Join numbers with `;` (`-` is none)."""
    return ";".join(map(repr, values)) or "-"


def flat(z: np.ndarray) -> list[float]:
    """Return re;im pairs in row-major order."""
    return [float(v) for w in np.asarray(z).reshape(-1) for v in (w.real, w.imag)]


def value_row(case: tuple, a: np.ndarray, ty: str) -> list[str]:
    """Check O against S and X, and choose the C9 bound from the mirror."""
    name, fn, dims, sel = case
    exact = [[mp.mpc(float(w.real), float(w.imag)) for w in row] for row in a]
    o, s = (route(fn, dims, sel, exact) for route in (route_o, route_s))
    parts = [v for row in o for w in row for v in (w.real, w.imag)]
    other = [v for row in s for w in row for v in (w.real, w.imag)]
    args = flat(a)
    scale = max(1.0, max(abs(float(v)) for v in parts), math.hypot(*args))
    assert max(abs(v - w) for v, w in zip(parts, other, strict=True)) <= mp.mpf("1e-35") * scale
    x = flat(route_x(fn, dims, sel, a))
    assert max(abs(float(v) - w) for v, w in zip(parts, x, strict=True)) <= 1e-6 * scale
    ct = np.complex64 if ty == "f32" else np.complex128
    m = flat(mirror(fn, dims, sel, a.astype(ct)))
    eps = float(np.finfo("float32" if ty == "f32" else "float64").eps)
    worst = max(abs(float(v - w)) for v, w in zip(parts, m, strict=True))
    k = 32
    while k < 8 * worst / (eps * scale):
        k *= 2
    return [fn, "-", name, joined([len(dims), *dims, *sel]), joined(args), "-",
            joined([float(v) for v in parts]), repr(scale), str(k), joined(x)]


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
        for case in value_cases():
            lines.append("\t".join(value_row(case, matrix(rng, math.prod(case[2])), ty)))
        for name, fn, dims, sel, args, error in error_cases():
            fields = [fn, "-", name, joined([len(dims), *dims, *sel]), joined(args),
                      f"InvalidInput:{error}", "-", "1", "32", "-"]
            lines.append("\t".join(fields))
        path = ROOT / "tests/data" / f"multipartite{'_f32' if ty == 'f32' else ''}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
