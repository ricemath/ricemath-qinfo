"""Generate independent distance references and numpy-mirror bounds; pass --date YYYY-MM-DD."""
import argparse
import importlib.util
import math
import pathlib
import platform
from importlib import import_module

import numpy as np

# Oracle packages are loaded by the dedicated oracle interpreter at generation time.
mp = import_module("mpmath")
scipy = import_module("scipy")
eigvalsh = import_module("scipy.linalg").eigvalsh
ROOT = pathlib.Path(__file__).resolve().parents[2]
MODULES = {}
for name in ("mirror", "formulas"):
    spec = importlib.util.spec_from_file_location(
        f"distance_{name}", pathlib.Path(__file__).with_name(f"{name}.py"))
    if spec is None or spec.loader is None:
        message = f"Cannot load oracle module {name}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    MODULES[name] = module
mirror, formulas = MODULES["mirror"], MODULES["formulas"]
NAMES = ("hilbert_schmidt_distance", "jensen_shannon_divergence")
SEED = 20261201


def values(d: int, args: list[float], ty: type) -> tuple[list, list, list]:
    """Return route O, independent scipy route X, and a method mirror in ty."""
    t = mirror.Ty("f32" if ty == np.float32 else "f64")
    a, b = [mirror.cmat(t, args[n:n + 2*d*d], d) for n in (0, 2*d*d)]
    ma, mb = [mp.matrix([[mp.mpc(complex(z)) for z in row] for row in q]) for q in (a, b)]
    mean_entropy, a_entropy, b_entropy = [
        formulas.ent(mp.eighe(q, eigvals_only=True)) for q in ((ma+mb)/2, ma, mb)]
    o = [mp.sqrt(sum(abs(z)**2 for z in ma-mb)),
         max(mp.mpf(0), mean_entropy - (a_entropy+b_entropy)/2)]
    a64, b64 = a.astype(np.complex128), b.astype(np.complex128)

    def sx(q: np.ndarray) -> float:
        v = eigvalsh(q)
        return -sum(v[v > 0] * np.log2(v[v > 0]))

    x = [np.linalg.norm(a64-b64), max(0, sx((a64+b64)/2)-(sx(a64)+sx(b64))/2)]
    diff = a-b
    top = ty(np.max(np.abs(diff)))
    total = ty(0)
    if top > 0:
        for z in diff.flat:
            re, im = ty(z.real/top), ty(z.imag/top)
            total = ty(total + ty(re*re + im*im))
    hs = ty(top * np.sqrt(total))

    def sm(q: np.ndarray) -> np.floating:
        v, _ = mirror.psd_parts(t, q, "rho")
        s = ty(0)
        for w in v:
            if w > 0:
                s = ty(s - ty(w * ty(np.log2(w))))
        return s

    js = max(ty(0), ty(sm(a*ty(0.5)+b*ty(0.5)) - ty(ty(sm(a)+sm(b))*ty(0.5))))
    return o, x, [hs, js]


def main() -> None:
    """Write all value and argument-error rows for both precisions."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(SEED)
    cases = []
    for d in (1, 2, 3, 4, 8):
        a = rng.normal(size=(d, d)) + 1j*rng.normal(size=(d, d))
        a = a @ a.conj().T
        a /= np.trace(a).real
        b = rng.normal(size=(d, d)) + 1j*rng.normal(size=(d, d))
        b = b @ b.conj().T
        b /= np.trace(b).real
        pure = np.diag([1] + [0]*(d-1))
        pairs = [("equal", a, a), ("random", a, b), ("pure_mixed", pure, np.eye(d)/d)]
        if d > 1:
            pairs += [("orthogonal", pure, np.diag([0, 1] + [0]*(d-2)))]
        cases += [(kind, d, mirror.flat(r)+mirror.flat(s), "-", d*d, 2*d*d)
                  for kind, r, s in pairs]
    base = mirror.flat(np.diag([1, 0]))*2
    for suffix, ty in (("", np.float64), ("_f32", np.float32)):
        name = f"hs_jensen_shannon{suffix}.tsv"
        header = ("# tools/oracle/gen_hs_jensen_shannon.py; version 1;"
                  f" python {platform.python_version()};"
                  f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
                  f" date {date}; precision 60 digits; seed {SEED}; f32 inputs;"
                  " bound |y-o| <= k*eps*scale; scale=max(1,|o|,norm(args));"
                  " k: power of two >= 8*numpy mirror error/(eps*scale), minimum 32;"
                  " X within 1e-6*scale")
        lines = [header, "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        errors = [("dim", 0, [], "d", 0, 0), ("large_dim", 65, [], "d", 0, 0),
                  ("rho_short", 2, base[2:], "rho", 3, 8),
                  ("sigma_short", 2, base[:-2], "sigma", 4, 8),
                  ("nonhermitian", 2, [*base[:2], 1.0, *base[3:]], "rho", 4, 8),
                  ("nonfinite", 2, [*base[:8], math.nan, *base[9:]], "sigma", 4, 8)]
        for kind, d, raw, error, nr, nw in cases + errors:
            args = [float(np.float32(v)) for v in raw]
            calculated = values(d, args, ty) if error == "-" else None
            for i, fn in enumerate(NAMES):
                head = [fn, "-", kind, f"{d};{nr};{nw}", ";".join(map(repr, args)) or "-",
                        "-" if error == "-" else f"InvalidInput:{error}"]
                tail = ["-"]*4
                if calculated:
                    o, x, y = (v[i] for v in calculated)
                    scale = max(1, abs(float(o)), math.hypot(*args))
                    assert abs(float(o)-x) <= 1e-6*scale
                    measured = 8*float(abs(mp.mpf(float(y))-o)/(float(np.finfo(ty).eps)*scale))
                    k = max(32, 2**math.ceil(math.log2(max(1, measured))))
                    tail = [repr(float(o)), repr(scale), str(k), repr(float(x))]
                lines.append("\t".join(head+tail))
        (ROOT / "tests" / "data" / name).write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
