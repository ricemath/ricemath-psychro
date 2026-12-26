# Copyright (c) 2026 ricemath contributors
"""Array calls: anything that numpy.asarray takes in, one batch call, arrays out."""

from __future__ import annotations

import importlib
from typing import TYPE_CHECKING, Any

from . import _stats
from ._call import find
from ._errors import LengthMismatchError
from ._stats import BulkStatistics

if TYPE_CHECKING:
    from collections.abc import Mapping
    from types import ModuleType

MESSAGE = "array calls need NumPy: install it with `pip install pyrmathpsychro[numpy]`"


def _numpy() -> ModuleType:
    """Import NumPy on first use, or raise an ImportError that names the extra."""
    try:
        return importlib.import_module("numpy")
    except ImportError as error:
        raise ImportError(MESSAGE) from error


def _run(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
    dtype: str,
) -> tuple[dict[str, Any], Any]:
    np = _numpy()
    psy = importlib.import_module("pyrmathpsychro")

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
    **statistics: Any,
) -> tuple[dict[str, Any], Any] | tuple[Any, Any, BulkStatistics]:
    """Evaluate a function over array-likes; return float64 value arrays and int32 status.

    Statistics (calculated in the library): `summary=True`, `limits=[...]`,
    `histogram=(low, high, bins)`, `groups=<group number of each row>`, `first_row=<number>`
    and `values=False` (statistics only, no result array). With one of them the call returns
    `(values, status, BulkStatistics)`; with no such parameter the return value is as before.
    The statistics describe the results of the formula, not the uncertainty of the inputs; a
    failed row is counted and left out; a percentile from a histogram is a range between two
    bin edges. `BulkStatistics.merge` joins the statistics of chunks or of threads.
    """
    if not _stats.options(statistics):
        return _run(name, variant, inputs, "float64")
    np = _numpy()
    columns = {
        k: np.ascontiguousarray(np.asarray(v), dtype="float64")
        for k, v in inputs.items()
    }
    info = find(name, variant)
    count = len(columns[info.inputs[0]]) if info.inputs[0] in columns else 0
    for key, column in columns.items():
        if column.ndim != 1:
            message = f"`{key}` must have one dimension"
            raise ValueError(message)
        if len(column) != count:
            raise LengthMismatchError(name, variant, key, count, len(column))
    if statistics.get("values", True):
        values = np.empty(count, dtype="float64")
        status = np.empty(count, dtype=np.int32)
        stats = _stats.run(name, variant, columns, (values, status), statistics)
        return {info.outputs[0]: values}, status, stats
    return None, None, _stats.run(name, variant, columns, None, statistics)


def call32_array(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
) -> tuple[dict[str, Any], Any]:
    """Evaluate a function over array-likes; return float32 value arrays and int32 status."""
    return _run(name, variant, inputs, "float32")
