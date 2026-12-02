#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Bell reduction, Werner entanglement, a channel, and native error details."""

import sys

import ricemath_qinfo as q


def main() -> None:
    """Write the same output as the C example, including the deliberate purity error."""
    bell = tuple(0.5 if i in (0, 3, 12, 15) else 0.0 for i in range(16))
    mixed = (0.5, 0.0, 0.0, 0.5)
    werner = tuple(0.7 * value + (0.075 if i % 5 == 0 else 0.0) for i, value in enumerate(bell))
    reduced = q.partial_trace(2, 2, q.Subsystem.A, bell)
    sys.stdout.write("partial_trace: " + " ".join(f"{z.real:.15g}" for z in reduced) + "\n")
    sys.stdout.write(f"von_neumann_entropy (bits): {q.von_neumann_entropy(2, reduced):.15g}\n")
    sys.stdout.write(f"concurrence: {q.concurrence(werner):.15g}\n")
    sys.stdout.write(f"negativity: {q.negativity(2, 2, werner):.15g}\n")
    sys.stdout.write(f"fidelity: {q.fidelity(2, reduced, mixed):.15g}\n")
    operators = q.qubit_channel_kraus(q.QubitChannel.DEPOLARIZING, 0.3)
    sys.stdout.write(f"depolarizing Kraus count: {len(operators)}\n")
    sys.stdout.write(f"concurrence_f32: {q.concurrence_f32(werner):.6g}\n")
    try:
        q.purity(0, reduced)
    except q.QinfoError as error:
        sys.stdout.write(
            f"purity error: code={error.code} kind={error.kind} name={error.kind_name} "
            f"position={error.position} field={error.field} reason={error.reason}\n",
        )


if __name__ == "__main__":
    main()
