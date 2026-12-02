"""Generate gate fidelity references from quantized Kraus matrices; run with --date YYYY-MM-DD."""

import argparse
import math
import pathlib
import platform
from collections.abc import Iterator
from importlib import import_module, metadata

import numpy as np

mp = import_module("mpmath")
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
SEED = 20261201
NAMES = ("process_fidelity", "average_gate_fidelity")
Case = tuple[str, int, np.ndarray, np.ndarray, str]


def cases() -> Iterator[Case]:
    """Yield all six named qubit sets, Pauli/GAD sets, seeded mixtures, and invalid inputs."""
    eye, x, y, z = map(np.array, ([[1, 0], [0, 1]], [[0, 1], [1, 0]],
                                 [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]))
    targets = (eye, x, (x + z) / np.sqrt(2), np.diag([1, 1j]))
    for p in (0, 0.1, 0.5, 1):
        a, b = np.sqrt(1 - p), np.sqrt(p)
        sets = [[a * eye, b * q] for q in (x, z, y)]
        sets += [[np.sqrt(1 - 0.75 * p) * eye, *(np.sqrt(p / 4) * q for q in (x, y, z))],
                 [np.diag([1, a]), np.array([[0, b], [0, 0]])],
                 [np.diag([1, a]), np.diag([0, b])],
                 [a * eye, *(np.sqrt(p / 3) * q for q in (x, y, z))]]
        for equilibrium in (0, 0.1, 0.5, 1):
            u, v = np.sqrt(equilibrium), np.sqrt(1 - equilibrium)
            sets += [[u * np.diag([1, a]), u * np.array([[0, b], [0, 0]]),
                      v * np.diag([a, 1]), v * np.array([[0, 0], [b, 0]])]]
        for n, ks in enumerate(sets):
            for t, target in enumerate(targets):
                yield f"qubit_{n}_p{p}_target{t}", 2, np.array(ks), target, "-"
    rng = np.random.default_rng(SEED)
    for d in (3, 4):
        us = [np.linalg.qr(rng.normal(size=(d, d)) + 1j * rng.normal(size=(d, d)))[0]
              for _ in range(4)]
        for count in (1, 3):
            yield f"seeded_{d}_{count}", d, np.array(us[:count]) / np.sqrt(count), us[0], "-"
    for label, d, ks, target, error in (
        ("zero_d", 0, [], [], "d"), ("large_d", 65, [], [], "d"),
        ("empty", 2, [], [], "kraus"), ("partial", 2, [0] * 3, [], "kraus"),
        ("nan_k", 2, [math.nan] * 4, [], "kraus"),
        ("inf_k", 2, [math.inf] * 4, eye, "kraus"),
        ("short_target", 2, eye, [0] * 3, "target"),
        ("long_target", 2, eye, [0] * 5, "target"),
        ("nan_target", 2, eye, [math.nan] * 4, "target"),
        ("inf_target", 2, eye, [math.inf] * 4, "target"),
    ):
        yield label, d, np.array(ks), np.array(target), f"InvalidInput:{error}"


def mirror(ks: np.ndarray, target: np.ndarray, ty: type, d: int) -> list[np.floating]:
    """Mirror the ordered real/imaginary operations in the requested float type."""
    total = ty(0)
    for k in ks.reshape(-1, d * d):
        re, im = ty(0), ty(0)
        for u, v in zip(target.flat, k, strict=True):
            ar, ai, br, bi = map(ty, (u.real, -u.imag, v.real, v.imag))
            re, im = re + (ar * br - ai * bi), im + (ar * bi + ai * br)
        total = total + (re * re + im * im)
    pro = total / ty(d * d)
    return [pro, (ty(d) * pro + ty(1)) / ty(d + 1)]


def rows(case: Case, ty: type) -> Iterator[str]:
    """Compute route O by matrix multiplication and route X by numpy contractions."""
    label, d, ks, target, error = case
    ks, target = [v.astype(np.complex64).astype(np.complex128) for v in (ks, target)]
    args = [part for v in (*ks.flat, *target.flat) for part in (float(v.real), float(v.imag))]
    if error != "-":
        for name in NAMES:
            head = [name, "-", label, f"{d};{ks.size}", (";".join(map(repr, args)) or "-"), error]
            yield "\t".join(head + ["-"] * 4)
        return
    u = mp.matrix([[mp.mpc(complex(v)) for v in row] for row in target])
    total = mp.mpf(0)
    for k in ks:
        prod = u.transpose_conj() * mp.matrix([[mp.mpc(complex(v)) for v in row] for row in k])
        total += abs(sum(prod[i, i] for i in range(d))) ** 2
    o = [total / (d * d), (total / d + 1) / (d + 1)]
    xp = float(np.sum(np.abs(np.einsum("ij,mij->m", target.conj(), ks)) ** 2) / (d * d))
    x = [xp, (d * xp + 1) / (d + 1)]
    scale = max(1.0, *map(float, o), float(np.linalg.norm(args)))
    approx = mirror(ks, target, ty, d)
    for index, name in enumerate(NAMES):
        head = [name, "-", label, f"{d};{ks.size}", (";".join(map(repr, args)) or "-"), error]
        worst = abs(mp.mpf(float(approx[index])) - o[index])
        ratio = float(worst / (mp.mpf(float(np.finfo(ty).eps)) * scale))
        k = max(16, 2 ** math.ceil(math.log2(max(1, 8 * ratio))))
        if abs(x[index] - float(o[index])) > 1e-6 * scale:
            raise ValueError(label)
        yield "\t".join([*head, str(float(o[index])), str(scale), str(k), repr(x[index])])


def main() -> None:
    """Write references and per-row tolerance factors for both scalar types."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, ty in (("", np.float64), ("_f32", np.float32)):
        header = ("# tools/oracle/gen_gate_fidelity.py; version 1;"
                  f" python {platform.python_version()}; mpmath {mp.__version__};"
                  f" numpy {np.__version__}; scipy {metadata.version('scipy')}; date {date};"
                  f" precision 60 digits; seed {SEED}; f32 inputs; bound |y-o| <= k*eps*scale;"
                  f" scale=max(1,|o|,norm(args)); k: 2^n >= 8*numpy {ty.__name__} error, min 16;"
                  " route X bound adds |x-o|")
        lines = [header, "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        lines += [row for case in cases() for row in rows(case, ty)]
        (DATA / f"gate_fidelity{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
