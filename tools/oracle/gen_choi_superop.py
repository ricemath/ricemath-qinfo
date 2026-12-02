"""Generate Choi conversion and defect references without calling Rust."""
import argparse
import importlib
import importlib.util
import math
import pathlib
import platform
from importlib import metadata
from itertools import product

import numpy as np

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if spec is None or spec.loader is None:
    msg = "cannot load oracle formulas"
    raise SystemExit(msg)
formulas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(formulas)
FUNCTIONS = ("superoperator_from_choi", "choi_from_superoperator",
             "trace_preserving_defect", "unital_defect")
if __name__ == "__main__":
    mp.mp.dps = 60
    channels = []
    rng = np.random.default_rng(20261201)
    for d in (1, 2, 3, 4):
        channels.append(("identity", d, np.eye(d)[None].astype(complex)))
        a = rng.normal(size=(3 * d, d)) + 1j * rng.normal(size=(3 * d, d))
        q, _ = np.linalg.qr(a)
        channels.extend((("random-tp", d, q.reshape(3, d, d)),
                         ("random-not-tp", d, a.reshape(3, d, d) / d)))
    for p in (0.0, 0.25, 1.0):
        a = np.array([[[1, 0], [0, math.sqrt(1 - p)]],
                      [[0, math.sqrt(p)], [0, 0]]], dtype=complex)
        channels.extend((("amplitude", 2, a),
                         ("gad", 2, np.concatenate((math.sqrt(0.25) * a,
                                                   math.sqrt(0.75) * a[:, ::-1, ::-1]))),
                         ("bit-flip", 2, np.array([math.sqrt(1 - p) * np.eye(2),
                                                  math.sqrt(p) * np.array([[0, 1], [1, 0]])]))))
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        lines = [(f"# gen_choi_superop.py version 1; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; "
                 f"scipy {metadata.version('scipy')}; "
                 f"date {date}; precision {mp.mp.dps} digits; f32 inputs; |y-o| <= k*eps*scale; "
                 "scale=max(1,max|o|,norm(args)); k=power of two >= 8*mirror error, min 32; "
                 "X bound=k*eps*scale+|x-o|; O/X checked within 1e-6*scale"),
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for name, d, kraus in channels:
            choi = np.einsum("mki,mlj->ikjl", kraus, kraus.conj()).reshape(d*d, d*d)
            reshaped = np.einsum("kilj->jilk", choi.reshape((d,) * 4)).reshape(d*d, d*d)
            assert np.allclose(sum(np.kron(k.conj(), k) for k in kraus), reshaped,
                               atol=1e-14, rtol=1e-14)
            choi = choi.astype(np.complex64).astype(complex)
            for fn in FUNCTIONS:
                a = (np.einsum("kilj->jilk", choi.reshape((d,) * 4)).reshape(d*d, d*d)
                     if fn == FUNCTIONS[1] else choi)
                b = d * d
                oracle = formulas.cpairs(a.ravel().view(float).tolist(), b * b)
                if fn in FUNCTIONS[:2]:
                    out = [mp.mpc(0)] * (b * b)
                    for j, i, ell, k in product(range(d), repeat=4):
                        s, c = (j * d + i) * b + ell * d + k, (k * d + i) * b + ell * d + j
                        dst, src = (s, c) if fn == FUNCTIONS[0] else (c, s)
                        out[dst] = oracle[src]
                    x = np.einsum("kilj->jilk", a.reshape((d,) * 4)).reshape(b, b)
                    pairs = x.ravel().view(float).tolist()
                    o, x, mirror = [v for z in out for v in (z.real, z.imag)], pairs, pairs
                else:
                    vals, mirrored = [], []
                    ct = np.complex64 if ty == "f32" else np.complex128
                    for i in range(d):
                        for j in range(d):
                            positions = [((i * d + k) * b + j * d + k if fn == FUNCTIONS[2]
                                          else (k * d + i) * b + k * d + j) for k in range(d)]
                            vals.append(abs(sum(oracle[n] for n in positions) - int(i == j)))
                            total = ct(0)
                            for n in positions:
                                total = ct(total + ct(a.flat[n]))
                            total = ct(total - ct(int(i == j)))
                            mirrored.append(float(np.hypot(total.real, total.imag)))
                    o, x, mirror = [max(vals)], [], [max(mirrored)]
                if fn in FUNCTIONS[2:]:
                    gram = (np.einsum("mki,mkj->ij", kraus.conj(), kraus)
                            if fn == FUNCTIONS[2]
                            else np.einsum("mik,mjk->ij", kraus, kraus.conj()))
                    x = [float(np.max(np.abs(gram - np.eye(d))))]
                scale = max(1.0, float(np.linalg.norm(a)), *(float(abs(v)) for v in o))
                if max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) > 1e-6 * scale:
                    raise ValueError(name)
                eps = float(np.finfo(ty.replace("f", "float")).eps)
                error = max(abs(mp.mpf(v) - w) for v, w in zip(mirror, o, strict=True))
                k = max(32, 2 ** math.ceil(math.log2(max(1.0, float(8 * error / (eps * scale))))))
                args = ";".join(map(repr, a.ravel().view(float).tolist()))
                fields = [fn, "-", name, f"{d};{d**4+1}", args, "-",
                          ";".join(str(float(v)) for v in o), repr(scale), str(k),
                          ";".join(map(repr, x))]
                lines.append("\t".join(fields))
        for fn in FUNCTIONS:
            for d, args, err in ((0, [], "d"), (9, [], "d"), (2**64-1, [], "d"),
                                 (2, [], "input"), (1, [1, 0, 2, 0], "input"),
                                 (1, [math.nan, 0], "input"), (1, [0, math.inf], "input"),
                                 (1, [1, 0], "out")):
                if err == "out" and fn in FUNCTIONS[2:]:
                    continue
                argname = "superop" if fn == FUNCTIONS[1] else "choi"
                lines.append("\t".join([fn, "-", "error", f"{d};0",
                                        ";".join(map(repr, args)) or "-",
                                        f"InvalidInput:{argname if err == 'input' else err}",
                                        *["-"]*4]))
        (ROOT / f"tests/data/choi_superop{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")
