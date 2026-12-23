# Copyright (c) 2026 ricemath contributors
"""Array calls: anything that numpy.asarray takes in, one batch call, arrays out."""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

from ._call import find
from ._errors import LengthMismatchError

if TYPE_CHECKING:
    from collections.abc import Mapping

MESSAGE = "array calls need NumPy: install it with `pip install pyrmathpsychro[numpy]`"


def _numpy() -> Any:  # noqa: ANN401 - the module has no stub when NumPy is absent
    """Import NumPy on first use, or raise an ImportError that names the extra."""
    try:
        import numpy  # noqa: PLC0415 - NumPy is an optional extra
    except ImportError as error:
        raise ImportError(MESSAGE) from error
    return numpy


def _run(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
    dtype: str,
) -> tuple[dict[str, Any], Any]:
    np = _numpy()
    import pyrmathpsychro as psy  # noqa: PLC0415 - use the compiled kernel when present

    run = psy.call_batch if dtype == "float64" else psy.call32_batch
    info = find(name, variant)
    columns = {}
    for key, item in inputs.items():
        column = np.ascontiguousarray(np.asarray(item), dtype=dtype)
        if column.ndim != 1:
            message = f"`{key}` must have one dimension"
            raise ValueError(message)
        columns[key] = column
    count = len(columns[info.inputs[0]]) if info.inputs[0] in columns else 0
    for key, column in columns.items():
        if len(column) != count:
            raise LengthMismatchError(name, variant, key, count, len(column))
    values = {key: np.empty(count, dtype=dtype) for key in info.outputs}
    status = np.empty(count, dtype=np.int32)
    run(name, variant, columns, values, status)
    return values, status


def call_array(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
) -> tuple[dict[str, Any], Any]:
    """Evaluate a function over array-likes; return float64 value arrays and int32 status."""
    return _run(name, variant, inputs, "float64")


def call32_array(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
) -> tuple[dict[str, Any], Any]:
    """Evaluate a function over array-likes; return float32 value arrays and int32 status."""
    return _run(name, variant, inputs, "float32")
