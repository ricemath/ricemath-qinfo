"""Generate bipartite entropy fixtures: O=eighe, S=eig (60 digits), X=scipy.

Run with the oracle Python, -I, and --date YYYY-MM-DD. No crate code is called.
"""

import argparse
import importlib.util
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
eigvalsh = importlib.import_module("scipy.linalg").eigvalsh

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("mirror", ROOT / "tools/oracle/mirror.py")
assert SPEC is not None
assert SPEC.loader is not None
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)
SPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
assert SPEC is not None
assert SPEC.loader is not None
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)


def reference(a: np.ndarray, da: int, db: int, route: str) -> list:
    """Build marginal matrices by explicit sums for mpmath, tensor traces for scipy."""
    if route == "X":
        r = a.reshape(da, db, da, db)
        aa, bb = np.trace(r, axis1=1, axis2=3), np.trace(r, axis1=0, axis2=2)
    else:
        a = mp.matrix(a.tolist())
        aa = mp.matrix([[sum(a[i * db + k, j * db + k] for k in range(db))
                         for j in range(da)] for i in range(da)])
        bb = mp.matrix([[sum(a[i * db + k, i * db + col] for i in range(da))
                         for col in range(db)] for k in range(db)])
    entropies = []
    for matrix in (a, aa, bb):
        if route == "X":
            entropies.append(-sum(v * math.log2(v) for v in eigvalsh(matrix) if v > 1e-50))
        else:
            values = (mp.eighe(matrix, eigvals_only=True) if route == "O"
                      else mp.eig(matrix, left=False, right=False))
            entropies.append(F.ent([mp.re(v) for v in values if mp.re(v) > mp.mpf("1e-50")]))
    ab, sa, sb = entropies
    return [ab - sb, (sa + sb) - ab]


def mirror(a: np.ndarray, da: int, db: int, ty: str) -> list[float]:
    """Follow the stated cutoff and summation method in numpy f32 or f64."""
    t = M.Ty(ty)
    a = M.lower(t, a.astype(t.ct))
    matrices = [a, M.ptrace(t, da, db, "A", a), M.ptrace(t, da, db, "B", a)]
    sums = [M.entropy_of(t, M.psd_parts(t, v, "rho")[0]) for v in matrices]
    ab, sa, sb = sums
    return [float(ab - sb), float((sa + sb) - ab)]


def cases() -> list[tuple]:
    """Ten value cases and eight input-error cases, each used for both functions."""
    bell = np.zeros((4, 4), dtype=complex)
    bell[np.ix_([0, 3], [0, 3])] = 0.5
    values = [("bell", 2, 2, bell), ("product", 2, 2, np.eye(4) / 4)]
    values += [(f"werner-{p}", 2, 2, p * bell + (1 - p) * np.eye(4) / 4) for p in (0, 1 / 3, 1)]
    values += [("rank-deficient", 2, 2, np.diag([0.5, 0.25, 0.25, 0]))]
    rng = np.random.default_rng(20261201)
    for da, db in ((2, 3), (3, 3)):
        g = rng.normal(size=(da * db, 2 * da * db)) + 1j * rng.normal(size=(da * db, 2 * da * db))
        a = g @ g.conj().T
        values.append(("mixed", da, db, a / np.trace(a).real))
    values += [("scaled", 2, 2, bell * 2**-20), ("trivial-A", 1, 2, np.diag([0.75, 0.25]))]
    rows = [(name, da, db, a, 3 * (da * db) ** 2, "-") for name, da, db, a in values]
    for name, da, db, a, work, error in (
        ("da-first", 0, 0, [], 0, "da"),
        ("rho-nonhermitian", 1, 2, [[0.5, 0.25], [0, 0.5]], 0, "rho"),
        ("db-zero", 2, 0, [], 0, "db"),
        ("db-product", 8, 9, [], 0, "db"),
        ("rho-short", 2, 2, [], 0, "rho"),
        ("rho-nan", 1, 1, [[float("nan")]], 0, "rho"),
        ("rho-negative", 2, 2, np.diag([-0.5, 0.5, 0.5, 0.5]), 48, "rho"),
        ("work-short", 2, 2, bell, 47, "work"),
    ):
        rows.append((name, da, db, a, work, f"InvalidInput:{error}"))
    return rows


def main() -> None:
    """Check O against S and choose C9 bounds from the independent float mirror."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty in ("f64", "f32"):
        lines = [
            f"# generator gen_bipartite_entropy.py version 1.0; date {date}; precision 60 digits",
            (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
             f"numpy {np.__version__}; scipy {scipy.__version__}"),
            "# O=eighe; S=eig agrees within 1e-35 scale; X=scipy eigvalsh float64.",
            "# Inputs are f32; ints=da;db;work_len. scale=max(1,abs(o),norm(args)).",
            "# O: abs(y-o)<=k*eps*scale; X: abs(y-x)<=k*eps*scale+abs(x-o).",
            "# k is the next power of two >= max(32,8*mirror_error/(eps*scale)).",
            "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx",
        ]
        for name, da, db, raw, work, error in cases():
            a = np.asarray(raw, dtype=np.complex64).astype(np.complex128)
            if error == "-":
                a = np.tril(a, -1) + np.tril(a, -1).conj().T + np.diag(a.diagonal().real)
            args = [float(v) for z in a.flat for v in (z.real, z.imag)]
            o, x, m = [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]
            if error == "-":
                o, s, x = (reference(a, da, db, route) for route in ("O", "S", "X"))
                assert max(abs(v - w) for v, w in zip(o, s, strict=True)) < mp.mpf("1e-35"), (
                    name,
                    o,
                    s,
                )
                m = mirror(a, da, db, ty)
            for j, fn in enumerate(("conditional_entropy", "mutual_information")):
                result = ["-", "1", "32", "-"]
                if error == "-":
                    scale = max(1, abs(float(o[j])), math.hypot(*args))
                    assert abs(float(o[j]) - x[j]) <= 1e-6 * scale
                    eps = float(np.finfo("float32" if ty == "f32" else "float64").eps)
                    k = 32
                    while k < 8 * abs(m[j] - float(o[j])) / (eps * scale):
                        k *= 2
                    result = [repr(float(o[j])), repr(scale), str(k), repr(float(x[j]))]
                lines.append(
                    "\t".join(
                        [
                            fn,
                            "-",
                            name,
                            f"{da};{db};{work}",
                            ";".join(map(repr, args)) or "-",
                            error,
                            *result,
                        ]
                    )
                )
        path = ROOT / "tests/data" / f"bipartite_entropy{'_f32' if ty == 'f32' else ''}.tsv"
        path.parent.mkdir(exist_ok=True)
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
