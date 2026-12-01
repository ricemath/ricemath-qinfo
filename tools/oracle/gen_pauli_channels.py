"""Reference data of pauli_channel_kraus and generalized_amplitude_damping_kraus.

Run from the repository root with a Python that has mpmath and numpy:

    nice -n 10 <python> -I tools/oracle/gen_pauli_channels.py --date YYYY-MM-DD

Writes tests/data/pauli_channels.tsv (f64) and tests/data/pauli_channels_f32.tsv. Route O is
mpmath at 60 digits, route S checks completeness and the closed-form action of each channel,
route X is numpy in float64, and the bound factor k comes from a numpy mirror of the stated
method in the type of the file (PLAN.md C9). Stops (exit 1) when route S fails.
"""

import argparse
import itertools
import math
import pathlib
import platform
from collections.abc import Callable
from typing import Any

import mpmath as mp
import numpy as np

DATA = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
VERSION = "1.0"
DIGITS = 60
K_FACTOR = 8
K_FLOOR = 32
S_TOL = 1e-35
X_TOL = 1e-6
PAULI = "pauli_channel_kraus"
GAD = "generalized_amplitude_damping_kraus"
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]


def kraus(function: str, args: list[float], kind: Callable[[Any], Any],
          sqrt: Callable[[Any], Any]) -> list[Any]:
    """Return the four operators in the number type kind, flat as re, im (row-major)."""
    one, o = kind(1), kind(0)
    if function == PAULI:
        px, py, pz = (kind(v) for v in args)
        a, b, c, d = sqrt(((one - px) - py) - pz), sqrt(px), sqrt(py), sqrt(pz)
        table = [{0: (a, o), 3: (a, o)}, {1: (b, o), 2: (b, o)},
                 {1: (o, -c), 2: (o, c)}, {0: (d, o), 3: (-d, o)}]
    else:
        g, p = (kind(v) for v in args)
        u, v, s, t = sqrt(p), sqrt(one - p), sqrt(one - g), sqrt(g)
        table = [{0: (u, o), 3: (u * s, o)}, {1: (u * t, o)},
                 {0: (v * s, o), 3: (v, o)}, {2: (v * t, o)}]
    return [part for op in table for n in range(4) for part in op.get(n, (o, o))]


def route_s(function: str, args: list[float], values: list[Any]) -> float:
    """Return the largest error of completeness and of the closed-form action."""
    zs = [mp.mpc(values[i], values[i + 1]) for i in range(0, len(values), 2)]
    ks = [mp.matrix([zs[m:m + 2], zs[m + 2:m + 4]]) for m in range(0, 16, 4)]
    total = mp.matrix(2, 2)
    for k in ks:
        total += k.transpose_conj() * k
    errors = [total - mp.eye(2)]
    paulis = [mp.matrix(m) for m in ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])]
    # The four matrix units span all inputs, so this checks the whole channel.
    for i, j in itertools.product(range(2), repeat=2):
        rho = mp.matrix(2, 2)
        rho[i, j] = 1
        got = mp.matrix(2, 2)
        for k in ks:
            got += k * rho * k.transpose_conj()
        if function == PAULI:
            probs = [mp.mpf(v) for v in args]
            want = rho * (1 - sum(probs))
            for prob, m in zip(probs, paulis, strict=True):
                want += m * rho * m * prob
        else:
            g, p = (mp.mpf(v) for v in args)
            s = mp.sqrt(1 - g)
            want = mp.matrix(
                [[(1 - g * (1 - p)) * rho[0, 0] + g * p * rho[1, 1], s * rho[0, 1]],
                 [s * rho[1, 0], (1 - g * p) * rho[1, 1] + g * (1 - p) * rho[0, 0]]])
        errors.append(got - want)
    return float(max(abs(e[i, j]) for e in errors for i in range(2) for j in range(2)))


def run(function: str, args: list[float]) -> dict[str, Any]:
    """Run the routes O, S, X and both mirrors of one value row."""
    exact = kraus(function, args, mp.mpf, mp.sqrt)
    s_error = route_s(function, args, exact)
    if s_error > S_TOL:
        msg = f"{function} {args}: routes O and S differ by {s_error}"
        raise SystemExit(msg)
    o = [float(v) for v in exact]
    scale = max(1.0, *(abs(v) for v in o))
    x = [float(v) for v in kraus(function, args, np.float64, np.sqrt)]
    if max(abs(a - b) for a, b in zip(x, o, strict=True)) > X_TOL * scale:
        msg = f"{function} {args}: route X is far from route O"
        raise SystemExit(msg)
    mirror = {}
    for ty, kind in (("f64", np.float64), ("f32", np.float32)):
        got = kraus(function, args, kind, np.sqrt)
        worst = max(abs(mp.mpf(float(a)) - b) for a, b in zip(got, exact, strict=True))
        mirror[ty] = float(worst / (mp.mpf(float(np.finfo(kind).eps)) * scale))
    return {"o": o, "x": x, "scale": scale, "mirror": mirror, "s": s_error}


def cases() -> list[tuple[str, str, list[float], str]]:
    """Return (function, case, args, error) rows; every argument is an f32 value."""
    triples = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (0.25, 0.25, 0.5), (0.5, 0.25, 0.25),
               (0.1, 0.2, 0.3), (1e-6, 2e-6, 3e-6), (0.3, 0, 0), (0, 0, 0.7), (0.25, 0.25, 0.25)]
    grid = (0, 0.25, 0.5, 1)
    rows: list[tuple[str, str, tuple[float, ...], str]] = []
    rows += [(PAULI, "exact", t, "-") for t in triples]
    rows += [(GAD, "exact", pair, "-") for pair in itertools.product(grid, repeat=2)]
    errors = [
        (PAULI, (-0.125, 0, 0), "px"), (PAULI, (math.nan, 0, 0), "px"),
        (PAULI, (0, 1.5, 0), "py"), (PAULI, (0, 0, -0.125), "pz"),
        (PAULI, (0.5, 0.5, 0.125), "pz"), (GAD, (1.5, 0.5), "gamma"),
        (GAD, (math.nan, 0.5), "gamma"), (GAD, (0.5, -0.125), "p"),
        (GAD, (0.5, math.inf), "p"),
    ]
    for function, args, name in errors:
        rows.append((function, "error", args, f"InvalidInput:{name}"))
    return [(f, c, [float(np.float32(v)) for v in a], e) for f, c, a, e in rows]


def main() -> int:
    """Build the rows and write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(DIGITS):
        rows = [(f, c, a, e, run(f, a) if e == "-" else None) for f, c, a, e in cases()]
    DATA.mkdir(parents=True, exist_ok=True)
    s_worst = max(r["s"] for *_, r in rows if r is not None)
    for ty, name, bits in (("f64", "pauli_channels.tsv", 52),
                           ("f32", "pauli_channels_f32.tsv", 23)):
        worst: dict[tuple[str, str], float] = {}
        for f, c, _, _, r in rows:
            if r is not None:
                worst[f, c] = max(worst.get((f, c), 0.0), r["mirror"][ty])
        lines = [
            (f"# generator: tools/oracle/gen_pauli_channels.py {VERSION}; python"
             f" {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
             f" date {date}"),
            f"# file: {ty} values; {len(rows)} rows; eps = 2^-{bits}",
            (f"# inputs: f32 values; route O: mpmath at {DIGITS} digits; route S: completeness and"
             " closed-form action; x: numpy float64"),
            ("# route O check: max |y_i - o_i| <= k * eps * scale; scale: max(1, max |o_i|);"
             " route X: max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"),
            (f"# k: the smallest power of two >= {K_FACTOR} * (largest error of the numpy {ty}"
             f" mirror of the stated method) per function and case, at least {K_FLOOR}"),
            f"# largest difference of routes O and S: {s_worst:.3g}",
            "# largest mirror error (units of eps * scale): "
            + ", ".join(f"{f} {e:.2f}" for (f, _), e in sorted(worst.items())),
            "\t".join(COLUMNS),
        ]
        for f, c, args, error, r in rows:
            tail = ["-", "-", "-", "-"]
            if r is not None:
                # k: the smallest power of two that is at least the bound, never below K_FLOOR.
                k = max(K_FLOOR, 1 << math.ceil(math.log2(max(1.0, K_FACTOR * worst[f, c]))))
                tail = [";".join(map(repr, r["o"])), repr(r["scale"]), str(k),
                        ";".join(map(repr, r["x"]))]
            joined = ";".join(map(repr, args))
            lines.append("\t".join([f, "-", c, "-", joined, error, *tail]))
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows per file")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
