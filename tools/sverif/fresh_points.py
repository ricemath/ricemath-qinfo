"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Route O comes from tools/oracle/formulas.py (read, not changed). Route X is formulas.XROUTES
(numpy and scipy in float64); a row whose function has no X route, or whose X route gives no
value or a value of another length, has '-' in the x column. scipy may be absent: then route X
is skipped and a stub module lets the oracle import; every x column is '-'.
Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]
"""

import argparse
import importlib
import importlib.util
import struct
import sys
import types
from collections.abc import Iterator
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from random import Random

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT))

SCIPY_MISSING = importlib.util.find_spec("scipy") is None
if SCIPY_MISSING:
    stub = types.ModuleType("scipy")
    stub.__dict__["linalg"] = types.ModuleType("scipy.linalg")
    sys.modules["scipy"] = stub
    sys.modules["scipy.linalg"] = stub.__dict__["linalg"]

# Load optional oracle dependencies after configuring the isolated import path.
mp = importlib.import_module("mpmath")
formulas = importlib.import_module("formulas")
random = importlib.import_module("random")

mp.mp.dps = 60


def f32(x: float) -> float:
    """Round to binary32 (every input of the crate fixtures is an f32 value)."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fmt(x: float) -> str:
    """Format a binary input without losing digits."""
    return repr(x)


def rand_state(rng: "Random", d: int, rank: int | None = None) -> list[float]:
    """Generate a Hermitian trace-one matrix as re;im pairs (row-major), entries f32 values."""
    rank = rank or d
    g = [[complex(rng.gauss(0, 1), rng.gauss(0, 1)) for _ in range(rank)] for _ in range(d)]
    m = [
        [sum(g[i][k] * g[j][k].conjugate() for k in range(rank)) for j in range(d)]
        for i in range(d)
    ]
    t = sum(m[i][i].real for i in range(d))
    out = []
    for i in range(d):
        for j in range(d):
            if i == j:
                z = complex(f32(m[i][i].real / t), 0.0)
            elif j < i:
                z = complex(f32(m[i][j].real / t), f32(m[i][j].imag / t))
            else:
                z = complex(f32(m[j][i].real / t), -f32(m[j][i].imag / t))
            out += [z.real, z.imag]
    return out


def rand_mat(rng: "Random", d: int, scale: float = 1.0) -> list[float]:
    """Generate a general d x d complex matrix as re;im pairs with f32 entries."""
    return [f32(rng.gauss(0, 1) * scale) for _ in range(2 * d * d)]


def werner(p: float) -> list[float]:
    """Two-qubit Werner-like state p |Phi+><Phi+| + (1-p) I/4 with f32 entries."""
    q = (1 - p) / 4
    m = [[0.0] * 4 for _ in range(4)]
    for i in range(4):
        m[i][i] = q
    m[0][0] += p / 2
    m[3][3] += p / 2
    m[0][3] = m[3][0] = p / 2
    return [f32(v) for row in m for v in (row[0], 0.0, row[1], 0.0, row[2], 0.0, row[3], 0.0)]


def points(rng: "Random") -> Iterator[tuple[str, str, list[int], list[float]]]:
    """Yield (function, variant, ints, args) rows: main range, range ends, regime changes."""
    for d in (1, 2, 3, 5, 7, 8):
        yield "hermitian_eigenvalues", "-", [d], rand_state(rng, d)
    for d in (1, 2, 3, 6):
        yield "purity", "-", [d], rand_state(rng, d)
        yield "von_neumann_entropy", "-", [d], rand_state(rng, d)
    for d in (2, 4):
        rho = rand_state(rng, d)
        # alpha on each side of the regime change at 1 (0.3, 0.5, 2, 7 and 1 -/+ 1e-3)
        for alpha in (0.3, 0.5, 0.999, 1.001, 2.0, 7.0):
            yield "renyi_entropy", "-", [d], [f32(alpha), *rho]
    for n in (1, 2, 5, 9):
        p = [rng.random() + 0.01 for _ in range(n)]
        s = sum(p)
        yield "shannon_entropy", "-", [], [f32(v / s) for v in p]
    for d in (2, 3, 4):
        yield "fidelity", "-", [d], rand_state(rng, d) + rand_state(rng, d)
        yield "trace_distance", "-", [d], rand_state(rng, d) + rand_state(rng, d)
        yield "bures_distance", "-", [d], rand_state(rng, d) + rand_state(rng, d)
        yield "relative_entropy", "-", [d], rand_state(rng, d) + rand_state(rng, d)
    for p in (0.13, 0.31, 0.34, 0.37, 0.77, 0.93):  # 1/3 is the PPT regime change of Werner
        yield "negativity", "-", [2, 2], werner(p)
        yield "log_negativity", "-", [2, 2], werner(p)
    for _ in range(3):
        yield "concurrence", "-", [], rand_state(rng, 4)
        yield "entanglement_of_formation", "-", [], rand_state(rng, 4)
    for p in (0.07, 0.5, 0.97):
        yield "depolarize", "-", [3], [f32(p), *rand_state(rng, 3)]
    yield from extra_points(rng)


def extra_points(rng: "Random") -> Iterator[tuple[str, str, list[int], list[float]]]:
    """Append the skipped D2 rows while preserving earlier random draws."""
    for d in (1, 2, 3, 5):
        yield "hermitian_eigen", "-", [d], rand_state(rng, d)
        yield "psd_sqrt", "-", [d], rand_state(rng, d)
    for da, db in ((1, 3), (2, 2), (3, 2)):
        yield "kron", "-", [da, db], rand_mat(rng, da) + rand_mat(rng, db)
    for da, db in ((2, 2), (2, 3), (3, 2)):
        rho = rand_state(rng, da * db)
        yield "partial_trace", "A", [da, db], rho
        yield "partial_trace", "B", [da, db], rho
    for kind in (
        "BitFlip", "PhaseFlip", "BitPhaseFlip", "Depolarizing", "AmplitudeDamping", "PhaseDamping"
    ):
        for p in (0.11, 0.5, 0.89):
            yield "qubit_channel_kraus", kind, [], [f32(p)]
    for d in (2, 3):
        kr = rand_mat(rng, d, 0.5) + rand_mat(rng, d, 0.5)
        yield "apply_kraus", "-", [d], kr + rand_state(rng, d)
        yield "choi_from_kraus", "-", [d], kr
        yield "superoperator_from_kraus", "-", [d], kr
    yield "ptm_from_kraus", "-", [1], rand_mat(rng, 2, 0.5) + rand_mat(rng, 2, 0.5)
    yield "ptm_from_kraus", "-", [2], rand_mat(rng, 4, 0.5) + rand_mat(rng, 4, 0.5)
    for d in (1, 2, 4):
        yield "haar_state", "-", [d], [f32(rng.gauss(0, 1)) for _ in range(2 * d)]
        yield "haar_unitary", "-", [d], [f32(rng.gauss(0, 1)) for _ in range(2 * d * d)]


def route_x(fn: str, var: str, ints: list[int], args: list[float], n: int) -> str:
    """Return the route X field of a row: the float64 values, or '-' when there are none."""
    x_fn = None if SCIPY_MISSING else formulas.XROUTES.get(fn)
    if x_fn is None:
        return "-"
    try:
        x = x_fn(var, ints, args)
    except formulas.NoValueError:
        return "-"
    if x is None or len(x) != n:
        return "-"
    return ";".join(f"{float(v):.17g}" for v in x)


def main() -> None:
    """Write reproducible fresh oracle points without invoking the crate."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", type=Path, default=ROOT / "tests/sverif/generated/fresh_points.tsv")
    ns = ap.parse_args()
    upstream = "none"
    if ns.upstream_src:
        upstream = "unavailable"  # route X needs the pinned upstream; none was run here
    rng = random.Random(20261206)
    fixture_rows = set()
    for name in ("values.tsv", "values_f32.tsv"):
        with (ROOT / "tests/fixtures" / name).open(encoding="utf-8") as fh:
            for line in fh:
                if not line.startswith("#"):
                    f = line.rstrip("\n").split("\t")
                    fixture_rows.add((f[0], f[3], f[4]))
    rows = []
    for fn, var, ints, args in points(rng):
        key = (fn, ";".join(map(str, ints)) or "-", ";".join(fmt(a) for a in args) or "-")
        if key in fixture_rows:
            continue
        vals = formulas.ROUTES[fn][0](var, ints, args)
        o = ";".join(f"{float(v):.17g}" for v in vals)
        x = route_x(fn, var, ints, args, len(vals))
        rows.append("\t".join([fn, var, key[1], key[2], o, x]))
    ns.out.parent.mkdir(parents=True, exist_ok=True)
    with ns.out.open("w", encoding="utf-8") as fh:
        fh.write(
            f"# generator: tools/sverif/fresh_points.py 2026-12-06 "
            f"mpmath {mp.__version__} upstream {upstream}\n"
        )
        if SCIPY_MISSING:
            x_note = "SKIPPED: scipy not installed"
        else:
            scipy = importlib.import_module("scipy")
            numpy = importlib.import_module("numpy")
            x_rows = sum(1 for r in rows if not r.endswith("\t-"))
            x_note = f"scipy {scipy.__version__} numpy {numpy.__version__}, {x_rows} rows"
        fh.write(f"# route X (scipy): {x_note}\n")
        fh.write("function\tvariant\tints\targs\to\tx\n")
        fh.write("\n".join(rows) + "\n")
    print("rows:", len(rows))


if __name__ == "__main__":
    main()
