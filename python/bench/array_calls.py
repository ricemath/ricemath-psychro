#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Measure the array call against a Python loop over the single call.

Three functions with one, two and three inputs; sizes 1 to 100000. For each size and function:
(a) a Python loop over the single call, (b) the array call with Python lists, (c) the array call
with NumPy arrays, and (d) the batch call with NumPy input and preallocated output (no copy of
the result). Columns (b) to (d) need NumPy; without it only (a) runs and the script says so.

Prints the median, minimum and maximum of nanoseconds per element over the repeats, and the
ratio of the median to the loop (a). Exit status 1 when the bits of (a), (b) and (c) differ.
"""

from __future__ import annotations

import argparse
import importlib
import platform
import statistics
import sys
import time
from collections.abc import Callable
from functools import partial
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import pyrmathpsychro as psy

DEFAULT_SIZES = (1, 10, 100, 1000, 10000, 100000)
PRESSURE = 101325.0  # Pa, the standard atmosphere, used as a fixed input value
# (function, variant, output names, input names). Inputs are made by `make_inputs` below.
CASES = (
    ("sat_vap_pres", "si", ("sat_vap_pres",), ("t_dry_bulb",)),
    ("hum_ratio_from_vap_pres", "si", ("hum_ratio",), ("vap_pres", "pressure")),
    ("calc_from_rel_hum", "si", None, ("t_dry_bulb", "rel_hum", "pressure")),
)


def make_inputs(names: tuple[str, ...], count: int) -> dict[str, list[float]]:
    """Return a deterministic ramp of values for each input name, all inside valid ranges."""
    columns: dict[str, list[float]] = {}
    for name in names:
        if name == "t_dry_bulb":
            columns[name] = [5.0 + 30.0 * i / max(count, 1) for i in range(count)]
        elif name == "rel_hum":
            columns[name] = [0.1 + 0.8 * i / max(count, 1) for i in range(count)]
        elif name == "vap_pres":
            columns[name] = [100.0 + 2000.0 * i / max(count, 1) for i in range(count)]
        elif name == "pressure":
            columns[name] = [PRESSURE] * count
        else:
            message = f"no input rule for {name}"
            raise ValueError(message)
    return columns


def bits(value: float) -> int:
    """Return the binary64 bit pattern of a number, so that two results compare exactly."""
    import struct

    return struct.unpack("<Q", struct.pack("<d", float(value)))[0]


def loop_call(
    name: str, variant: str, columns: dict[str, Any], count: int
) -> dict[str, list[float]]:
    """Method (a): one single call per element, in a Python loop."""
    keys = tuple(columns)
    result: dict[str, list[float]] = {}
    for i in range(count):
        row = psy.call(name, variant, {key: float(columns[key][i]) for key in keys})
        for out, value in row.items():
            result.setdefault(out, []).append(float(value))
    return result


def array_call(name: str, variant: str, columns: dict[str, Any]) -> dict[str, Any]:
    """Methods (b) and (c): the array call; the caller picks lists or NumPy arrays."""
    values = psy.call_array(name, variant, columns)[0]
    return values


def batch_call(
    name: str, variant: str, columns: dict[str, Any], count: int, np: Any
) -> dict[str, Any]:
    """Method (d): the batch call with NumPy input and preallocated output."""
    info = psy.functions[name]
    out = {key: np.empty(count, dtype="float64") for key in info.outputs}
    status = np.empty(count, dtype=np.int32)
    psy.call_batch(name, variant, columns, out, status)
    return out


def time_method(
    run: Callable[[], Any], count: int, repeats: int
) -> tuple[float, float, float]:
    """Return the median, minimum and maximum nanoseconds per element over the repeats."""
    per_element = []
    for _ in range(repeats):
        start = time.perf_counter_ns()
        run()
        elapsed = time.perf_counter_ns() - start
        per_element.append(elapsed / count)
    return statistics.median(per_element), min(per_element), max(per_element)


def same_bits(left: dict[str, Any], right: dict[str, Any]) -> bool:
    """Return True when the two results hold the same binary64 bits for every output."""
    if set(left) != set(right):
        return False
    for key, values in left.items():
        a = [bits(x) for x in values]
        b = [bits(x) for x in right[key]]
        if a != b:
            return False
    return True


def run_case(
    name: str,
    variant: str,
    inputs: tuple[str, ...],
    sizes: tuple[int, ...],
    repeats: int,
    np: Any | None,
) -> bool:
    """Measure one function at every size; print the rows; return False on a bits mismatch."""
    info = psy.functions[name]
    ok = True
    print(f"\n{name} ({variant}), inputs: {', '.join(inputs)}")
    print(
        f"{'size':>7} {'method':<34} {'median ns':>11} {'min ns':>11} {'max ns':>11} {'ratio':>7}"
    )
    for count in sizes:
        columns = make_inputs(info.inputs, count)
        lists = {key: columns[key] for key in info.inputs}
        loop_values = loop_call(name, variant, lists, count)
        median_a, min_a, max_a = time_method(
            partial(loop_call, name, variant, lists, count), count, repeats
        )
        rows = [("(a) loop over single call", median_a, min_a, max_a)]
        list_values = array_call(name, variant, lists)
        median_b, min_b, max_b = time_method(
            partial(array_call, name, variant, lists), count, repeats
        )
        rows.append(("(b) array call, Python lists", median_b, min_b, max_b))
        if np is not None:
            arrays = {
                key: np.asarray(columns[key], dtype="float64") for key in info.inputs
            }
            numpy_values = array_call(name, variant, arrays)
            median_c, min_c, max_c = time_method(
                partial(array_call, name, variant, arrays), count, repeats
            )
            rows.append(("(c) array call, NumPy arrays", median_c, min_c, max_c))
            median_d, min_d, max_d = time_method(
                partial(batch_call, name, variant, arrays, count, np), count, repeats
            )
            rows.append(("(d) batch call, preallocated out", median_d, min_d, max_d))
            if not (
                same_bits(loop_values, numpy_values)
                and same_bits(loop_values, list_values)
            ):
                ok = False
                print(f"BITS DIFFER at size {count}")
        elif not same_bits(loop_values, list_values):
            ok = False
            print(f"BITS DIFFER at size {count}")
        for label, median, low, high in rows:
            ratio = median / median_a if median_a > 0 else float("nan")
            print(
                f"{count:>7} {label:<34} {median:>11.1f} {low:>11.1f} {high:>11.1f} {ratio:>7.2f}"
            )
    return ok


def main(argv: list[str] | None = None) -> int:
    """Parse the options, run every case and report the environment first."""
    parser = argparse.ArgumentParser(
        description="Measure the array call against a Python loop."
    )
    parser.add_argument("--sizes", default=",".join(map(str, DEFAULT_SIZES)))
    parser.add_argument("--repeats", type=int, default=7)
    args = parser.parse_args(argv)
    sizes = tuple(int(part) for part in args.sizes.split(","))
    repeats = max(1, args.repeats)
    try:
        np: Any | None = importlib.import_module("numpy")
        numpy_text = np.__version__
    except ImportError:
        np = None
        numpy_text = "not installed"
    print(f"Python {platform.python_version()}, NumPy {numpy_text}")
    print(
        f"Processor: {platform.machine()} ({platform.processor() or 'type not reported'})"
    )
    if np is None:
        print("NumPy is not installed: columns (b), (c) and (d) are not measured.")
        print(
            "(The array call needs NumPy inside the package, so the list call is not measured either.)"
        )
    print(f"Repeats: {repeats}; sizes: {', '.join(map(str, sizes))}")
    ok = True
    for name, variant, _outputs, inputs in CASES:
        if np is None:
            ok = run_loop_only(name, variant, inputs, sizes, repeats) and ok
        else:
            ok = run_case(name, variant, inputs, sizes, repeats, np) and ok
    print("\nBits of (a), (b) and (c): " + ("same" if ok else "DIFFERENT"))
    return 0 if ok else 1


def run_loop_only(
    name: str,
    variant: str,
    inputs: tuple[str, ...],
    sizes: tuple[int, ...],
    repeats: int,
) -> bool:
    """Without NumPy, measure only the loop (a)."""
    info = psy.functions[name]
    print(f"\n{name} ({variant}), inputs: {', '.join(inputs)}")
    print(
        f"{'size':>7} {'method':<34} {'median ns':>11} {'min ns':>11} {'max ns':>11} {'ratio':>7}"
    )
    for count in sizes:
        lists = make_inputs(info.inputs, count)
        median, low, high = time_method(
            partial(loop_call, name, variant, lists, count), count, repeats
        )
        print(
            f"{count:>7} {'(a) loop over single call':<34} {median:>11.1f} {low:>11.1f} {high:>11.1f} {1.0:>7.2f}"
        )
    return True


if __name__ == "__main__":
    raise SystemExit(main())
