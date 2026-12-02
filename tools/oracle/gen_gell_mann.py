"""Generate Gell-Mann data using matrix definitions in mpmath and numpy, without crate code."""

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


def basis(d: int, *, oracle: bool) -> list:
    """Build the ordered generators and verify their trace inner products."""
    zero = (lambda: mp.zeros(d)) if oracle else (lambda: np.zeros((d, d), complex))
    mats = []
    for phase in (1, -1j):
        for j in range(d):
            for k in range(j + 1, d):
                a = zero()
                a[j, k], a[k, j] = phase, np.conj(phase)
                mats.append(a)
    for ell in range(1, d):
        a = zero()
        c = mp.sqrt(mp.mpf(2) / (ell * (ell + 1))) if oracle else np.sqrt(2 / (ell * (ell + 1)))
        for j in range(ell):
            a[j, j] = c
        a[ell, ell] = -ell * c
        mats.append(a)
    for i, a in enumerate(mats):
        for j, b in enumerate(mats):
            tr = sum((a * b)[k, k] for k in range(d)) if oracle else np.trace(a @ b)
            assert abs(tr - (2 if i == j else 0)) < (mp.mpf("1e-55") if oracle else 1e-14)
    return mats


def mirror(d: int, args: list, ty: str, *, inverse: bool) -> list:
    """Follow scalar operations in mirror.py's float type to measure each row's k."""
    t = M.Ty(ty)
    pairs = [(j, k) for j in range(d) for k in range(j + 1, d)]
    if not inverse:
        a = M.lower(t, M.cmat(t, args, d))
        out = [t.real(2) * a[j, k].real for j, k in pairs]
        out += [-t.real(2) * a[j, k].imag for j, k in pairs]
        total = t.real(0)
        for ell in range(1, d):
            total = total + a[ell - 1, ell - 1].real
            c = np.sqrt(t.real(2) / t.real(ell * (ell + 1)))
            out.append(c * (total - t.real(ell) * a[ell, ell].real))
        return list(map(float, out))
    r = np.asarray(args, dtype=t.rt)
    a = np.eye(d, dtype=t.ct) * (t.real(1) / t.real(d))
    n = len(pairs)
    for i, (j, k) in enumerate(pairs):
        a[j, k] = complex(r[i] * t.real(0.5), -(r[n + i] * t.real(0.5)))
        a[k, j] = a[j, k].conj()
    for ell in range(1, d):
        c = (r[2 * n + ell - 1] * t.real(0.5)) * np.sqrt(t.real(2) / t.real(ell * (ell + 1)))
        for j in range(ell):
            a[j, j] = a[j, j].real + c
        a[ell, ell] = a[ell, ell].real - t.real(ell) * c
    return M.flat(a)


def rows() -> list:
    """Include basis states, mixed and seeded random states, arbitrary vectors, and errors."""
    rng = np.random.default_rng(20261201)
    rows = []
    for d in (2, 3, 4, 8):
        g = rng.normal(size=(d, d)) + 1j * rng.normal(size=(d, d))
        a = g @ g.conj().T
        states = [np.diag(np.eye(d)[j]) for j in range(d)] + [np.eye(d) / d, a / np.trace(a)]
        for i, a in enumerate(states):
            args = M.flat(M.lower(M.Ty("f32"), a.astype(np.complex64)))
            rows.append((False, f"state-{i}", d, args, d * d - 1, "-"))
        r = rng.uniform(-0.1, 0.1, d * d - 1).astype(np.float32).tolist()
        rows.append((True, "small-r", d, r, d * d, "-"))
    for inverse in (False, True):
        good = [0.0] * (3 if inverse else 8)
        errors = [("d-one", 1, [], 0, "d"), ("d-large", 65, [], 0, "d"),
                  ("short", 2, [], 0, "r" if inverse else "rho"),
                  ("nan", 2, [float("nan"), *good[1:]], 0, "r" if inverse else "rho"),
                  ("inf", 2, [float("inf"), *good[1:]], 0, "r" if inverse else "rho"),
                  ("out", 2, good, 3 if inverse else 2, "out")]
        rows += [(inverse, name, d, a, room, f"InvalidInput:{err}") 
                 for name, d, a, room, err in errors]
    rows += [(False, "asymmetric", 2, [0, 0, 1, 0, 0, 0, 0, 0], 3, "InvalidInput:rho"),
             (False, "imag-diagonal", 2, [0, 1, 0, 0, 0, 0, 0, 0], 3, "InvalidInput:rho"),
             (True, "long-r", 2, [0.0] * 4, 4, "InvalidInput:r")]
    return rows


def main() -> None:
    """Write both precision files, deriving bounds exclusively from the float mirror."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    bases = {d: (basis(d, oracle=True), basis(d, oracle=False)) for d in (2, 3, 4, 8)}
    for ty in ("f64", "f32"):
        lines = [f"# generator gen_gell_mann.py version 1.0; date {date}; precision 60 digits",
                 (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 "# O=mpmath matrix traces/sum; X=numpy trace(rho @ L)/matrix sum; ints=d;out_len.",
                 "# Inputs f32; complex re;im pairs, row-major. Errors name InvalidInput.",
                 "# scale=max(1,max(abs(o)),norm(args)); abs(y-o)<=k*eps*scale;",
                 "# abs(y-x)<=k*eps*scale+abs(x-o).",
                 "# k=next power of two >= max(32,8*mirror_error/(eps*scale)); eps=2^-52 or 2^-23.",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for inverse, name, d, args, room, error in rows():
            fields = ["-", "1", "32", "-"]
            if error == "-":
                ob, xb = bases[d]
                if inverse:
                    terms = (mp.mpf(v) * a / 2 for v, a in zip(args, ob, strict=True))
                    o = mp.eye(d) / d + sum(terms, mp.zeros(d))
                    x = np.eye(d) / d + sum((v * a / 2 for v, a in zip(args, xb, strict=True)))
                    o, x = [float(v) for z in o for v in (mp.re(z), mp.im(z))], M.flat(x)
                else:
                    a = M.cmat(M.Ty("f64"), args, d)
                    ma = mp.matrix([[mp.mpc(complex(v)) for v in row] for row in a])
                    o = [float(mp.re(sum((ma * b)[j, j] for j in range(d)))) for b in ob]
                    x = [float(np.trace(a @ b).real) for b in xb]
                scale = max(1, *map(abs, o), math.hypot(*args))
                assert max(abs(v - w) for v, w in zip(o, x, strict=True)) < 1e-6 * scale
                m = mirror(d, args, ty, inverse=inverse)
                k = 32
                error_units = max(abs(v - w) for v, w in zip(m, o, strict=True))
                while k < 8 * error_units / (float(M.Ty(ty).eps) * scale):
                    k *= 2
                fields = [";".join(map(repr, o)), repr(scale), str(k), ";".join(map(repr, x))]
            fn = "density_from_gell_mann" if inverse else "gell_mann_vector"
            arg_text = ";".join(map(repr, args)) or "-"
            lines.append("\t".join([fn, "-", name, f"{d};{room}", arg_text, error, *fields]))
        path = ROOT / "tests/data" / f"gell_mann{'_f32' if ty == 'f32' else ''}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
