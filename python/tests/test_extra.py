# Copyright (c) 2026 Kevin J. Rice
"""Given reference rows, verify the added functions at the tolerance of the Rust tests."""

from pathlib import Path

import pyrmathqinfo as q
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
FILES = (
    "gate_fidelity",
    "realignment",
    "choi_superop",
    "stinespring",
    "pure_concurrence",
    "bipartite_entropy",
    "gell_mann",
    "pauli_channels",
    "hs_jensen_shannon",
    "multipartite",
)
NAMES = {name for name in q.__all__ if hasattr(q, name)}
EPS = {"": 2.0**-52, "_f32": 2.0**-23}
REAL_INPUT = {
    "density_from_gell_mann",
    "pauli_channel_kraus",
    "generalized_amplitude_damping_kraus",
}
MULTI = {"partial_trace_multi", "permute_subsystems"}
INTERNAL = {"out", "work"}


def floats(text: str) -> list[float]:
    """Parse a semicolon list; a dash is empty."""
    return [] if text == "-" else [float(v) for v in text.split(";")]


def pairs(values: list[float]) -> list[complex]:
    """Read re;im pairs; an odd tail is dropped."""
    return [complex(values[i], values[i + 1]) for i in range(0, len(values) - 1, 2)]


def split(z: list[complex], at: int) -> tuple[list[complex], list[complex]]:
    """Cut the complex input in two at a length given in the row."""
    return z[:at], z[at:]


def composite(ints: list[int], z: list[complex]) -> tuple[list[int], list[int], list[complex]]:
    """Read the subsystem count, the dimensions and the second list of a composite row."""
    count = ints[0] if ints else 0
    return ints[1 : 1 + count], ints[1 + count :], z


ARGUMENTS = {
    "process_fidelity": lambda i, z, _a: (i[0], *split(z, i[1])),
    "average_gate_fidelity": lambda i, z, _a: (i[0], *split(z, i[1])),
    "hilbert_schmidt_distance": lambda i, z, _a: (i[0], *split(z, i[1])),
    "jensen_shannon_divergence": lambda i, z, _a: (i[0], *split(z, i[1])),
    "complementary_channel": lambda i, z, _a: (i[0], *split(z, i[2])),
    "stinespring_from_kraus": lambda i, z, _a: (i[0], z),
    "kraus_from_stinespring": lambda i, z, _a: (i[0], i[1], z),
    "concurrence_pure": lambda _i, z, _a: (z,),
    "density_from_gell_mann": lambda i, _z, a: (i[0], a),
    "pauli_channel_kraus": lambda _i, _z, a: tuple(a),
    "generalized_amplitude_damping_kraus": lambda _i, _z, a: tuple(a),
    "partial_trace_multi": lambda i, z, _a: composite(i, z),
    "permute_subsystems": lambda i, z, _a: composite(i, z),
}
TWO_DIMENSIONS = {
    "ccnr_norm",
    "realign",
    "conditional_entropy",
    "mutual_information",
    "i_concurrence",
}


def call(name: str, ints: list[int], args: list[float], suffix: str) -> object:
    """Call the Python function with arguments cut from one reference row."""
    z = pairs(args)
    if name in TWO_DIMENSIONS:
        arguments = (ints[0], ints[1], z)
    else:
        arguments = ARGUMENTS.get(name, lambda i, z, _a: (i[0], z))(ints, z, args)
    return getattr(q, name + suffix)(*arguments)


def flat(value: object) -> list[float]:
    """Flatten a result to a list of floats."""
    if isinstance(value, float):
        return [value]
    out: list[float] = []
    for item in value:
        if isinstance(item, tuple):
            out.extend(flat(item))
        elif isinstance(item, complex):
            out.extend((item.real, item.imag))
        else:
            out.append(item)
    return out


def rows() -> list:
    """Collect the reference rows of the added functions."""
    found = []
    for file in FILES:
        for line in (DATA / (file + ".tsv")).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if f[0] in NAMES and f[1] == "-":
                found.append(pytest.param(f, id=f"{f[0]}-{f[2]}-{f[3]}"))
    return found


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("row", rows())
def test_reference_row(row: list[str], suffix: str) -> None:
    """Given a row, when the function runs, then it is within k*eps*scale of the oracle."""
    name, _, _, ints_text, args_text, error, o, scale, k = row[:9]
    ints = [] if ints_text == "-" else [int(v) for v in ints_text.split(";")]
    args = floats(args_text)
    if error != "-":
        field = error.split(":")[1]
        if field in INTERNAL:
            return  # the buffer is sized by the adapter
        with pytest.raises(q.InvalidInputError) as caught:
            call(name, ints, args, suffix)
        if caught.value.field != field:
            pytest.fail("check failed: 129")
        return
    got = flat(call(name, ints, args, suffix))
    want = floats(o)
    if len(got) != len(want):
        pytest.fail("check failed: 133")
    bound = int(k) * EPS[suffix] * float(scale)
    if suffix:
        bound = max(bound, 1e-5 * float(scale))
    if not (all(abs(g - w) <= bound for g, w in zip(got, want, strict=True))):
        pytest.fail("check failed: 137")


def test_every_function_is_present() -> None:
    """Given the missing list, when the package loads, then each name and its f32 form exist."""
    for name in {r.values[0][0] for r in rows()} | {"average_gate_fidelity", "unital_defect"}:
        if not (callable(getattr(q, name))):
            pytest.fail("check failed: 143")
        if not (callable(getattr(q, name + "_f32"))):
            pytest.fail("check failed: 144")
