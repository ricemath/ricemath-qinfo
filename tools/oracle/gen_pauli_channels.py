"""Reference data of pauli_channel_kraus and generalized_amplitude_damping_kraus.

Run from the repository root with the oracle Python (mpmath, numpy):

    nice -n 10 <python> -I tools/oracle/gen_pauli_channels.py --date YYYY-MM-DD

Writes tests/data/pauli_channels.tsv (f64) and tests/data/pauli_channels_f32.tsv. Route O is
mpmath at 60 digits, route S checks completeness and the closed-form action of each channel,
route X is numpy in float64, and the bound factor k comes from a numpy mirror of the stated
method in the type of the file (PLAN.md C9). Stops (exit 1) when route S fails.
"""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
DATA = ROOT / "tests" / "data"
VERSION = "1.0"
DIGITS = 60
K_FACTOR = 8
K_FLOOR = 32
S_TOL = 1e-35
X_TOL = 1e-6
PAULI = "pauli_channel_kraus"
GAD = "generalized_amplitude_damping_kraus"
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
mp.mp.dps = DIGITS


def pauli_ops(args: list, sqrt: object, one: object) -> list:
    """Return the four Pauli channel operators as 2x2 lists of (re, im) pairs."""
    px, py, pz = args
    zero = one - one
    a = sqrt(((one - px) - py) - pz)
    b, c, d = sqrt(px), sqrt(py), sqrt(pz)
    o = (zero, zero)
    return [
        [(a, zero), o, o, (a, zero)],
        [o, (b, zero), (b, zero), o],
        [o, (zero, -c), (zero, c), o],
        [(d, zero), o, o, (-d, zero)],
    ]


def gad_ops(args: list, sqrt: object, one: object) -> list:
    """Return the four generalized amplitude damping operators."""
    g, p = args
    zero = one - one
    u, v = sqrt(p), sqrt(one - p)
    s, t = sqrt(one - g), sqrt(g)
    o = (zero, zero)
    return [
        [(u, zero), o, o, (u * s, zero)],
        [o, (u * t, zero), o, o],
        [(v * s, zero), o, o, (v, zero)],
        [o, o, (v * t, zero), o],
    ]


OPS = {PAULI: pauli_ops, GAD: gad_ops}


def flat(ops: list) -> list:
    """Flatten operators to re, im values."""
    return [part for op in ops for entry in op for part in entry]


def closed_form(function: str, args: list, rho: list) -> list:
    """Return the closed-form action of a channel on a 2x2 matrix (row-major)."""
    a, b, c, d = rho
    if function == PAULI:
        px, py, pz = args
        keep = 1 - px - py
        same = 1 - px - py - 2 * pz
        swap = px - py
        return [keep * a + (px + py) * d, same * b + swap * c,
                same * c + swap * b, keep * d + (px + py) * a]
    g, p = args
    s = mp.sqrt(1 - g)
    return [(1 - g * (1 - p)) * a + g * p * d, s * b, s * c,
            (1 - g * p) * d + g * (1 - p) * a]


def route_s(function: str, args: list, ops: list) -> float:
    """Return the largest error of completeness and of the closed-form action."""
    ks = [[mp.mpc(re, im) for re, im in op] for op in ops]
    worst = mp.mpf(0)
    for i in range(2):
        for j in range(2):
            total = sum(mp.conj(k[2 * m + i]) * k[2 * m + j] for k in ks for m in range(2))
            worst = max(worst, abs(total - (1 if i == j else 0)))
    # The four matrix units span all inputs, so this checks the whole channel.
    for unit in range(4):
        rho = [mp.mpc(1 if n == unit else 0) for n in range(4)]
        want = closed_form(function, args, rho)
        for i in range(2):
            for j in range(2):
                got = sum(k[2 * i + a] * rho[2 * a + b] * mp.conj(k[2 * j + b])
                          for k in ks for a in range(2) for b in range(2))
                worst = max(worst, abs(got - want[2 * i + j]))
    return float(worst)


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return float(np.float32(v))


def cases() -> list:
    """Return (function, case, args, error) rows; every argument is an f32 value."""
    triples = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (0.25, 0.25, 0.5), (0.5, 0.25, 0.25),
               (0.1, 0.2, 0.3), (1e-6, 2e-6, 3e-6), (0.3, 0, 0), (0, 0, 0.7), (0.25, 0.25, 0.25)]
    grid = (0, 0.25, 0.5, 1)
    rows = [(PAULI, "exact", t, "-") for t in triples]
    rows += [(GAD, "exact", (g, p), "-") for g in grid for p in grid]
    errors = [
        (PAULI, (-0.125, 0, 0), "px"), (PAULI, (math.nan, 0, 0), "px"),
        (PAULI, (0, 1.5, 0), "py"), (PAULI, (0, 0, -0.125), "pz"),
        (PAULI, (0.5, 0.5, 0.125), "pz"), (GAD, (1.5, 0.5), "gamma"),
        (GAD, (math.nan, 0.5), "gamma"), (GAD, (0.5, -0.125), "p"),
        (GAD, (0.5, math.inf), "p"),
    ]
    rows += [(f, "error", a, f"InvalidInput:{n}") for f, a, n in errors]
    return [(f, c, [r32(v) for v in a], e) for f, c, a, e in rows]


def power_of_two(error: float) -> int:
    """Return k of PLAN.md C9 for a mirror error in units of eps * scale."""
    k = K_FLOOR
    while k < K_FACTOR * error:
        k *= 2
    return k


def run(function: str, args: list) -> dict:
    """Run the routes O, S, X and both mirrors of one value row."""
    margs = [mp.mpf(v) for v in args]
    ops = OPS[function](margs, mp.sqrt, mp.mpf(1))
    s_error = route_s(function, margs, ops)
    if s_error > S_TOL:
        msg = f"{function} {args}: routes O and S differ by {s_error}"
        raise SystemExit(msg)
    exact = flat(ops)
    o = [float(v) for v in exact]
    scale = max(1.0, max(abs(v) for v in o))
    x = [float(v) for v in flat(OPS[function]([np.float64(v) for v in args], np.sqrt,
                                              np.float64(1)))]
    if max(abs(a - b) for a, b in zip(x, o, strict=True)) > X_TOL * scale:
        msg = f"{function} {args}: route X is far from route O"
        raise SystemExit(msg)
    mirror = {}
    for ty, kind in (("f64", np.float64), ("f32", np.float32)):
        got = flat(OPS[function]([kind(v) for v in args], np.sqrt, kind(1)))
        worst = max(abs(mp.mpf(float(a)) - b) for a, b in zip(got, exact, strict=True))
        mirror[ty] = float(worst / (mp.mpf(float(np.finfo(kind).eps)) * scale))
    return {"o": o, "x": x, "scale": scale, "mirror": mirror, "s": s_error}


def join(values: list) -> str:
    """Shortest round-trip text of floats, ';' between them."""
    return ";".join(repr(float(v)) for v in values)


def main() -> int:
    """Build the rows and write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = [(f, c, a, e, run(f, a) if e == "-" else None) for f, c, a, e in cases()]
    values = [(f, c, r) for f, c, _, _, r in rows if r is not None]
    DATA.mkdir(parents=True, exist_ok=True)
    for ty, name, bits in (("f64", "pauli_channels.tsv", 52),
                           ("f32", "pauli_channels_f32.tsv", 23)):
        worst: dict = {}
        for f, c, r in values:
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
            f"# largest difference of routes O and S: {max(r['s'] for _, _, r in values):.3g}",
            "# largest mirror error (units of eps * scale): "
            + ", ".join(f"{f} {e:.2f}" for (f, _), e in sorted(worst.items())),
            "\t".join(COLUMNS),
        ]
        for f, c, args, error, r in rows:
            head = [f, "-", c, "-", join(args), error]
            if r is None:
                tail = ["-", "-", "-", "-"]
            else:
                tail = [join(r["o"]), repr(r["scale"]), str(power_of_two(worst[f, c])),
                        join(r["x"])]
            lines.append("\t".join(head + tail))
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows per file")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
