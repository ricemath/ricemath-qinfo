"""Write the fixtures of ricemath-qinfo and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
value where the oracle has one (or a value where the oracle has none), or when a planned
exact eigenvalue is too near 0.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
S_TOL = 1e-35
X_TOL = 1e-6
K_FACTOR = 8
K_FLOOR = 32
NAN = float("nan")
# Leading scalar arguments that the scale does not count; None: no argument counts.
SKIP: dict[str, int | None] = {
    "renyi_entropy": 1, "depolarize": 1, "qubit_channel_kraus": None, "haar_state": None,
    "haar_unitary": None,
}


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
M = _load("mirror")
RNG = np.random.default_rng(20261201)


# ---- inputs (every value is an f32 value) ------------------------------------------------------


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return float(np.float32(v))


def gargs(m: np.ndarray) -> list[float]:
    """re;im pairs of a general matrix (or vector), rounded to f32."""
    return [r32(w) for z in np.asarray(m).reshape(-1) for w in (z.real, z.imag)]


def hargs(m: np.ndarray) -> list[float]:
    """re;im pairs of an exactly Hermitian f32 matrix from the lower triangle of m."""
    m = np.asarray(m, dtype=np.complex128)
    d = m.shape[0]
    low = np.tril(m, -1)
    low = np.vectorize(lambda z: complex(r32(z.real), r32(z.imag)))(low) if d > 1 else low
    h = low + low.conj().T + np.diag([r32(x) for x in m.diagonal().real])
    return gargs(h)


def cnormal(*shape: int) -> np.ndarray:
    """Complex standard normal samples."""
    return RNG.normal(size=shape) + 1j * RNG.normal(size=shape)


def state(d: int) -> np.ndarray:
    """Return a generic full-rank state G G^dagger / Tr with G of size d x 2d."""
    g = cnormal(d, 2 * d)
    r = g @ g.conj().T
    return r / np.trace(r).real


def hermitian(d: int) -> np.ndarray:
    """Return a generic Hermitian matrix (G + G^dagger) / 2."""
    g = cnormal(d, d)
    return (g + g.conj().T) / 2


def proj(v: list[complex], scale: float) -> np.ndarray:
    """Scale v v^dagger (exact for small Gaussian integers and a power of two)."""
    x = np.array(v, dtype=np.complex128)
    return np.outer(x, x.conj()) * scale


BELL = proj([1, 0, 0, 1], 0.5)
SINGLET = proj([0, 1, -1, 0], 0.5)
PLUS = proj([1, 1], 0.5)
PLUS_I = proj([1, 1j], 0.5)
PURE4 = proj([1, 1j, -1, 1], 0.25)
GHZ = proj([1, 0, 0, 0, 0, 0, 0, 1], 0.5)


def werner(p: float) -> np.ndarray:
    """P Bell + (1 - p) I / 4 (exact for a dyadic p)."""
    return p * BELL + (1 - p) * np.eye(4) / 4


def diag(*v: float) -> np.ndarray:
    """Return a diagonal matrix."""
    return np.diag(np.array(v, dtype=np.complex128))


def nan_at(args: list[float], i: int) -> list[float]:
    """Args with a NaN at index i."""
    out = list(args)
    out[i] = NAN
    return out


def nonherm(d: int) -> list[float]:
    """Return a matrix whose upper triangle differs from the conjugate of the lower one."""
    m = np.array(hargs(state(d)))
    m[2 * 1] = r32(m[2 * 1] + 0.25)
    return [float(v) for v in m]


@dataclass
class Case:
    """One fixture row before the routes run."""

    function: str
    variant: str
    case: str
    ints: list[int]
    args: list[float]
    error: str = "-"
    o: list[float] = field(default_factory=list)
    scale: float = 1.0
    x: list[float] | None = None
    k: dict[str, int] = field(default_factory=dict)


CASES: list[Case] = []


def add(key: str, ints: list[int], args: list[float], error: str = "-") -> None:
    """Add a row; key is "function variant case"."""
    function, variant, case = key.split()
    CASES.append(Case(function, variant, case, ints, args, error))


def eigen_cases(fn: str) -> None:
    """Return the rows of hermitian_eigenvalues and hermitian_eigen (the same inputs)."""
    for d in (1, 2, 3, 4, 5, 8, 16):
        add(f"{fn} - generic", [d], hargs(hermitian(d)))
    for d in (2, 4, 8):
        add(f"{fn} - state", [d], hargs(state(d)))
    h = np.array(hargs(hermitian(4)))
    add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, 100)])
    add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, -100)])
    add(f"{fn} - degenerate", [4], hargs(np.eye(4)))
    add(f"{fn} - degenerate", [4], hargs(werner(0.5)))
    add(f"{fn} - degenerate", [8], hargs(np.eye(8) / 8))
    near = diag(1, 1 + 2.0**-20, 2)
    near[1, 0] = near[2, 1] = 2.0**-22
    add(f"{fn} - near", [3], hargs(near))
    add(f"{fn} - diagonal", [4], hargs(diag(3, -1, 2, 0.5)))
    add(f"{fn} - zero", [3], hargs(np.zeros((3, 3))))
    add(f"{fn} - rank1", [4], hargs(BELL))
    add(f"{fn} - rank1", [2], hargs(PLUS_I))
    add(f"{fn} - error", [0], [], "InvalidInput:d")
    add(f"{fn} - error", [3], nonherm(3), "InvalidInput:a")
    add(f"{fn} - error", [2], nan_at(hargs(state(2)), 2), "InvalidInput:a")
    add(f"{fn} - error", [2], hargs(state(2))[:6], "InvalidInput:a")


def seed_cases() -> None:
    """Return the rows of the seed functions."""
    eigen_cases("hermitian_eigenvalues")
    eigen_cases("hermitian_eigen")
    fn = "psd_sqrt"
    for d in (2, 3, 4, 8):
        add(f"{fn} - generic", [d], hargs(state(d)))
    add(f"{fn} - scaled", [3], [float(v) for v in np.ldexp(np.array(hargs(state(3))), 60)])
    for m in (BELL, PLUS, PURE4, GHZ):
        add(f"{fn} - pure", [m.shape[0]], hargs(m))
    add(f"{fn} - degenerate", [4], hargs(werner(0.25)))
    add(f"{fn} - degenerate", [4], hargs(np.eye(4) / 4))
    add(f"{fn} - singular", [4], hargs(diag(0.5, 0.25, 0.25, 0)))
    add(f"{fn} - zero", [2], hargs(np.zeros((2, 2))))
    add(f"{fn} - error", [2], hargs(diag(1, -1 / 16)), "InvalidInput:a")
    add(f"{fn} - error", [3], nonherm(3), "InvalidInput:a")
    add(f"{fn} - error", [0], [], "InvalidInput:d")
    fn = "density_from_ket"
    for d in (1, 2, 3, 4, 8):
        v = cnormal(d)
        add(f"{fn} - generic", [d], gargs(v / np.linalg.norm(v)))
    add(f"{fn} - exact", [4], gargs(np.array([1, 1j, -1, 1]) / 2))
    add(f"{fn} - unnormalized", [2], gargs(np.array([3, 4j])))
    add(f"{fn} - error", [0], [], "InvalidInput:d")
    add(f"{fn} - error", [2], [1.0, 0.0, NAN, 0.0], "InvalidInput:ket")
    add(f"{fn} - error", [3], [1.0, 0.0, 0.0, 0.0], "InvalidInput:ket")
    fn = "purity"
    for d in (1, 2, 3, 4, 8):
        add(f"{fn} - generic", [d], hargs(state(d)))
    for m in (BELL, werner(0.25), np.eye(8) / 8, PURE4):
        add(f"{fn} - exact", [m.shape[0]], hargs(m))
    add(f"{fn} - hermitian", [4], hargs(hermitian(4)))
    add(f"{fn} - error", [3], nonherm(3), "InvalidInput:rho")
    add(f"{fn} - error", [2], nan_at(hargs(state(2)), 0), "InvalidInput:rho")
    add(f"{fn} - error", [0], [], "InvalidInput:d")


def composite_cases() -> None:
    """Return the rows of kron, partial_trace, partial_transpose, negativity, log_negativity."""
    for da, db in ((1, 2), (2, 2), (2, 3), (3, 2), (4, 4)):
        add("kron - generic", [da, db], gargs(cnormal(da, da)) + gargs(cnormal(db, db)))
    add("kron - exact", [2, 2], hargs(PLUS) + hargs(PLUS_I))
    add("kron - error", [0, 2], gargs(cnormal(2, 2)), "InvalidInput:da")
    add("kron - error", [8, 9], gargs(cnormal(8, 8)) + gargs(cnormal(9, 9)),
        "InvalidInput:db")
    add("kron - error", [2, 2], gargs(cnormal(2, 2)) + nan_at(gargs(cnormal(2, 2)), 3),
        "InvalidInput:b")
    for fn in ("partial_trace", "partial_transpose"):
        for v in ("A", "B"):
            for da, db in ((2, 2), (2, 3), (3, 2), (2, 4), (4, 2)):
                add(f"{fn} {v} generic", [da, db], gargs(cnormal(da * db, da * db)))
            add(f"{fn} {v} exact", [2, 2], hargs(BELL))
            add(f"{fn} {v} exact", [2, 4], hargs(GHZ))
            add(f"{fn} {v} exact", [4, 2], hargs(GHZ))
            add(f"{fn} {v} state", [2, 3], hargs(state(6)))
        add(f"{fn} A error", [0, 2], [], "InvalidInput:da")
        add(f"{fn} B error", [2, 2], gargs(cnormal(3, 3)), "InvalidInput:rho")
        add(f"{fn} A error", [2, 2], nan_at(gargs(cnormal(4, 4)), 5), "InvalidInput:rho")
    for fn in ("negativity", "log_negativity"):
        for p in (0, 0.25, 0.5, 0.75, 1):
            add(f"{fn} - werner", [2, 2], hargs(werner(p)))
        add(f"{fn} - exact", [2, 2], hargs(SINGLET))
        add(f"{fn} - exact", [2, 2], hargs(PURE4))
        add(f"{fn} - exact", [2, 4], hargs(GHZ))
        for da, db in ((2, 2), (2, 3), (3, 3)):
            add(f"{fn} - generic", [da, db], hargs(state(da * db)))
        add(f"{fn} - error", [2, 2], nonherm(4), "InvalidInput:rho")
        add(f"{fn} - error", [0, 2], [], "InvalidInput:da")


def entropy_cases() -> None:
    """Return the rows of the entropies."""
    fn = "shannon_entropy"
    for p in ([0.25] * 4, [0.5, 0.5], [1.0, 0.0, 0.0], [2.0, 3.0], [1e-30, 1.0]):
        add(f"{fn} - exact", [], [r32(v) for v in p])
    for n in (3, 8):
        v = RNG.random(n)
        add(f"{fn} - generic", [], [r32(x) for x in v / v.sum()])
    add(f"{fn} - error", [], [], "InvalidInput:p")
    add(f"{fn} - error", [], [0.5, -0.25], "InvalidInput:p")
    add(f"{fn} - error", [], [0.5, NAN], "InvalidInput:p")
    exact = [BELL, PLUS, PURE4, werner(0.5), np.eye(8) / 8, diag(0.5, 0.25, 0.25, 0)]
    for fn in ("von_neumann_entropy", "renyi_entropy"):
        alphas = [None] if fn == "von_neumann_entropy" else [0.25, 0.5, 1.0, 2.0, 3.0, 10.0]
        for a in alphas:
            pre = [] if a is None else [a]
            for d in (2, 3, 4, 8):
                add(f"{fn} - generic", [d], pre + hargs(state(d)))
            for m in exact:
                add(f"{fn} - exact", [m.shape[0]], pre + hargs(m))
        pre = [] if fn == "von_neumann_entropy" else [2.0]
        add(f"{fn} - error", [2], [*pre, *hargs(diag(1, -1 / 16))], "InvalidInput:rho")
        add(f"{fn} - error", [3], pre + nonherm(3), "InvalidInput:rho")
        add(f"{fn} - error", [0], pre, "InvalidInput:d")
    for bad in (0.0, -1.0, NAN, math.inf):
        add("renyi_entropy - error", [2], [bad, *hargs(PLUS)], "InvalidInput:alpha")
    fn = "relative_entropy"
    for d in (2, 3, 4):
        add(f"{fn} - generic", [d], hargs(state(d)) + hargs(state(d)))
    s3 = hargs(state(3))
    add(f"{fn} - equal", [3], s3 + s3)
    add(f"{fn} - pure", [4], hargs(BELL) + hargs(state(4)))
    add(f"{fn} - support", [3], hargs(diag(0.5, 0.5, 0)) + hargs(diag(0.25, 0.25, 0.5)))
    add(f"{fn} - support", [3], hargs(diag(0.5, 0, 0.5)) + hargs(diag(0.5, 0.5, 0)), "NoValue")
    add(f"{fn} - error", [2], hargs(diag(1, -1 / 16)) + hargs(PLUS), "InvalidInput:rho")
    add(f"{fn} - error", [2], hargs(PLUS) + hargs(diag(1, -1 / 16)), "InvalidInput:sigma")
    add(f"{fn} - error", [0], [], "InvalidInput:d")


def distance_cases() -> None:
    """Return the rows of fidelity, trace_distance, bures_distance."""
    for fn in ("fidelity", "trace_distance", "bures_distance"):
        for d in (2, 3, 4, 8):
            add(f"{fn} - generic", [d], hargs(state(d)) + hargs(state(d)))
        s4 = hargs(state(4))
        add(f"{fn} - equal", [4], s4 + s4)
        add(f"{fn} - pure", [4], hargs(BELL) + hargs(state(4)))
        add(f"{fn} - pure", [4], hargs(state(4)) + hargs(PURE4))
        add(f"{fn} - exact", [4], hargs(BELL) + hargs(SINGLET))
        add(f"{fn} - exact", [4], hargs(werner(0.5)) + hargs(BELL))
        add(f"{fn} - exact", [2], hargs(diag(1, 0)) + hargs(diag(0, 1)))
        near = np.array(hargs(state(3)))
        shifted = list(near)
        shifted[0] = r32(shifted[0] + 2.0**-20)
        add(f"{fn} - near", [3], [float(v) for v in near] + shifted)
        add(f"{fn} - error", [3], nonherm(3) + hargs(state(3)), "InvalidInput:rho")
        add(f"{fn} - error", [0], [], "InvalidInput:d")
    add("fidelity - error", [2], hargs(diag(1, -1 / 16)) + hargs(PLUS), "InvalidInput:rho")
    add("fidelity - error", [2], hargs(np.eye(2) / 2) + hargs(diag(1, -1 / 16)),
        "InvalidInput:sigma")
    add("trace_distance - error", [3], hargs(state(3)) + nonherm(3), "InvalidInput:sigma")


def entanglement_cases() -> None:
    """Return the rows of concurrence and entanglement_of_formation."""
    for fn in ("concurrence", "entanglement_of_formation"):
        for p in (0, 0.25, 0.3125, 0.375, 0.5, 0.75, 1):
            add(f"{fn} - werner", [], hargs(werner(p)))
        for m in (BELL, SINGLET, PURE4, diag(1, 0, 0, 0), diag(0.5, 0, 0, 0.5)):
            add(f"{fn} - exact", [], hargs(m))
        for _ in range(4):
            add(f"{fn} - generic", [], hargs(state(4)))
        add(f"{fn} - error", [], nonherm(4), "InvalidInput:rho")
        add(f"{fn} - error", [], hargs(diag(1, 0.25, 0, -0.25)), "InvalidInput:rho")
        add(f"{fn} - error", [], hargs(state(2)), "InvalidInput:rho")


def pauli_cases() -> None:
    """Return the rows of bloch_vector, density_from_bloch, pauli_expectation."""
    fn = "bloch_vector"
    for m in (diag(1, 0), diag(0, 1), PLUS, PLUS_I, np.eye(2) / 2):
        add(f"{fn} - exact", [], hargs(m))
    for _ in range(3):
        add(f"{fn} - generic", [], hargs(state(2)))
    add(f"{fn} - error", [], nonherm(2), "InvalidInput:rho")
    add(f"{fn} - error", [], hargs(state(3)), "InvalidInput:rho")
    fn = "density_from_bloch"
    for r in ((0, 0, 1), (0.6, 0, 0.8), (0, 0, 0), (-0.5, 0.5, 0.5)):
        add(f"{fn} - exact", [], [r32(v) for v in r])
    for _ in range(3):
        v = RNG.normal(size=3)
        add(f"{fn} - generic", [], [r32(x) for x in 0.9 * v / np.linalg.norm(v)])
    add(f"{fn} - error", [], [0.0, NAN, 0.0], "InvalidInput:r")
    fn = "pauli_expectation"
    for w in ("I", "X", "Y", "Z"):
        add(f"{fn} {w} generic", [], hargs(state(2)))
    for w in ("XX", "YZ", "ZZ", "IY"):
        add(f"{fn} {w} generic", [], hargs(state(4)))
        add(f"{fn} {w} exact", [], hargs(PURE4))
    for w in ("XYZ", "ZZI", "XXX"):
        add(f"{fn} {w} generic", [], hargs(state(8)))
        add(f"{fn} {w} exact", [], hargs(GHZ))
    add(f"{fn} - error", [], hargs(state(2)), "InvalidInput:paulis")
    add(f"{fn} XX error", [], hargs(state(2)), "InvalidInput:rho")
    add(f"{fn} Z error", [], nonherm(2), "InvalidInput:rho")


QUBIT = ("BitFlip", "PhaseFlip", "BitPhaseFlip", "Depolarizing", "AmplitudeDamping",
         "PhaseDamping")


def qkraus_args(kind: str, p: float) -> list[float]:
    """Return the Kraus operators of a qubit channel, rounded to f32."""
    out = []
    for k in M.qubit_kraus(M.Ty("f64"), kind, np.float64(p)):
        out += gargs(k)
    return out


def channel_cases() -> None:
    """Return the rows of qubit_channel_kraus, apply_kraus, depolarize."""
    fn = "qubit_channel_kraus"
    for kind in QUBIT:
        for p in (0.0, 1e-6, 0.25, 0.5, 0.9, 1.0):
            add(f"{fn} {kind} exact", [], [r32(p)])
    for bad in (-0.125, 1.5, NAN):
        add(f"{fn} AmplitudeDamping error", [], [bad], "InvalidInput:p")
    fn = "apply_kraus"
    for kind in QUBIT:
        add(f"{fn} - qubit", [2], qkraus_args(kind, 0.25) + hargs(state(2)))
    for d, n in ((2, 1), (3, 2), (4, 3)):
        ks = [g for _ in range(n) for g in gargs(cnormal(d, d) / 2)]
        add(f"{fn} - generic", [d], ks + gargs(cnormal(d, d)))
    add(f"{fn} - error", [2], [*qkraus_args("BitFlip", 0.5), 1.0, 0.0, *hargs(PLUS)],
        "InvalidInput:kraus")
    add(f"{fn} - error", [2], hargs(PLUS), "InvalidInput:kraus")
    add(f"{fn} - error", [0], [], "InvalidInput:d")
    fn = "depolarize"
    for d in (2, 3, 4):
        for p in (0.0, 0.25, 1.0):
            add(f"{fn} - generic", [d], [p, *gargs(cnormal(d, d))])
    add(f"{fn} - exact", [4], [0.5, *hargs(BELL)])
    add(f"{fn} - error", [2], [1.5, *hargs(PLUS)], "InvalidInput:p")
    add(f"{fn} - error", [2], [0.5, *hargs(PLUS)[:6]], "InvalidInput:rho")


def choi_exact(vs: list[list[complex]]) -> np.ndarray:
    """Sum v v^dagger of exact vectors."""
    return sum(np.outer(np.array(v), np.array(v).conj()) for v in vs)


def represent_cases() -> None:
    """Return the rows of the channel representations."""
    for fn in ("choi_from_kraus", "superoperator_from_kraus"):
        for kind in QUBIT:
            add(f"{fn} - qubit", [2], qkraus_args(kind, 0.25))
        for d, n in ((2, 2), (3, 2), (4, 1)):
            add(f"{fn} - generic", [d], [g for _ in range(n) for g in gargs(cnormal(d, d))])
        add(f"{fn} - error", [2], [], "InvalidInput:kraus")
        add(f"{fn} - error", [2], [1.0, 0.0], "InvalidInput:kraus")
        add(f"{fn} - error", [9], gargs(cnormal(9, 9)), "InvalidInput:d")
    fn = "ptm_from_kraus"
    for kind in QUBIT:
        add(f"{fn} - qubit", [1], qkraus_args(kind, 0.25))
    cnot = np.array([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 0, 1], [0, 0, 1, 0]])
    add(f"{fn} - exact", [2], gargs(cnot))
    add(f"{fn} - generic", [2], gargs(cnormal(4, 4) / 2) + gargs(cnormal(4, 4) / 2))
    add(f"{fn} - error", [0], [], "InvalidInput:n_qubits")
    add(f"{fn} - error", [4], [], "InvalidInput:n_qubits")
    add(f"{fn} - error", [1], [1.0, 0.0, 0.0], "InvalidInput:kraus")
    fn = "kraus_from_choi"
    exact = [
        choi_exact([[1, 0, 0, 1]]),
        choi_exact([[0, 1, 1, 0]]),
        choi_exact([[1, 0, 0, 0.5]]) + diag(0, 0, 0.75, 0),
        choi_exact([[1, 0, 0, 0.5]]) + diag(0, 0, 0, 0.75),
        0.5 * choi_exact([[1, 0, 0, 1]]) + 0.25 * np.eye(4),
    ]
    for j in exact:
        add(f"{fn} - exact", [2], hargs(j))
    v3 = [[1, 0.5j, 0, 0, 1, 0, -0.5, 0, 1], [0, 1, 0, 0.25, 0, 0, 0, 0.5j, 0]]
    add(f"{fn} - exact", [3], hargs(choi_exact(v3)))
    add(f"{fn} - error", [2], hargs(diag(1, 0.5, 0.5, -0.25)), "InvalidInput:choi")
    add(f"{fn} - error", [2], nonherm(4), "InvalidInput:choi")
    add(f"{fn} - error", [0], [], "InvalidInput:d")


def haar_cases() -> None:
    """Return the rows of haar_state and haar_unitary."""
    for d in (1, 2, 4, 8):
        add("haar_state - generic", [d], [r32(v) for v in RNG.normal(size=2 * d)])
    add("haar_state - error", [2], [0.0] * 4, "NoValue")
    add("haar_state - error", [2], [1.0, NAN, 0.0, 0.0], "InvalidInput:normals")
    add("haar_state - error", [2], [1.0, 0.0, 0.0], "InvalidInput:normals")
    for d in (1, 2, 3, 4, 8):
        add("haar_unitary - generic", [d], [r32(v) for v in RNG.normal(size=2 * d * d)])
    add("haar_unitary - error", [2], [0.0] * 8, "NoValue")
    add("haar_unitary - error", [2], [1.0, NAN, *[0.5] * 6], "InvalidInput:normals")
    add("haar_unitary - error", [2], [1.0] * 6, "InvalidInput:normals")


# ---- routes, scales, tolerance factors -------------------------------------------------------


def scale_of(c: Case, o: list[float]) -> float:
    """max(1, max |o_i|, the 2-norm of the matrix and vector arguments)."""
    skip = SKIP.get(c.function, 0)
    norm = 0.0 if skip is None else math.sqrt(math.fsum(v * v for v in c.args[skip:]))
    return max([1.0, norm, *[abs(v) for v in o]])


def check_eigen_gap(c: Case) -> None:
    """Stop when a state input has an exact eigenvalue in (0, 2^-12 max]."""
    if c.function in {"hermitian_eigenvalues", "hermitian_eigen", "kron", "partial_trace",
                      "partial_transpose", "shannon_entropy", "bloch_vector", "purity",
                      "density_from_ket", "density_from_bloch", "pauli_expectation",
                      "qubit_channel_kraus", "apply_kraus", "depolarize", "choi_from_kraus",
                      "superoperator_from_kraus", "ptm_from_kraus", "haar_state",
                      "haar_unitary", "trace_distance"}:
        return
    d = c.ints[0] if c.ints else 4
    if c.function in {"negativity", "log_negativity"}:
        d = c.ints[0] * c.ints[1]
    if c.function == "kraus_from_choi":
        d = c.ints[0] ** 2
    skip = SKIP.get(c.function, 0) or 0
    a = c.args[skip:]
    nmat = len(a) // (2 * d * d)
    for k in range(nmat):
        vals = F.eigh(F.herm(a[2 * d * d * k:], d))[0]
        top = max(abs(v) for v in vals)
        for v in vals:
            if abs(v) > F.TINY * max(top, 1) and abs(v) <= mp.mpf(2) ** -12 * top:
                msg = f"{c.function} {c.case}: eigenvalue {v} too near 0"
                raise SystemExit(msg)


def mirror_error(c: Case, ty: str) -> float:
    """Return the largest error of the mirror in units of eps * scale; stop when it has no value."""
    try:
        m = M.run(c.function, c.variant, c.ints, c.args, ty)
    except (M.NoValueError, M.InvalidInputError) as e:
        msg = f"mirror {ty} gives no value: {c.function} {c.case} {c.ints}: {e!r}"
        raise SystemExit(msg) from e
    if len(m) != len(c.o) or not all(math.isfinite(v) for v in m):
        msg = f"mirror {ty} result has the wrong shape: {c.function} {c.case}"
        raise SystemExit(msg)
    if c.function == "kraus_from_choi" and m[0] != c.o[0]:
        msg = f"mirror {ty} gives {m[0]} Kraus operators, oracle {c.o[0]}"
        raise SystemExit(msg)
    eps = float(np.finfo(np.float32 if ty == "f32" else np.float64).eps)
    return max(abs(a - b) for a, b in zip(m, c.o, strict=True)) / (eps * c.scale)


PSD_FUNCS = {"psd_sqrt", "von_neumann_entropy", "renyi_entropy", "relative_entropy", "fidelity",
             "concurrence", "entanglement_of_formation", "kraus_from_choi"}


def mirror_outcome(c: Case, ty: str) -> str | None:
    """Return the error of the mirror for a row ("NoValue", "InvalidInput:<name>") or None."""
    try:
        M.run(c.function, c.variant, c.ints, c.args, ty)
    except M.NoValueError:
        return "NoValue"
    except M.InvalidInputError as e:
        return f"InvalidInput:{e}"
    except (IndexError, ValueError, KeyError, ZeroDivisionError, TypeError):
        return None
    return None


def check_error_row(c: Case) -> None:
    """Stop when a NoValue row has an oracle value or the mirror gives another error."""
    o_fn, _ = F.ROUTES[c.function]
    if c.error == "NoValue":
        try:
            o_fn(c.variant, c.ints, c.args)
        except F.NoValueError:
            pass
        else:
            msg = f"{c.function}: NoValue row has an oracle value"
            raise SystemExit(msg)
    if c.error != "NoValue" and c.function not in PSD_FUNCS:
        return
    for ty in ("f32", "f64"):
        got = mirror_outcome(c, ty)
        if got is not None and got != c.error:
            msg = f"{c.function} {c.case}: mirror gives {got}, row says {c.error}"
            raise SystemExit(msg)


def run_case(c: Case) -> float:
    """Compute o, x and the scale of a value row; return the O-S difference / scale."""
    o_fn, s_fn = F.ROUTES[c.function]
    check_eigen_gap(c)
    ov = o_fn(c.variant, c.ints, c.args)
    sv = s_fn(c.variant, c.ints, c.args)
    c.o = [float(v) for v in ov]
    c.scale = scale_of(c, c.o)
    diff = max(abs(mp.mpf(a) - mp.mpf(b)) for a, b in zip(ov, sv, strict=True)) / c.scale
    if len(ov) != len(sv) or diff > S_TOL:
        msg = f"routes O and S differ: {c.function} {c.case} {c.ints}: {diff}"
        raise SystemExit(msg)
    x_fn = F.XROUTES.get(c.function)
    x = x_fn(c.variant, c.ints, c.args) if x_fn else None
    if x is not None and len(x) == len(c.o) and max(
            abs(a - b) for a, b in zip(x, c.o, strict=True)) <= X_TOL * c.scale:
        c.x = x
    return float(diff)


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two at least v (at least K_FLOOR)."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


@dataclass
class Stats:
    """Numbers for the fixture header."""

    os_diff: float = 0.0
    x_dropped: int = 0
    worst: dict[str, dict[str, tuple[float, str]]] = field(default_factory=dict)


def tolerance_factors(stats: Stats) -> None:
    """Set k per (function, variant, case) and type from the mirror errors."""
    groups: dict[tuple[str, str, str], list[Case]] = {}
    for c in CASES:
        if c.error == "-":
            groups.setdefault((c.function, c.variant, c.case), []).append(c)
    for ty in ("f32", "f64"):
        worst = stats.worst.setdefault(ty, {})
        for key, rows in groups.items():
            err = max(mirror_error(c, ty) for c in rows)
            k = pow2_at_least(K_FACTOR * err)
            for c in rows:
                c.k[ty] = k
            if err > worst.get(key[0], (-1.0, ""))[0]:
                worst[key[0]] = (err, key[2])


def fmt(v: float) -> str:
    """Shortest round-trip text of a float."""
    return repr(float(v))


def row_text(c: Case, ty: str) -> str:
    """One data line."""
    ints = ";".join(str(i) for i in c.ints) or "-"
    args = ";".join(fmt(v) for v in c.args) or "-"
    if c.error != "-":
        return f"{c.function}\t{c.variant}\t{c.case}\t{ints}\t{args}\t{c.error}\t-\t-\t-\t-"
    x = ";".join(fmt(v) for v in c.x) if c.x is not None else "-"
    return "\t".join([c.function, c.variant, c.case, ints, args, "-",
                      ";".join(fmt(v) for v in c.o), fmt(c.scale), str(c.k[ty]), x])


def header(ty: str, n: int, date: str, stats: Stats) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if ty == "f32" else "2^-52"
    worst = ", ".join(f"{f} {e:.1f} ({case})" for f, (e, case) in sorted(stats.worst[ty].items()))
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
         f" date {date}"),
        f"# file: {ty} values of every function of the plan; {n} rows; eps = {eps}",
        ("# inputs: every argument is an f32 value (both files hold the same inputs); route O:"
         f" mpmath {mp.__version__} at {DIGITS} digits; an oracle value is the nearest binary64"
         " value"),
        ("# columns: ints: the integer arguments in the order of the signature (';' between them,"
         " '-': none); args: the float arguments in the order of the signature, a complex matrix"
         " or vector as re;im pairs in row-major order; variant: the Subsystem, the QubitChannel"
         " or the Pauli string ('-': none); case: the input family"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
         " values ';' between them (a complex result as re;im pairs in row-major order;"
         " kraus_from_choi: the number of operators, then the Choi matrix they rebuild)"),
        ("# route O check: max over i of |y_i - o_i| <= k * eps * scale. scale: max(1, max |o_i|,"
         " the 2-norm of the float arguments; without the leading alpha of renyi_entropy and p"
         " of depolarize; max(1, max |o_i|) only for qubit_channel_kraus, haar_state,"
         " haar_unitary)"),
        (f"# k: the smallest power of two >= {K_FACTOR} * (largest error of the float mirror of"
         " the stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per"
         f" function, variant and case, at least {K_FLOOR}"),
        ("# x (route X): numpy and scipy in float64 ('-': none, or dropped: farther than"
         f" {X_TOL} * scale from o); check max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"),
        f"# largest difference of routes O and S (units of scale): {stats.os_diff:.3g}",
        f"# largest error of the float mirror per function (units of eps * scale; case): {worst}",
        f"# x values dropped: {stats.x_dropped}",
    ]


def sha(path: pathlib.Path) -> str:
    """sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    """Build the rows, run the routes, write the files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    seed_cases()
    composite_cases()
    entropy_cases()
    distance_cases()
    entanglement_cases()
    pauli_cases()
    channel_cases()
    represent_cases()
    haar_cases()
    stats = Stats()
    for c in CASES:
        if c.error == "-":
            stats.os_diff = max(stats.os_diff, run_case(c))
            stats.x_dropped += c.x is None
        else:
            check_error_row(c)
    tolerance_factors(stats)
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for ty, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        lines = [*header(ty, len(CASES), date, stats), "\t".join(COLUMNS)]
        lines += [row_text(c, ty) for c in CASES]
        (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        counts[name] = len(CASES)
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows"
                 " (0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by"
                 " tools/check_fixtures.py.")]
    manifest += [f"{sha(FIX / n)}  {r}  tests/fixtures/{n}" for n, r in counts.items()]
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print(f"wrote {len(CASES)} rows per file; O-S {stats.os_diff:.3g};"
          f" x dropped {stats.x_dropped}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
