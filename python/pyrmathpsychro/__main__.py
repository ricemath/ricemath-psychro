# Copyright (c) 2026 ricemath contributors
"""Command line: python -m pyrmathpsychro [--ip] [--json] [--list] FUNCTION [ARG ...]."""

import argparse
import dataclasses
import json
import sys
from collections.abc import Sequence

import pyrmathpsychro as psy
from pyrmathpsychro._call import STATE_INPUTS
from pyrmathpsychro._errors import PsychroError


def _describe(info: psy.FunctionInfo) -> str:
    """Return the table entry of one function as help text."""
    return (
        f"{info.name}({', '.join(info.inputs)})\n"
        f"  outputs: {', '.join(info.outputs)}\n"
        f"  unit systems: {', '.join(info.variants)}"
    )


def _fields(value: object) -> dict[str, float]:
    """Return the fields of a MoistAir as a dict."""
    as_dict = getattr(value, "as_dict", None)
    return as_dict() if callable(as_dict) else dataclasses.asdict(value)  # type: ignore[call-overload]


def main(argv: Sequence[str] | None = None) -> int:
    """Run the command line and return the exit code."""
    parser = argparse.ArgumentParser(
        prog="python -m pyrmathpsychro",
        description="Evaluate one psychrometric function.",
        add_help=False,
    )
    parser.add_argument("-h", "--help", action="store_true", help="show help")
    parser.add_argument("--ip", action="store_true", help="use the IP unit system (default SI)")
    parser.add_argument("--json", action="store_true", help="print JSON")
    parser.add_argument("--list", action="store_true", help="list the function names")
    parser.add_argument("function", nargs="?", metavar="FUNCTION")
    parser.add_argument("args", nargs="*", metavar="ARG")
    ns = parser.parse_args(argv)
    variant = "ip" if ns.ip else "si"

    if ns.list:
        for name in sorted(n for n in psy.names if psy.has(n, variant)):
            print(name)
        return 0
    if ns.function is None:
        if ns.help:
            parser.print_help()
            return 0
        parser.error("FUNCTION is required (or use --list)")
    if ns.function not in psy.functions:
        parser.error(f"unknown function: {ns.function}")
    info = psy.functions[ns.function]
    if ns.help:
        print(_describe(info))
        return 0
    if not psy.has(info.name, variant):
        parser.error(f"{info.name} has no {variant} variant")
    if len(ns.args) != len(info.inputs):
        parser.error(
            f"{info.name} takes {len(info.inputs)} arguments "
            f"({', '.join(info.inputs)}); {len(ns.args)} given",
        )
    try:
        values = [float(a) for a in ns.args]
    except ValueError as error:
        parser.error(f"argument is not a number: {error}")
    inputs = dict(zip(info.inputs, values, strict=True))
    try:
        if info.name in STATE_INPUTS:
            result: object = psy.moist_air(info.name, variant, inputs)
        else:
            result = psy.call(info.name, variant, inputs)
    except PsychroError as error:
        print(f"error: {error.kind} {error.input}", file=sys.stderr)
        return 1
    if isinstance(result, dict):
        fields = result
        scalar = fields[info.outputs[0]] if len(fields) == 1 else None
    else:
        fields, scalar = _fields(result), None
    if scalar is not None:
        print(json.dumps({"result": scalar}) if ns.json else repr(scalar))
    elif ns.json:
        print(json.dumps(fields))
    else:
        for key, value in fields.items():
            print(key, repr(value))
    return 0


if __name__ == "__main__":
    sys.exit(main())
