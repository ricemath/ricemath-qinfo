"""Generate Stinespring references independently of the Rust implementation."""
import argparse
import importlib
import importlib.util
import math
import pathlib
import platform
from itertools import product

import numpy as np

# Oracle dependencies are loaded at runtime in the dedicated oracle environment.
mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if spec is None or spec.loader is None:
    raise SystemExit("cannot load oracle formulas")
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)


def references(fn: str, d: int, n: int, a: np.ndarray) -> tuple[list[float], list[float]]:
    """Compute O by scalar definitions, S by dilation, X by numpy einsum."""
    args = a.view(np.float64).tolist()
    z = F.cpairs(args, len(a))
    if fn != "complementary_channel":
        order = [m*d*d+i*d+j for i in range(d) for m in range(n) for j in range(d)]
        if fn == "kraus_from_stinespring":
            order = [order.index(k) for k in range(n*d*d)]
        return [float(v) for k in order for v in (z[k].real, z[k].imag)], a[order].view(np.float64).tolist()
    ks = F.kraus_list(args[:2*n*d*d], d)
    rho = F.mat(args[2*n*d*d:], d)
    o = [F.trace(ks[m]*rho*F.adj(ks[ell])) for m in range(n) for ell in range(n)]
    v = mp.matrix([[ks[m][i, j] for j in range(d)] for i in range(d) for m in range(n)])
    joint = v*rho*v.H
    s = [sum(joint[i*n+m, i*n+ell] for i in range(d)) for m in range(n) for ell in range(n)]
    assert max(abs(x-y) for x, y in zip(o, s, strict=True)) < mp.mpf("1e-55")
    k = a[:n*d*d].reshape(n, d, d)
    x = np.einsum("mij,jk,lik->ml", k, a[n*d*d:].reshape(d, d), k.conj())
    return [float(v) for q in o for v in (q.real, q.imag)], x.ravel().view(np.float64).tolist()


def main() -> None:
    """Write both precisions with measured C9 bounds and identical f32 inputs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = np.random.default_rng(81723)
    damping = np.array([[[1, 0], [0, math.sqrt(0.7)]], [[0, math.sqrt(0.3)], [0, 0]]])
    paulis = np.array([[[1, 0], [0, 1]], [[0, 1], [1, 0]],
                       [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]])
    depol = paulis*np.sqrt(np.array([0.625, 0.125, 0.125, 0.125]))[:, None, None]
    sets = [damping, depol]+[(rng.normal(size=(n, d, d))+1j*rng.normal(size=(n, d, d)))/d
                            for d, n in ((2, 3), (3, 2), (4, 4))]
    rows = []
    for case, ops in enumerate(sets):
        n, d, _ = ops.shape
        k = ops.astype(np.complex64).astype(np.complex128)
        r = rng.normal(size=(d, d))+1j*rng.normal(size=(d, d))
        rho = (r@r.conj().T/np.trace(r@r.conj().T)).astype(np.complex64).astype(np.complex128)
        for fn in ("stinespring_from_kraus", "kraus_from_stinespring", "complementary_channel"):
            a = k.ravel() if fn != "kraus_from_stinespring" else k.transpose(1, 0, 2).ravel()
            if fn == "complementary_channel":
                a = np.concatenate((a, rho.ravel()))
            out = n*n if fn == "complementary_channel" else n*d*d
            rows.append((fn, str(case), [d, n, n*d*d, d*d, out, n*d*d], a, "-"))
    for fn, ints, a, error in (
        ("stinespring_from_kraus", [0, 1, 0, 0, 0, 0], [], "d"),
        ("stinespring_from_kraus", [2, 1, 1, 0, 4, 0], [1], "kraus"),
        ("stinespring_from_kraus", [2, 1, 4, 0, 3, 0], [1]*4, "out"),
        ("kraus_from_stinespring", [2, 33, 0, 0, 0, 0], [], "n"),
        ("kraus_from_stinespring", [2, 1, 1, 0, 4, 0], [1], "v"),
        ("complementary_channel", [2, 1, 4, 1, 1, 4], [1]*5, "rho"),
        ("complementary_channel", [2, 1, 4, 4, 0, 4], [1]*8, "out"),
        ("complementary_channel", [2, 1, 4, 4, 1, 3], [1]*8, "work"),
    ):
        rows.append((fn, "error", ints, np.asarray(a, dtype=complex), "InvalidInput:"+error))
    for suffix, dtype in (("", np.complex128), ("_f32", np.complex64)):
        lines = [(f"# generator gen_stinespring.py v1; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}; O/S 60 digits"),
                 ("# bound k eps scale; scale=max(1,max|O|,norm(args)); "
                  "k=ceil(8 max(1,mirror error/(eps scale))); "
                  "X bound=k eps scale+max|X-O|; complex pairs; inputs rounded to f32"),
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for fn, case, ints, a, error in rows:
            o, x, scale, bound = [], [], 1.0, 8
            if error == "-":
                d, n = ints[:2]
                o, x = references(fn, d, n, a)
                scale = max(1, *map(abs, o), float(np.linalg.norm(a)))
                eps = float(np.finfo("float32" if suffix else "float64").eps)
                y = o
                if fn == "complementary_channel":
                    # Mirror the prescribed ascending sums in the selected precision.
                    k = a[:n*d*d].astype(dtype).reshape(n, d, d)
                    rho = a[n*d*d:].astype(dtype).reshape(d, d)
                    work = np.zeros_like(k)
                    out = np.zeros((n, n), dtype=dtype)
                    for i, j, h in product(range(d), repeat=3):
                        work[:, i, j] += k[:, i, h]*rho[h, j]
                    for i, j in product(range(d), repeat=2):
                        out += work[:, i, j, None]*k[:, i, j].conj()[None, :]
                    y = out.astype(np.complex128).ravel().view(np.float64).tolist()
                err = max(abs(v-w) for v, w in zip(y, o, strict=True))
                bound = math.ceil(8*max(1, err/(eps*scale)))
            fields = [";".join(map(str, values)) or "-"
                      for values in (ints, a.view(np.float64).tolist(), o, x)]
            lines.append("\t".join([fn, "-", case, fields[0], fields[1], error,
                                    fields[2], str(scale), str(bound), fields[3]]))
        path = ROOT/"tests"/"data"/f"stinespring{suffix}.tsv"
        path.parent.mkdir(exist_ok=True)
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")
if __name__ == "__main__":
    with mp.workdps(60):
        main()
