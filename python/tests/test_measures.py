#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given C inputs, verify exact measure/channel bits, errors and example output."""

import os
import struct
from pathlib import Path
from unittest.mock import patch

import pytest
import ricemath_qinfo as q
from test_bind import verify

ROOT = Path(__file__).resolve().parents[2]
# Exact hex bits from one Rust core fixture_results run; not oracle values.
# Cases hold f64 and f32 outputs as two-digit indices into the hex palette.
HEX_BITS = """
0000000000000000 3f322e57a0000000 3f322e5a9d3d2ad5 3f50624dd298d4fe 3f50624de0000000
3f82e04e40000000 3f82e04e4bbb10dd 3f948a0f2cde0212 3f948a0f60000000 3f9d3582859d1602
3f9d3582c0000000 3fb855be6a0445e6 3fb855be80000000 3fb9999980000000 3fb9ba1f40000000
3fb9ba1f48c25564 3fc35c1da0000000 3fc6bc8958000000 3fc6bc8960000000 3fc87630c0000000
3fc876315bb8544e 3fd0000000000000 3fd1bdf5efbc56f6 3fd1bdf600000000 3fd3333340000000
3fd4ad4b451cd8dc 3fd4ad4ba0000000 3fdaae7de0000000 3fdaae7f90b07051 3fdbc1106142fc7b
3fdbc11080000000 3fdc256666ac8c45 3fdc256680000000 3fdc6b2300000000 3fdc6b2308000000
3fdce17140000000 3fdce1714c000000 3fdd6cde60000000 3fdd920f40000000 3fdd920f54000000
3fdde4ffc0000000 3fdde4ffcb72bc15 3fde2e1460000000 3fde2e14725e44ba 3fded2e3aed92314
3fded2e3c0000000 3fdff8fcb8000000 3fdff8fcc0000000 3fdfffffe317a440 3fe0000000000000
3fe0ad92e0000000 3fe0e8f5b85cafc3 3fe0e8f5c0000000 3fe10d801bd2740e 3fe10d8020000000
3fe22fc0fc56591a 3fe22fc100000000 3fe3452820000000 3fe3452822a50168 3fe406c0dc81425a
3fe406c0e0000000 3fe57c1920000000 3fe57c1928000000 3fe608bcbf8137d2 3fe608bdc0000000
3fe66869e0000000 3fe741fc18dae6ca 3fe741fd80000000 3fe7fffff18bd220 3fe8000000000000
3fe85e471245f124 3fe85e4720000000 3fea52623e2cfc69 3fea526240000000 3fecccccc0000000
3fecccccd0000000 3fed302fe9e45e75 3fed303000000000 3fee904b77e3179a 3fee904ca0000000
3feffffee0000000 3feffffef390819a 3fefffffe0000000 3feffffff18bd220 3feffffff8000000
3ff0000000000000 3ff2682a0c3a9cdb 3ff2682a20000000 3ff35ce520000000 3ff83dd1d306880b
3ff83dd1e0000000 4000000000000000 8000000000000000 bf923e9e72a978ae bf923e9e80000000
bf9d3582859d1602 bf9d3582c0000000 bfb06da0589464e4 bfb06da060000000 bfb855be6a0445e6
bfb855be80000000 bfb8dc3020000000 bfd6cc14c741f2dc bfd6cc14e0000000 bfd9c3c840000000
bfda22ba20000000 bfda2953ca016ed4 bfda2953e0000000 bfe707c01251b420 bfe707c020000000
bfe8f5770f1f3be3 bfe8f57720000000 bfe98c1800000000 bfe98c1809b691de bfec096af2c53546
bfec096b00000000 bff0000000000000 bff1b42ae0000000 bff483dc20000000 c0010a4e18000000
c0010a4e20000000
"""
BITS = HEX_BITS.split()
CASES = """
177:5b|5b;178:55|55;187:46|47;188:56|57;200:4c|4d;201:59|5a;267:14|13;268:42|43;277:4e|4f;278:3f
|40;290:1f|20;291:16|17;303:19|1a;304:1c|1b;319:00|00;320:00|00;338:00|00;339:00|00;357:000055|0
00055;358:000074|000074;367:5500005c00000000|5500005c00000000;368:4b00185c18000d00|4a00185c18000
d00;375:54|55;376:65|65;396:5b55000000000055000000000000000000|5b5500000000005500000000000000000
0;397:5b51000000000051000000030003000000|5b50000000000050000000040004000000;435:35006163610b2900
|36006264620c2800;436:33000f5f0f092b00|34000e600e0a2a00;447:6975761032684125|6975761032684125;44
8:272e583e11772422|262f583d12782321;459:44000000000044000000150015000000000015001500000044000000
00004400|4500000000004500000015001500000000001500150000004500000000004500;460:530000000000300000
0000000000000000000000000000003000000000005300|5500000000003100000000000000000000000000000000003
100000000005500;471:4400000000001500000044001500000000001500440000001500000000004400|45000000000
01500000045001500000000001500450000001500000000004500;472:53000000000000000000300000000000000000
00300000000000000000005300|5500000000000000000031000000000000000000310000000000000000005500;483:
53000000005300000000300000000030|55000000005500000000310000000031;484:53000000003000000000300000
000053|55000000003100000000310000000055;494:555500000000005500|555200000000005200;495:5500005500
55000000|550000520052000000;503:3b6e|3c6f;504:1d6a6c66|1e6b6d67;510:713a|7039;511:483707025d062c
72|493808015e052d73
"""
GOLDEN = {
    int(k): v.split("|") for k, v in (row.split(":") for row in "".join(CASES.split()).split(";"))
}


def arguments(name: str, dims: str, inputs: str) -> list:
    """Decode runner inputs into public argument order."""
    integers = [] if dims == "-" else [int(v) for v in dims.split(",")]
    raw = [struct.unpack(">d", bytes.fromhex(v))[0] for v in inputs.split(",")]
    matrix = tuple(complex(*raw[i : i + 2]) for i in range(0, len(raw) - 1, 2))
    simple = {
        "shannon_entropy": [raw],
        "density_from_bloch": [raw],
        "haar_state": [*integers, raw],
        "haar_unitary": [*integers, raw],
        "qubit_channel_kraus": [*integers, raw[0]],
    }
    if name in simple:
        return simple[name]
    if name == "pauli_expectation":
        return ["".join("IXYZ"[i] for i in integers), matrix]
    if name in {"renyi_entropy", "depolarize"}:
        rho = tuple(complex(*raw[i : i + 2]) for i in range(1, len(raw), 2))
        return [*integers, raw[0], rho]
    if name in {"relative_entropy", "fidelity", "trace_distance", "bures_distance"}:
        size = integers[0] ** 2
        return [*integers, matrix[:size], matrix[size:]]
    if name == "apply_kraus":
        size = integers[0] ** 2
        return [*integers, matrix[:-size], matrix[-size:]]
    return [*integers, matrix]


def flatten(value: object) -> list[float]:
    """Flatten complex entries and operator tuples like the Rust runner."""
    if isinstance(value, complex):
        return [value.real, value.imag]
    if isinstance(value, float):
        return [value]
    return [part for item in value for part in flatten(item)]


def test_core_bits() -> None:
    """Given two inputs per function, both precisions equal recorded Rust core bits."""
    path = os.environ.get("RICEMATH_QINFO_RESULTS", ROOT / "target/python/fixture_results.tsv")
    found = set()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, case, dims, inputs, _, _, _ = line.split("\t")
        case_id = int(case.split(":")[1])
        if case_id not in GOLDEN:
            continue
        suffix = "_f32" if precision == "f32" else ""
        value = getattr(q, name + suffix)(*arguments(name, dims, inputs))
        actual = flatten(value)
        if name in {"qubit_channel_kraus", "kraus_from_choi"}:
            actual.insert(0, float(len(value)))
        encoded = GOLDEN[case_id][precision == "f32"]
        want = [
            struct.unpack(">d", bytes.fromhex(BITS[int(encoded[i : i + 2], 16)]))[0]
            for i in range(0, len(encoded), 2)
        ]
        fmt = "<f" if precision == "f32" else "<d"
        verify([struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in want])
        found.add((case_id, precision))
    verify(len(found) == 2 * len(GOLDEN))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given bad arguments and fixture NoValue rows, preserve native errors."""
    for name, args, field in (
        ("qubit_channel_kraus", (q.QubitChannel.AMPLITUDE_DAMPING, 1.5), "p"),
        ("pauli_expectation", ("", ()), "paulis"),
        ("pauli_expectation", ("XQ", ()), "paulis"),
    ):
        with pytest.raises(q.InvalidInputError) as error:
            getattr(q, name + suffix)(*args)
        verify(error.value.field == field)
    with patch("ricemath_qinfo._measures.LIB") as native:
        with pytest.raises(ValueError, match="r"):
            getattr(q, "density_from_bloch" + suffix)([0.0, 0.0])
        verify(not native.mock_calls)
    seen = set()
    for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines():
        fields = line.split("\t")
        if fields[0] not in {"relative_entropy", "haar_state"} or fields[5] != "NoValue":
            continue
        name, _, _, dims, inputs = fields[:5]
        bits = ",".join(struct.pack(">d", float(v)).hex() for v in inputs.split(";"))
        with pytest.raises(q.NoValueError):
            getattr(q, name + suffix)(*arguments(name, dims, bits))
        seen.add(name)
    verify(seen == {"relative_entropy", "haar_state"})


def test_example() -> None:
    """Given C example inputs, formatted values equal documented output."""
    bell = tuple(0.5 if i in (0, 3, 12, 15) else 0 for i in range(16))
    werner = tuple(0.7 * v + (0.075 if i % 5 == 0 else 0) for i, v in enumerate(bell))
    reduced = q.partial_trace(2, 2, q.Subsystem.A, bell)
    lines = [
        f"von_neumann_entropy (bits): {q.von_neumann_entropy(2, reduced):.15g}",
        f"concurrence: {q.concurrence(werner):.15g}",
        f"negativity: {q.negativity(2, 2, werner):.15g}",
        f"fidelity: {q.fidelity(2, reduced, (0.5, 0, 0, 0.5)):.15g}",
        f"depolarizing Kraus count: {len(q.qubit_channel_kraus(q.QubitChannel.DEPOLARIZING, 0.3))}",
        f"concurrence_f32: {q.concurrence_f32(werner):.6g}",
    ]
    doc = (ROOT / "docs/c-api.md").read_text().splitlines()
    verify(all(line in doc for line in lines))
