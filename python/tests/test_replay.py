#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given Rust fixture results, replay every Python export with identical bits and errors."""

import os
import struct
from pathlib import Path
from typing import cast

import pytest
import ricemath_qinfo as q

ROW_COUNT = 1010
FUNCTION_COUNT = 31
PRECISION_ROWS = 505
ROW_FIELDS = 9

# Each entry holds the public f64 function, its decoded inputs, and its output layout.
# The f32 twin has the same layout and is selected by its public name.
FUNCTIONS = {
    "hermitian_eigenvalues": (q.hermitian_eigenvalues, "d matrix", "real"),
    "hermitian_eigen": (q.hermitian_eigen, "d matrix", "eigen"),
    "psd_sqrt": (q.psd_sqrt, "d matrix", "complex"),
    "density_from_ket": (q.density_from_ket, "d matrix", "complex"),
    "purity": (q.purity, "d matrix", "scalar"),
    "kron": (q.kron, "d left db right", "complex"),
    "partial_trace": (q.partial_trace, "d db subsystem matrix", "complex"),
    "partial_transpose": (q.partial_transpose, "d db subsystem matrix", "complex"),
    "negativity": (q.negativity, "d db matrix", "scalar"),
    "log_negativity": (q.log_negativity, "d db matrix", "scalar"),
    "shannon_entropy": (q.shannon_entropy, "reals", "scalar"),
    "von_neumann_entropy": (q.von_neumann_entropy, "d matrix", "scalar"),
    "renyi_entropy": (q.renyi_entropy, "d parameter tail", "scalar"),
    "relative_entropy": (q.relative_entropy, "d left right", "scalar"),
    "fidelity": (q.fidelity, "d left right", "scalar"),
    "trace_distance": (q.trace_distance, "d left right", "scalar"),
    "bures_distance": (q.bures_distance, "d left right", "scalar"),
    "concurrence": (q.concurrence, "matrix", "scalar"),
    "entanglement_of_formation": (q.entanglement_of_formation, "matrix", "scalar"),
    "bloch_vector": (q.bloch_vector, "matrix", "real"),
    "density_from_bloch": (q.density_from_bloch, "reals", "complex"),
    "pauli_expectation": (q.pauli_expectation, "paulis matrix", "scalar"),
    "qubit_channel_kraus": (q.qubit_channel_kraus, "channel parameter", "operators"),
    "apply_kraus": (q.apply_kraus, "d kraus rho", "complex"),
    "depolarize": (q.depolarize, "d parameter tail", "complex"),
    "choi_from_kraus": (q.choi_from_kraus, "d matrix", "complex"),
    "superoperator_from_kraus": (q.superoperator_from_kraus, "d matrix", "complex"),
    "ptm_from_kraus": (q.ptm_from_kraus, "d matrix", "real"),
    "kraus_from_choi": (q.kraus_from_choi, "d matrix", "operators"),
    "haar_state": (q.haar_state, "d reals", "complex"),
    "haar_unitary": (q.haar_unitary, "d reals", "complex"),
}


def verify(condition: object, message: str) -> None:
    """Fail with a useful diagnostic without lint exceptions."""
    if not condition:
        pytest.fail(message)


def items(text: str) -> list[str]:
    """Decode the stream's empty-list sentinel."""
    return [] if text == "-" else text.split(",")


def complex_pairs(values: list[float]) -> tuple[complex, ...]:
    """Pair real and imaginary components, matching Rust chunks_exact(2)."""
    return tuple(complex(values[i], values[i + 1]) for i in range(0, len(values) - 1, 2))


def decode(layout: str, ints: list[int], values: list[float]) -> tuple:
    """Split flat inputs in dispatcher order and recover public enum and Pauli inputs."""
    d = ints[0] if ints else 0
    size = 2 * d * d
    kraus_end = max(0, len(values) - size)
    decoded = {
        "d": d,
        "db": ints[1] if len(ints) > 1 else 0,
        "matrix": complex_pairs(values),
        "left": complex_pairs(values[:size]),
        "right": complex_pairs(values[size:]),
        "tail": complex_pairs(values[1:]),
        "kraus": complex_pairs(values[:kraus_end]),
        "rho": complex_pairs(values[kraus_end:]),
        "reals": values,
        "parameter": values[0] if values else 0.0,
    }
    if "subsystem" in layout:
        decoded["subsystem"] = q.Subsystem(ints[2])
    if "channel" in layout:
        decoded["channel"] = q.QubitChannel(ints[0])
    if "paulis" in layout:
        decoded["paulis"] = "".join("IXYZ"[code] for code in ints)
    return tuple(decoded[key] for key in layout.split())


def flatten(values: tuple[complex, ...]) -> list[float]:
    """Preserve both components, including signed zero, in row-major order."""
    return [part for value in values for part in (value.real, value.imag)]


def encode(layout: str, result: object) -> list[float]:
    """Flatten public results into the Rust call result layout."""
    if layout == "scalar":
        return [cast("float", result)]
    if layout == "complex":
        return flatten(cast("tuple[complex, ...]", result))
    if layout == "eigen":
        eigen = cast("q.Eigen", result)
        return [*eigen.values, *flatten(eigen.vectors)]
    if layout == "operators":
        operators = cast("tuple[tuple[complex, ...], ...]", result)
        return [
            float(len(operators)),
            *(part for operator in operators for part in flatten(operator)),
        ]
    return list(cast("tuple[float, ...]", result))


def compare_row(line: str) -> str | None:
    """Compare one R line; return a labeled difference or None, also usable by thread tests."""
    columns = line.split("\t")
    verify(len(columns) == ROW_FIELDS, f"Malformed fixture row: {line}")
    tag, precision, name, row_id, int_text, arg_text, code_text, result_text, field = columns
    verify(tag == "R" and precision in {"f64", "f32"}, f"Invalid fixture row: {line}")
    label = f"{precision} {name} {row_id}"
    function, inputs, output = FUNCTIONS[name]
    if precision == "f32":
        function = getattr(q, function.__name__ + "_f32")
    ints = [int(value) for value in items(int_text)]
    args = [struct.unpack("<d", bytes.fromhex(value)[::-1])[0] for value in items(arg_text)]
    expected_code = int(code_text)
    try:
        result = function(*decode(inputs, ints, args))
    except q.QinfoError as error:
        expected_field = "" if field == "-" else field
        if error.code != expected_code or error.field != expected_field:
            return (
                f"{label}: code/field {(error.code, error.field)!r} "
                f"!= {(expected_code, expected_field)!r}"
            )
    else:
        if expected_code:
            return f"{label}: code 0 != {expected_code}"
        actual = [struct.pack("<d", value)[::-1].hex() for value in encode(output, result)]
        if actual != items(result_text):
            return f"{label}: result count or bits differ: {actual!r} != {result_text}"
    return None


def fixture_lines() -> tuple[list[str], int]:
    """Read the required stream and enforce its framing without a fallback or skip."""
    path = os.environ.get("RICEMATH_QINFO_RESULTS")
    if not path:
        pytest.fail("RICEMATH_QINFO_RESULTS must name the Rust fixture_results.tsv stream")
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    verify(lines and lines[-1].startswith("END "), "Missing final END count")
    rows = lines[:-1]
    verify(all(line.startswith("R\t") for line in rows), "Expected R lines before a single END")
    return rows, int(lines[-1].removeprefix("END "))


def test_fixture_rows_replay() -> None:
    """Given all Rust R lines, when Python replays them, then codes, fields and bits match."""
    rows, _ = fixture_lines()
    differences = [difference for line in rows if (difference := compare_row(line)) is not None]
    verify(not differences, "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given the stream, when counted, then 1010 rows cover all 31 functions in both types."""
    rows, end = fixture_lines()
    verify(len(rows) == end == ROW_COUNT, "R count must equal END 1010")
    seen = {(line.split("\t")[1], line.split("\t")[2]) for line in rows}
    verify(len(FUNCTIONS) == FUNCTION_COUNT, "Expected 31 function adapters")
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    verify(seen == expected, f"Function coverage differs: {seen ^ expected}")
    for precision in ("f64", "f32"):
        count = sum(line.startswith(f"R\t{precision}\t") for line in rows)
        verify(count == PRECISION_ROWS, f"{precision}: expected 505 rows, got {count}")


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when replay reads inputs, then it fails and names it."""
    monkeypatch.delenv("RICEMATH_QINFO_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_QINFO_RESULTS"):
        test_fixture_rows_replay()


@pytest.mark.parametrize("change", ["bits", "length", "code", "field", "success_code"])
def test_replay_detects_difference(change: str) -> None:
    """Given a changed expectation, when replayed, then identify the differing fixture row."""
    rows, _ = fixture_lines()
    error_row = change in {"code", "field"}
    columns = next(line.split("\t") for line in rows if (line.split("\t")[6] != "0") == error_row)
    if change == "bits":
        results = columns[7].split(",")
        results[0] = f"{int(results[0], 16) ^ 1:016x}"
        columns[7] = ",".join(results)
    elif change == "length":
        columns[7] = ",".join(columns[7].split(",")[:-1]) or "-"
    elif change in {"code", "success_code"}:
        columns[6] = str(int(columns[6]) + 256)
    else:
        columns[8] += "_changed"
    difference = compare_row("\t".join(columns))
    if difference is None:
        pytest.fail(f"Replay missed changed {change}")
    verify(" ".join(columns[1:4]) in difference, "Difference must name precision, function and row")
