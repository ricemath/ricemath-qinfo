"""Generate pure concurrence values from mpmath, numpy and the float mirror."""
import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
M = importlib.import_module("mirror")


def value(a: np.ndarray, da: int, db: int, route: str) -> mp.mpf | float:
    """Evaluate the minor formula (O) or reduced purity identity (X)."""
    if route == "X":
        matrix = a.reshape(da, db)
        rho = matrix @ matrix.conj().T / np.vdot(a, a).real
        return math.sqrt(max(0.0, 2 * (1 - np.trace(rho @ rho).real)))
    z = [[mp.mpc(float(v.real), float(v.imag)) for v in row] for row in a.reshape(da, db)]
    norm = sum(abs(q) ** 2 for row in z for q in row)
    s = mp.fsum(abs(z[i][k] * z[j][col] - z[i][col] * z[j][k]) ** 2
                for i in range(da) for j in range(i + 1, da)
                for k in range(db) for col in range(k + 1, db))
    return 2 * mp.sqrt(s) / norm


def cases() -> list[tuple[str, int, int, np.ndarray]]:
    """Build deterministic normalized random and known pure kets."""
    out = []
    for da, db in ((2, 2), (2, 3), (3, 3), (2, 8), (4, 4), (8, 8)):
        for seed in range(2):
            rng = np.random.default_rng(20261201 + seed * 101 + da * 10 + db)
            q = rng.normal(size=da * db) + 1j * rng.normal(size=da * db)
            q = (q / np.linalg.norm(q)).astype(np.complex64).astype(np.complex128)
            out.append((f"random-{da}-{db}-{seed}", da, db, q))
        q = np.zeros(da * db, dtype=np.complex128)
        q[0] = 1 / math.sqrt(da)
        for k in range(1, min(da, db)):
            q[k * db + k] = 1 / math.sqrt(da)
        out.append((f"max-ent-{da}-{db}", da, db, q))
    q = np.array([0.5, 0, 0, 0, 0, 0, 0, 0.5], dtype=np.complex128)
    out += [("product", 2, 2, np.array([1, 0, 0, 0], dtype=complex)),
            ("bell", 2, 2, np.array([1, 0, 0, 1], dtype=complex)),
            ("unnormalized", 2, 2, q[:4])]
    return out


def write_rows(ty: str, date: str) -> None:
    """Generate both function rows for each case in one precision."""
    lines = [
        f"# generator gen_pure_concurrence.py version 1.0; date {date}; precision 60 digits",
        (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {scipy.__version__}"),
        "# O=mpmath minors at 60 digits; X=numpy float64 normalized reduced purity.",
        "# Inputs are f32; scale=max(1,abs(o),norm(args)); O bound k*eps*scale.",
        "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx",
    ]
    for name, da, db, raw in cases():
        a = raw.astype(np.complex64).astype(np.complex128)
        for fn, dims in (("i_concurrence", f"{da};{db}"), ("concurrence_pure", "-")):
            if fn == "concurrence_pure" and (da, db) != (2, 2):
                continue
            d1, d2 = (2, 2) if fn == "concurrence_pure" else (da, db)
            input_a = a[:4] if fn == "concurrence_pure" else a
            if fn == "concurrence_pure" and name == "bell":
                input_a = np.array([1, 0, 0, 1], dtype=np.complex128)
            with mp.workdps(60):
                o = float(value(input_a, d1, d2, "O"))
            x = float(value(input_a, d1, d2, "X"))
            mirror = M.Ty(ty)
            zz = input_a.astype(mirror.ct).reshape(d1, d2)
            norm = np.sum(np.abs(zz) ** 2, dtype=mirror.rt)
            minors = mirror.rt(0)
            for i in range(d1):
                for j in range(i + 1, d1):
                    for k in range(d2):
                        for col in range(k + 1, d2):
                            m = zz[i, k] * zz[j, col] - zz[i, col] * zz[j, k]
                            minors = mirror.rt(minors + mirror.rt(np.abs(m) ** 2))
            mm = float(mirror.rt(2) * mirror.rt(np.sqrt(minors)) / norm)
            scale = max(1.0, abs(o), float(np.linalg.norm(input_a)))
            eps = np.finfo(np.float32 if ty == "f32" else np.float64).eps
            k = 32
            while k < 8 * abs(o - mm) / (eps * scale):
                k *= 2
            row_arg = ";".join(repr(float(v)) for z in input_a for v in (z.real, z.imag))
            fields = (fn, "-", name, dims, row_arg, "-", repr(o), repr(scale), str(k), repr(x))
            lines.append("\t".join(fields))
    suffix = "_f32" if ty == "f32" else ""
    path = ROOT / "tests/data" / f"pure_concurrence{suffix}.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Parse the generation date and write the f64 and f32 fixture tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty in ("f64", "f32"):
        write_rows(ty, date)


if __name__ == "__main__":
    main()
