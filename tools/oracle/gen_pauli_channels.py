"""Reference data of pauli_channel_kraus and generalized_amplitude_damping_kraus.

Run from the repository root: nice -n 10 <python with mpmath, numpy> -I
tools/oracle/gen_pauli_channels.py --date YYYY-MM-DD. Writes tests/data/pauli_channels{,_f32}.tsv:
route O mpmath at 60 digits, route S completeness and closed-form action (stops when it fails),
x numpy float64, k from a numpy mirror in the type of the file (PLAN.md C9).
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

DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
# Function names by the number of arguments.
NAMES = {3: "pauli_channel_kraus", 2: "generalized_amplitude_damping_kraus"}


def kraus(args: list[float], kind: Callable[[Any], Any],
          sqrt: Callable[[Any], Any]) -> list[Any]:
    """Return the four operators in the number type kind, flat as re, im (row-major)."""
    a, one, o = [kind(v) for v in args], kind(1), kind(0)
    if len(a) == len("xyz"):
        w, x, y, z = sqrt(((one - a[0]) - a[1]) - a[2]), *map(sqrt, a)
        ops = [{0: (w, o), 3: (w, o)}, {1: (x, o), 2: (x, o)},
               {1: (o, -y), 2: (o, y)}, {0: (z, o), 3: (-z, o)}]
    else:
        u, v, s, t = sqrt(a[1]), sqrt(one - a[1]), sqrt(one - a[0]), sqrt(a[0])
        ops = [{0: (u, o), 3: (u * s, o)}, {1: (u * t, o)},
               {0: (v * s, o), 3: (v, o)}, {2: (v * t, o)}]
    return [part for op in ops for n in range(4) for part in op.get(n, (o, o))]


def action(args: list[float], rho: mp.matrix) -> mp.matrix:
    """Return the closed form of the channel on rho."""
    a = [mp.mpf(v) for v in args]
    if len(a) == len("xyz"):
        paulis = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
        out = rho * (1 - sum(a))
        for prob, m in zip(a, map(mp.matrix, paulis), strict=True):
            out += m * rho * m * prob
        return out
    g, p, s = a[0], a[1], mp.sqrt(1 - a[0])
    return mp.matrix([[(1 - g * (1 - p)) * rho[0, 0] + g * p * rho[1, 1], s * rho[0, 1]],
                      [s * rho[1, 0], (1 - g * p) * rho[1, 1] + g * (1 - p) * rho[0, 0]]])


def route_s(args: list[float], values: list[Any]) -> float:
    """Return the largest error of completeness and of the action on the four matrix units."""
    zs = [mp.mpc(*values[i:i + 2]) for i in range(0, len(values), 2)]
    ks = [mp.matrix([zs[m:m + 2], zs[m + 2:m + 4]]) for m in range(0, 16, 4)]
    errors = [sum((k.transpose_conj() * k for k in ks), mp.matrix(2, 2)) - mp.eye(2)]
    for i in range(4):
        rho = mp.matrix([[int(i == 0), int(i == 1)], [int(i // 2 and not i % 2), int(i // 3)]])
        got = sum((k * rho * k.transpose_conj() for k in ks), mp.matrix(2, 2))
        errors.append(got - action(args, rho))
    return float(max(abs(v) for e in errors for v in e))


def row(args: list[float], error: str, ty: type) -> str:
    """Return one data line; ty is the type of the numpy mirror."""
    head = [NAMES[len(args)], "-", "error" if error != "-" else "exact", "-",
            ";".join(map(repr, args)), error]
    if error != "-":
        return "\t".join(head + ["-"] * 4)
    exact = kraus(args, mp.mpf, mp.sqrt)
    s_error = route_s(args, exact)
    o = [float(v) for v in exact]
    x = [float(v) for v in kraus(args, np.float64, np.sqrt)]
    scale = max(1.0, *map(abs, o))
    if s_error > mp.mpf("1e-35") or not np.allclose(x, o, rtol=0, atol=1e-6):
        msg = f"{args}: routes O, S or X differ"
        raise SystemExit(msg)
    mirror = zip(kraus(args, ty, np.sqrt), exact, strict=True)
    worst = max(abs(mp.mpf(float(a)) - b) for a, b in mirror)
    bound = 8 * float(worst / (mp.mpf(float(np.finfo(ty).eps)) * scale))
    k = max(32, 1 << math.ceil(math.log2(max(1.0, bound))))
    return "\t".join([*head, ";".join(map(repr, o)), repr(scale), str(k), ";".join(map(repr, x))])


def cases() -> list[tuple[list[float], str]]:
    """Return (args, error) rows; every argument is an f32 value."""
    triples = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (0.25, 0.25, 0.5), (0.5, 0.25, 0.25),
               (0.1, 0.2, 0.3), (1e-6, 2e-6, 3e-6), (0.3, 0, 0), (0, 0, 0.7)]
    rows = [(t, "-") for t in [*triples, *itertools.product((0, 0.25, 0.5, 1), repeat=2)]]
    rows += [((-0.125, 0, 0), "px"), ((math.nan, 0, 0), "px"), ((0, 1.5, 0), "py"),
             ((0, 0, -0.125), "pz"), ((0.5, 0.5, 0.125), "pz"), ((1.5, 0.5), "gamma"),
             ((math.nan, 0.5), "gamma"), ((0.5, -0.125), "p"), ((0.5, math.inf), "p")]
    return [([float(np.float32(v)) for v in a], e if e == "-" else f"InvalidInput:{e}")
            for a, e in rows]


def main() -> None:
    """Write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    DATA.mkdir(parents=True, exist_ok=True)
    for name, ty in (("pauli_channels.tsv", np.float64), ("pauli_channels_f32.tsv", np.float32)):
        lines = [
            (f"# generator: tools/oracle/gen_pauli_channels.py; python {platform.python_version()};"
             f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
            ("# bound: max |y_i - o_i| <= k * eps * scale (x: plus max |x_i - o_i|); k: power of"
             f" two >= 8 * error of the numpy {ty.__name__} mirror, at least 32; f32 inputs"),
            "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx",
            *(row(args, error, ty) for args, error in cases()),
        ]
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
