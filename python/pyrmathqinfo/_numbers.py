# Copyright (c) 2026 Kevin J. Rice
"""Checked real input dispatch, with all calculations left to the selected native backend."""

import inspect
import math
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from functools import wraps
from numbers import Integral
from typing import SupportsFloat

_Real = float | int | Fraction | SupportsFloat


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when the application has already imported numpy."""
    numpy = sys.modules.get("numpy")
    kind = getattr(numpy, "float32", None)
    return kind is not None and isinstance(value, kind)


def _checked(value: _Real) -> float:
    """Round ratios once and refuse integers that cannot be represented by f64."""
    if isinstance(value, bool):
        msg = "bool is not a real-number input"
        raise TypeError(msg)
    try:
        result = float(value)
    except (OverflowError, TypeError, ValueError) as exc:
        msg = "real input cannot be represented as a float"
        raise ValueError(msg) from exc
    if isinstance(value, Integral | Fraction) and (
        not math.isfinite(result)
        or ((isinstance(value, Integral) or value.denominator == 1) and int(result) != value)
    ):
        msg = "integral input must be exactly representable as a float"
        raise ValueError(msg)
    return result


def _make(plain: Callable, single: Callable, scalars: tuple, arrays: tuple, ratio: str) -> Callable:
    """Attach type selection while preserving the binding's parameter names and results."""
    signature = inspect.signature(plain)
    sequence_type = Sequence[float] if ratio == "-" else Sequence[_Real]
    parameters = [
        p.replace(annotation=_Real if p.name in scalars else sequence_type)
        if p.name in (*scalars, *arrays)
        else p
        for p in signature.parameters.values()
    ]
    signature = signature.replace(parameters=parameters)

    @wraps(plain)
    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[key] for key in scalars]
        for key in arrays:
            values.extend(bound.arguments[key])
        if ratio == "-" and any(isinstance(v, Fraction) for v in values):
            msg = "this fixed array has no ratio form"
            raise TypeError(msg)
        use_single = bool(values) and all(_is_float32(v) for v in values)
        for key in scalars:
            bound.arguments[key] = _checked(bound.arguments[key])
        for key in arrays:
            bound.arguments[key] = tuple(_checked(v) for v in bound.arguments[key])
        return (single if use_single else plain)(*bound.args, **bound.kwargs)

    invoke.__dict__["__signature__"] = signature
    invoke.__annotations__ = (
        invoke.__annotations__
        | {p.name: p.annotation for p in parameters}
        | {"return": signature.return_annotation}
    )
    invoke.__dict__["_number_backend"] = plain
    invoke.__dict__["_number_backend_name"] = "pyo3" if inspect.isbuiltin(plain) else "ctypes"
    return invoke
