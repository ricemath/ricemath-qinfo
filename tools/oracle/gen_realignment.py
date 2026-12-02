"""Generate realignment references: mpmath 60 digits, numpy SVD, float Jacobi mirror."""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from importlib import metadata

import numpy as np

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
M = importlib.import_module("mirror")


def mirror(r: np.ndarray, ty: str) -> list[float]:
    """Compute the Gram matrix in ascending index order, then the cutoff square-root sum."""
    t = M.Ty(ty)
    r = r.astype(t.ct)
    d, width = r.shape
    gram = np.zeros((d, d), dtype=t.ct)
    for i in range(d):
        for j in range(i + 1):
            for k in range(width):
                a, b = r[i, k], r[j, k].conjugate()
                v = t.ct(complex(a.real * b.real - a.imag * b.imag,
                                 a.real * b.imag + a.imag * b.real))
                gram[i, j] += v
    vals, _ = M.jacobi(t, gram, vectors=False)
    c, total = M.cutoff(t, d, vals), t.real(0)
    for v in vals:
        if v > c:
            total += np.sqrt(v)
    return [float(total)]


def cases() -> list[tuple]:
    """Return product, Bell, Werner, isotropic, rectangular random and edge cases."""
    bell = np.zeros((4, 4), dtype=complex)
    bell[np.ix_([0, 3], [0, 3])] = 0.5
    values = [("product", 2, 2, np.diag([1, 0, 0, 0])),
              ("mixed-product", 2, 3, np.eye(6) / 6), ("bell", 2, 2, bell)]
    values += [(f"werner-{p}", 2, 2, p * bell + (1 - p) * np.eye(4) / 4)
               for p in (0, 1 / 3, 0.5, 1)]
    ket = np.eye(3).reshape(-1) / np.sqrt(3)
    values += [(f"isotropic-{p}", 3, 3, p * np.outer(ket, ket) + (1 - p) * np.eye(9) / 9)
               for p in (0, 0.25, 0.5, 1)]
    rng = np.random.default_rng(20261201)
    for da, db in ((2, 3), (3, 2), (3, 3)):
        a = rng.normal(size=(da * db, da * db)) + 1j * rng.normal(size=(da * db, da * db))
        rho = a @ a.conj().T
        values.append(("random", da, db, rho / np.trace(rho).real))
    values += [("scalar", 1, 1, np.ones((1, 1))), ("zero", 3, 2, np.zeros((6, 6)))]
    rows = [(name, da, db, M.flat((np.tril(a, -1) + np.tril(a, -1).conj().T
                                + np.diag(a.diagonal().real)).astype(np.complex64)), "-")
            for name, da, db, a in values]
    rows += [("error", da, db, a, err) for da, db, a, err in (
        (0, 0, [], "da"), (9, 0, [], "da"), (2, 0, [], "db"),
        (2, 33, [], "db"), (2, 2, [], "rho"), (1, 1, [math.nan, 0], "rho"),
        (1, 1, [1, 1], "rho"), (2, 2, [0, 0, 1, 0] + [0] * 28, "rho"),
        (2, 2, M.flat(bell), "buffer"), (1, 1, [1, math.inf], "rho"),
        (65, 1, [], "da"), (1, 65, [], "db"))]
    return rows


def row(case: tuple, function: str, ty: str) -> str:
    """Build one reference row, measuring k from the float mirror, never from Rust."""
    name, da, db, args, error = case
    need = da * da * db * db + (2 * da**4 if function == "ccnr_norm" else 0)
    size = need + 1 if error == "-" else (need - 1 if error == "buffer" else 4)
    error = ("out" if function == "realign" else "work") if error == "buffer" else error
    head = [function, "-", name, f"{da};{db};{size}", ";".join(map(repr, args)) or "-",
            f"InvalidInput:{error}" if error != "-" else "-"]
    if error != "-":
        return "\t".join(head + ["-"] * 4)
    n = da * db
    rho = np.array([complex(*args[k:k + 2]) for k in range(0, len(args), 2)]).reshape(n, n)
    r = rho.reshape(da, db, da, db).transpose(0, 2, 1, 3).reshape(da * da, db * db)
    oracle = mp.matrix(da * da, db * db)
    for i in range(da):
        for j in range(db):
            for k in range(da):
                for b in range(db):
                    pos = 2 * ((i * db + j) * n + k * db + b)
                    oracle[i * da + k, j * db + b] = mp.mpc(*args[pos:pos + 2])
    if function == "realign":
        o = [v for z in oracle for v in (z.real, z.imag)]
        x, mirrored = M.flat(r), M.flat(r)
    else:
        o = [sum(mp.svd(oracle, compute_uv=False))]
        x, mirrored = [float(np.linalg.svd(r, compute_uv=False).sum())], mirror(r, ty)
    scale = max(1.0, *(abs(float(v)) for v in o), float(np.linalg.norm(rho)))
    if max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) > 1e-6 * scale:
        msg = f"O/X disagreement: {name}"
        raise SystemExit(msg)
    eps = float(np.finfo(np.float32 if ty == "f32" else np.float64).eps)
    worst = max(abs(mp.mpf(v) - w) for v, w in zip(mirrored, o, strict=True))
    k = max(32, 2**math.ceil(math.log2(max(1.0, float(8 * worst / (eps * scale))))))
    return "\t".join([*head, ";".join(str(float(v)) for v in o), repr(scale), str(k),
                      ";".join(map(repr, x))])


def main() -> None:
    """Write both precision files with reproducible inputs and provenance headers."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        header = ("# tools/oracle/gen_realignment.py; version 1;"
                  f" python {platform.python_version()};"
                  f" mpmath {mp.__version__}; numpy {np.__version__};"
                  f" scipy {metadata.version('scipy')}; date {date}; precision 60 digits;"
                  " f32 inputs; bound |y-o| <= k*eps*scale;"
                  " scale=max(1,max|o|,norm(args)); k=power of two >= 8*mirror error, min 32")
        lines = [header, "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        lines += [row(c, fn, ty) for c in cases() for fn in ("realign", "ccnr_norm")]
        (ROOT / f"tests/data/realignment{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
