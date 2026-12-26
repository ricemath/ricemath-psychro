#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Measure ctypes and pyo3 dispatch and amortized batch overhead without dependencies."""

import argparse
import platform
import statistics
import sys
import timeit
from array import array
from collections.abc import Callable

from pyrmathpsychro import _call as ctypes_psy
from pyrmathpsychro import _native_pyo3 as psy

LANES = 10_000
REPEATS = 5


def measure(invoke: Callable[[], object], number: int, lanes: int = 1) -> float:
    """Return median nanoseconds per lane over five independent repeats."""
    return (
        statistics.median(timeit.repeat(invoke, number=number, repeat=REPEATS))
        * 1e9
        / number
        / lanes
    )


def emit(text: str) -> None:
    """Write one table line to standard output."""
    sys.stdout.write(text + "\n")


def main() -> None:
    """Print scalar dispatch timings and batch cost relative to a Python scalar loop."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--quick", action="store_true", help="use short runs for the smoke test"
    )
    args = parser.parse_args()
    number = 200 if args.quick else 20_000
    emit("| call | ctypes ns/call | pyo3 ns/call | ratio |")
    emit("| --- | ---: | ---: | ---: |")
    for name, inputs in (
        ("moist_air_enthalpy", {"t_dry_bulb": 25.0, "hum_ratio": 0.01}),
        ("sat_vap_pres", {"t_dry_bulb": 25.0}),
        (
            "t_wet_bulb_from_rel_hum",
            {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0},
        ),
    ):
        native = measure(
            lambda name=name, inputs=inputs: ctypes_psy.call(name, "si", inputs),
            number,
        )
        compiled = measure(
            lambda name=name, inputs=inputs: psy.call(name, "si", inputs), number
        )
        emit(f"| {name} | {native:.2f} | {compiled:.2f} | {native / compiled:.2f} |")
    inputs = {"t_dry_bulb": 25.0, "hum_ratio": 0.01}
    columns = {k: array("d", [v] * LANES) for k, v in inputs.items()}
    outputs = {"moist_air_enthalpy": array("d", [0.0] * LANES)}
    statuses = array("i", [0] * LANES)
    number = 1 if args.quick else 20
    loop = measure(
        lambda: [psy.call("moist_air_enthalpy", "si", inputs) for _ in range(LANES)],
        number,
        LANES,
    )
    batch = measure(
        lambda: psy.call_batch("moist_air_enthalpy", "si", columns, outputs, statuses),
        number,
        LANES,
    )
    emit(
        "| moist_air_enthalpy batch (pyo3 loop / batch) | "
        f"{loop:.2f} | {batch:.2f} | {loop / batch:.2f} |",
    )
    emit(
        f"Machine: {platform.machine()}, Python {sys.version.split()[0]}, "
        f"batch_kernel()={psy.batch_kernel()}",
    )


if __name__ == "__main__":
    main()
