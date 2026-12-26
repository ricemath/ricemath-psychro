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


def _out(text: str) -> None:
    """Write one line to standard output."""
    sys.stdout.write(text + "\n")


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


def _parser() -> argparse.ArgumentParser:
    """Build the argument parser."""
    parser = argparse.ArgumentParser(
        prog="python -m pyrmathpsychro",
        description="Evaluate one psychrometric function.",
        add_help=False,
    )
    parser.add_argument("-h", "--help", action="store_true", help="show help")
    parser.add_argument(
        "--ip", action="store_true", help="use the IP unit system (default SI)"
    )
    parser.add_argument("--json", action="store_true", help="print JSON")
    parser.add_argument("--list", action="store_true", help="list the function names")
    parser.add_argument("function", nargs="?", metavar="FUNCTION")
    parser.add_argument("args", nargs="*", metavar="ARG")
    return parser


def _evaluate(
    parser: argparse.ArgumentParser,
    ns: argparse.Namespace,
    info: psy.FunctionInfo,
    variant: str,
) -> object:
    """Check the arguments and call the function."""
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
    if info.name in STATE_INPUTS:
        return psy.moist_air(info.name, variant, inputs)
    return psy.call(info.name, variant, inputs)


def _show(result: object, info: psy.FunctionInfo, *, as_json: bool) -> None:
    """Print a result as text or JSON."""
    fields = result if isinstance(result, dict) else _fields(result)
    if isinstance(result, dict) and len(fields) == 1:
        scalar = fields[info.outputs[0]]
        _out(json.dumps({"result": scalar}) if as_json else repr(scalar))
    elif as_json:
        _out(json.dumps(fields))
    else:
        for key, value in fields.items():
            _out(f"{key} {value!r}")


def main(argv: Sequence[str] | None = None) -> int:
    """Run the command line and return the exit code."""
    parser = _parser()
    ns = parser.parse_args(argv)
    variant = "ip" if ns.ip else "si"
    if ns.list:
        _out("\n".join(sorted(n for n in psy.names if psy.has(n, variant))))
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
        _out(_describe(info))
        return 0
    try:
        result = _evaluate(parser, ns, info, variant)
    except PsychroError as error:
        sys.stderr.write(f"error: {error.kind} {error.input}\n")
        return 1
    _show(result, info, as_json=ns.json)
    return 0


if __name__ == "__main__":
    sys.exit(main())
